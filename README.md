# @mineygg/libdave-rs

[![builds](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Fbuilds.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)
[![tests](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Fsuite.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)
[![libdave tests](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Ftests.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)

Prebuilt Node.js bindings for Discord's official
[libdave](https://github.com/discord/libdave) (DAVE end-to-end encryption for
voice and video), written in Rust with [napi-rs](https://napi.rs).

Bundles libdave **v1.3.0**. The pinned version is the `libdave` submodule in
`crates/libdave-sys/vendor`, and it is kept up to date automatically (see
[Updating libdave](#updating-libdave)).

```sh
npm install @mineygg/libdave-rs
```

The same package is also published without the scope as
[`libdave-rs`](https://www.npmjs.com/package/libdave-rs), at the same version.

npm installs only the binary for your machine, through `optionalDependencies`.
No compiler is needed.

## Documentation

**[Read the full documentation](https://github.com/mineygg/libdave-rs/tree/main/docs)**

Separate documentation is kept for each language:

- [Node.js docs](https://github.com/mineygg/libdave-rs/tree/main/docs/node)
- [Python docs](https://github.com/mineygg/libdave-rs/tree/main/docs/python)
- [Rust docs](https://github.com/mineygg/libdave-rs/tree/main/docs/rust)

Each includes a getting-started guide, API reference, and integration notes.

## Usage

```ts
import {
  DaveSessionManager,
  MediaType,
  maxSupportedProtocolVersion,
} from '@mineygg/libdave-rs';

const dave = new DaveSessionManager(selfUserId, channelId);
dave.addUser(otherUserId);
dave.onSelectProtocolAck(maxSupportedProtocolVersion());
const keyPackage = dave.getMarshalledKeyPackage(); // send to the voice gateway
const encrypted = dave.encrypt(MediaType.Audio, ssrc, opusFrame); // Buffer | null
const plain = dave.decrypt(MediaType.Audio, otherUserId, received); // Buffer | null
```

CommonJS `require` works too. The lower-level `Session`, `Encryptor`,
`Decryptor` and `KeyRatchet` classes are also exported. MLS failures are read
with `takeFailures()`.

## Rust

The same library is on crates.io:

```sh
cargo add libdave-rs
```

## Python

The same bindings are on PyPI, with the same version number and the same API in
snake_case (`DaveSessionManager.on_mls_commit`, `Session.get_pairwise_fingerprint`, ...):

```sh
pip install libdave-rs
```

```python
import libdave_rs as dave

with dave.DaveSessionManager(self_user_id, group_id) as manager:
    manager.on_select_protocol_ack(dave.max_supported_protocol_version())
```

One `abi3` wheel per platform covers CPython 3.9 and newer; pip picks the right one, and no
compiler is needed. See [crates/libdave-py](crates/libdave-py) for the Python-specific notes.
`scripts/check-parity.py` fails CI if anything Node exports is missing from Python.

## Platforms

The same 13 platforms are supported by both the Node.js and Python packages.

### Node.js

Each is published as `@mineygg-core/libdave-rs-<platform>`.

| OS            | x64              | arm64              | armv7                  | ppc64le           | s390x             | riscv64             |
| ------------- | ---------------- | ------------------ | ---------------------- | ----------------- | ----------------- | ------------------- |
| Linux (glibc) | `linux-x64-gnu`  | `linux-arm64-gnu`  | `linux-arm-gnueabihf`  | `linux-ppc64-gnu` | `linux-s390x-gnu` | `linux-riscv64-gnu` |
| Linux (musl)  | `linux-x64-musl` | `linux-arm64-musl` | `linux-arm-musleabihf` |                   |                   |                     |
| macOS         | `darwin-x64`     | `darwin-arm64`     |                        |                   |                   |                     |
| Windows       | `win32-x64-msvc` | `win32-arm64-msvc` |                        |                   |                   |                     |

The riscv64 binary is smoke tested under QEMU with a Node build from
[unofficial-builds](https://unofficial-builds.nodejs.org), since Node does not
ship official riscv64 binaries.

### Python

One `abi3` wheel per platform covers CPython 3.9 and newer. The table shows the wheel
compatibility tag each platform is built for.

| OS            | x64             | arm64           | armv7           | ppc64le          | s390x           | riscv64          |
| ------------- | --------------- | --------------- | --------------- | ---------------- | --------------- | ---------------- |
| Linux (glibc) | `manylinux2014` | `manylinux2014` | `manylinux2014` | `manylinux_2_19` | `manylinux2014` | `manylinux_2_27` |
| Linux (musl)  | `musllinux_1_2` | `musllinux_1_2` | `musllinux_1_2` |                  |                 |                  |
| macOS         | `macosx`        | `macosx`        |                 |                  |                 |                  |
| Windows       | `win_amd64`     | `win_arm64`     |                 |                  |                 |                  |

## Layout

| Path                                   | What it is                                              |
| -------------------------------------- | ------------------------------------------------------- |
| `src/`                                 | TypeScript entry point, bundled with tsup (ESM and CJS) |
| `npm/`                                 | One small package per platform                          |
| `crates/libdave-node`                  | Node-API layer                                          |
| `crates/libdave-py`                    | Python layer (PyO3, built with maturin) and its tests   |
| `crates/libdave`, `crates/libdave-sys` | The `libdave-rs` and `libdave-rs-sys` Rust crates       |

## Development

```sh
git submodule update --init
npm ci
npm run build      # native addon (needs Rust, C++17, Perl, make) + TypeScript
npm test           # vitest
npm run lint       # biome
npm run typecheck
npm run test:upstream  # Discord's libdave tests, see tests/upstream
```

The Python bindings need only Rust and a C++ compiler:

```sh
pip install maturin pytest
maturin develop --release -m crates/libdave-py/Cargo.toml
pytest crates/libdave-py/tests
python scripts/check-parity.py   # Python API still matches the Node API
```

To work on TypeScript only, download the `bindings-<platform>` and `js-binding`
artifacts from a CI run into the repository root and skip the native build.
Git hooks are managed by lefthook.

## Releasing

Set the `NPM_TOKEN` and `CARGO_REGISTRY_TOKEN` repository secrets, and register this
repository and `release.yml` as a [trusted publisher](https://docs.pypi.org/trusted-publishers/)
for `libdave-rs` on PyPI (or set a `PYPI_API_TOKEN` secret). Then run the commands below.
This publishes the npm packages, the `libdave-rs-sys` and `libdave-rs` crates and the Python
wheels, all with the same version. Nothing is published unless every platform builds.

```sh
npm version patch   # also bumps the platform packages and crates
git push --follow-tags
```

### Updating libdave

The workflow `.github/workflows/update-libdave.yml` checks for new
[discord/libdave](https://github.com/discord/libdave) Runs every day at 09:00 UTC
(and on demand from the Actions tab).

- **New minor or patch release:** it bumps the `libdave` submodule and the
  package version, then opens a single pull request on `bot/libdave-update`.
  If a newer release appears before that PR is merged, the same PR is updated.
- **New major release:** it only opens an issue. Major updates are done by hand.
- It never merges anything. Check that CI is green and whether the new libdave
  needs matching `mlspp` or `nlohmann_json` pins before merging.

For CI to run on the bot's PRs, add a `BOT_TOKEN` repository secret (a
fine-grained token limited to this repository, with read and write access to
contents, issues and pull requests). Also enable "Allow GitHub Actions to
create and approve pull requests" under Settings, Actions, General.

The "Bundles libdave" line near the top of this README is not updated by the
bot, so edit it when you merge a bump.

## License

This project is MIT licensed. The published binaries and `libdave-rs-sys` include
third-party code under its own terms, listed in `THIRD_PARTY_LICENSES`. After
changing dependencies or submodules, run `npm run licenses`.
