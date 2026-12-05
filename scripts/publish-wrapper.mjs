// Publishes the unscoped `libdave-rs` package, pinned to the same version of
// `@mineygg/libdave-rs`. Used by .github/workflows/publish-wrapper.yml.
//
//   node scripts/publish-wrapper.mjs [--versions 0.2.0,0.3.1] [--dist-tag auto]
//                                    [--dry-run]
//
// Without `--versions` the latest published `@mineygg/libdave-rs` is used.
// Versions are published in ascending order, so a backfill ends on the newest.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { parseArgs } from 'node:util';
import {
  buildWrapper,
  normalizeVersion,
  TARGET_NAME,
  WRAPPER_NAME,
} from './build-wrapper.mjs';

const npm = (args, options = {}) =>
  (execFileSync('npm', args, { encoding: 'utf8', ...options }) ?? '').trim();

/** Returns the parsed `npm view` result, or null when the package is missing. */
function view(spec, field) {
  try {
    const out = npm(['view', spec, field, '--json'], {
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    return out ? JSON.parse(out) : null;
  } catch (error) {
    if (/E404|is not in this registry/.test(String(error.stderr))) return null;
    throw error;
  }
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Compares two semver versions, with prerelease rules. */
export function compare(a, b) {
  const split = (v) => {
    const [core, pre] = v.split('-');
    return { core: core.split('.').map(Number), pre: pre?.split('.') ?? [] };
  };
  const x = split(a);
  const y = split(b);
  for (let i = 0; i < 3; i++) {
    if (x.core[i] !== y.core[i]) return x.core[i] < y.core[i] ? -1 : 1;
  }
  if (!x.pre.length || !y.pre.length) {
    return x.pre.length === y.pre.length ? 0 : x.pre.length ? -1 : 1;
  }
  for (let i = 0; i < Math.max(x.pre.length, y.pre.length); i++) {
    const p = x.pre[i];
    const q = y.pre[i];
    if (p === undefined) return -1;
    if (q === undefined) return 1;
    if (p === q) continue;
    const pn = /^\d+$/.test(p);
    const qn = /^\d+$/.test(q);
    if (pn && qn) return Number(p) < Number(q) ? -1 : 1;
    if (pn !== qn) return pn ? -1 : 1;
    return p < q ? -1 : 1;
  }
  return 0;
}

/** Waits for `@mineygg/libdave-rs@version` and all of its platform packages. */
async function requireUpstream(version) {
  let found = null;
  for (let attempt = 1; attempt <= 50; attempt++) {
    found = view(`${TARGET_NAME}@${version}`, 'version');
    if (found) break;
    console.log(
      `${TARGET_NAME}@${version} is not on npm yet (attempt ${attempt}/20)`,
    );
    await sleep(15_000);
  }
  if (!found) throw new Error(`${TARGET_NAME}@${version} is not on npm`);

  const optional =
    view(`${TARGET_NAME}@${version}`, 'optionalDependencies') ?? {};
  const missing = [];
  for (const [name, range] of Object.entries(optional)) {
    let ok = false;
    for (let attempt = 1; attempt <= 10 && !ok; attempt++) {
      ok = view(`${name}@${range}`, 'version') !== null;
      if (!ok) await sleep(15_000);
    }
    if (!ok) missing.push(`${name}@${range}`);
  }
  if (missing.length) {
    throw new Error(
      `${TARGET_NAME}@${version} is missing platform packages: ${missing.join(', ')}`,
    );
  }
  console.log(
    `${TARGET_NAME}@${version} found with ${Object.keys(optional).length} platform packages`,
  );
}

/** Packs the wrapper, installs it from the registry and loads it both ways. */
function smokeTest(dir, version) {
  const work = mkdtempSync(join(tmpdir(), 'libdave-wrapper-test-'));
  try {
    const out = npm(['pack', '--json', '--pack-destination', work], {
      cwd: dir,
    });
    const [{ filename, files }] = JSON.parse(out);
    console.log(`packed ${filename}: ${files.map((f) => f.path).join(', ')}`);
    writeFileSync(join(work, 'package.json'), '{"private":true}');
    npm(
      [
        'install',
        '--ignore-scripts',
        '--no-audit',
        '--no-fund',
        `./${filename}`,
      ],
      { cwd: work, stdio: 'inherit' },
    );
    const check = `if (Object.keys(m).length === 0) process.exit(1);`;
    writeFileSync(
      join(work, 'check.mjs'),
      `import * as m from '${WRAPPER_NAME}';\n${check}\n`,
    );
    writeFileSync(
      join(work, 'check.cjs'),
      `const m = require('${WRAPPER_NAME}');\n${check}\n`,
    );
    for (const file of ['check.mjs', 'check.cjs']) {
      execFileSync('node', [file], { cwd: work, stdio: 'inherit' });
    }
    const installed = JSON.parse(
      execFileSync(
        'node',
        [
          '-p',
          `JSON.stringify(require('${TARGET_NAME}/package.json').version)`,
        ],
        { cwd: work, encoding: 'utf8' },
      ),
    );
    if (installed !== version) {
      throw new Error(
        `installed ${TARGET_NAME}@${installed}, wanted ${version}`,
      );
    }
    console.log(
      `import and require both work, resolved ${TARGET_NAME}@${installed}`,
    );
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

const { values } = parseArgs({
  options: {
    versions: { type: 'string', default: '' },
    'dist-tag': { type: 'string', default: 'auto' },
    'dry-run': { type: 'boolean', default: false },
  },
});

const requested = values.versions
  .split(/[\s,]+/)
  .filter(Boolean)
  .map(normalizeVersion);
if (requested.length === 0) {
  const latest = view(TARGET_NAME, 'dist-tags.latest');
  if (!latest) throw new Error(`could not resolve the latest ${TARGET_NAME}`);
  console.log(`no version given, using latest ${TARGET_NAME}: ${latest}`);
  requested.push(latest);
}
const versions = [...new Set(requested)].sort(compare);

// Tracked locally so a batch does not depend on registry propagation.
let latest = view(WRAPPER_NAME, 'dist-tags.latest');

for (const version of versions) {
  console.log(`\n=== ${WRAPPER_NAME}@${version} ===`);
  if (view(`${WRAPPER_NAME}@${version}`, 'version')) {
    console.log('already published, skipping');
    continue;
  }
  await requireUpstream(version);

  let tag = values['dist-tag'];
  if (tag === 'auto') {
    if (version.includes('-')) tag = 'next';
    else tag = !latest || compare(version, latest) > 0 ? 'latest' : 'legacy';
  }
  console.log(`dist-tag: ${tag}`);

  const dir = buildWrapper(
    version,
    join(tmpdir(), `libdave-wrapper-${version}`),
  );
  try {
    smokeTest(dir, version);
    const args = ['publish', '--access', 'public', '--tag', tag];
    if (values['dry-run']) {
      npm([...args, '--dry-run'], { cwd: dir, stdio: 'inherit' });
      console.log('dry run, nothing published');
    } else {
      npm(args, { cwd: dir, stdio: 'inherit' });
      console.log(`published ${WRAPPER_NAME}@${version}`);
      if (tag === 'latest') latest = version;
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
