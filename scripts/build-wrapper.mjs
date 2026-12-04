// Generates the unscoped `libdave-rs` npm package for one version of
// `@mineygg/libdave-rs`. The package only re-exports the scoped one, and both
// its own version and its dependency are set to the exact version given, so
// `libdave-rs@X` always installs `@mineygg/libdave-rs@X`.
//
// Usage: node scripts/build-wrapper.mjs --version 0.3.1 --out <dir>
import { copyFileSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';

export const WRAPPER_NAME = 'libdave-rs';
export const TARGET_NAME = '@mineygg/libdave-rs';

const SEMVER =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;

/** Accepts `0.3.1` or `v0.3.1` and returns `0.3.1`. */
export function normalizeVersion(input) {
  const version = String(input).trim().replace(/^v/, '');
  if (!SEMVER.test(version)) {
    throw new Error(`"${input}" is not a valid semver version`);
  }
  return version;
}

function manifest(version) {
  return {
    name: WRAPPER_NAME,
    version,
    description: `Node.js bindings (Rust, Node-API) for Discord's official libdave. Re-exports ${TARGET_NAME}.`,
    keywords: [
      'dave',
      'discord',
      'discord-voice',
      'e2ee-encryption',
      'libdave',
      'napi-rs',
      'nodejs',
      'prebuilt',
      'rust',
      'webrtc',
    ],
    homepage: 'https://github.com/mineygg/libdave-rs#readme',
    bugs: { url: 'https://github.com/mineygg/libdave-rs/issues' },
    repository: {
      type: 'git',
      url: 'git+https://github.com/mineygg/libdave-rs.git',
    },
    license: 'MIT',
    author: {
      name: 'mineygg',
      url: 'https://github.com/mineygg',
    },
    type: 'module',
    main: './index.cjs',
    module: './index.js',
    types: './index.d.ts',
    exports: {
      '.': {
        import: { types: './index.d.ts', default: './index.js' },
        require: { types: './index.d.cts', default: './index.cjs' },
      },
      './package.json': './package.json',
    },
    files: [
      'index.js',
      'index.cjs',
      'index.d.ts',
      'index.d.cts',
      'README.md',
      'LICENSE',
    ],
    engines: { node: '>=18' },
    publishConfig: { access: 'public' },
    dependencies: { [TARGET_NAME]: version },
  };
}

function readme(version) {
  return `# libdave-rs

Node.js bindings for Discord's official
[libdave](https://github.com/discord/libdave) (DAVE end-to-end encryption for
voice and video), written in Rust with [napi-rs](https://napi.rs).

This package is an alias for [\`${TARGET_NAME}\`](https://www.npmjs.com/package/${TARGET_NAME}).
It re-exports everything from it and depends on the exact same version, so
\`${WRAPPER_NAME}@${version}\` installs \`${TARGET_NAME}@${version}\`.

\`\`\`sh
npm install ${WRAPPER_NAME}
\`\`\`

\`\`\`ts
import { DaveSessionManager, maxSupportedProtocolVersion } from 'libdave-rs';
\`\`\`

npm installs only the prebuilt binary for your machine. No compiler is needed.

## Documentation

See the [full documentation](https://github.com/mineygg/libdave-rs/tree/main/docs).

## License

MIT
`;
}

/** Writes the package for `version` into `out`, replacing what is there. */
export function buildWrapper(version, out) {
  const dir = resolve(out);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const write = (name, text) => writeFileSync(join(dir, name), text);
  write('package.json', `${JSON.stringify(manifest(version), null, 2)}\n`);
  write('index.js', `export * from '${TARGET_NAME}';\n`);
  write('index.cjs', `module.exports = require('${TARGET_NAME}');\n`);
  write('index.d.ts', `export * from '${TARGET_NAME}';\n`);
  write('index.d.cts', `export * from '${TARGET_NAME}';\n`);
  write('README.md', readme(version));
  copyFileSync(
    join(import.meta.dirname, '..', 'LICENSE'),
    join(dir, 'LICENSE'),
  );
  return dir;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const { values } = parseArgs({
    options: {
      version: { type: 'string' },
      out: { type: 'string' },
    },
  });
  if (!values.version || !values.out) {
    console.error(
      'usage: node scripts/build-wrapper.mjs --version <x.y.z> --out <dir>',
    );
    process.exit(2);
  }
  console.log(buildWrapper(normalizeVersion(values.version), values.out));
}
