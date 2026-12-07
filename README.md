# libdave-rs

[![builds](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Fbuilds.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)
[![tests](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Fsuite.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)
[![libdave tests](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Ftests.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)

Bindings for Discord's official [libdave](https://github.com/discord/libdave)
(DAVE end-to-end encryption for voice and video) in **Node.js**, **Python** and
**Rust**. All three are built from one Rust core, released together, and share
the same version number and the same API.

Bundles libdave **v1.3.0**. The pinned version is the `libdave` submodule in
`crates/libdave-sys/vendor`, and it is kept up to date automatically (see
[Updating libdave](#updating-libdave)).

## Choose your language

|                 | Node.js                                                                    | Python                                                                     | Rust                                                                   |
| --------------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Package         | [`@mineygg/libdave-rs`](https://www.npmjs.com/package/@mineygg/libdave-rs) | [`libdave-rs`](https://pypi.org/project/libdave-rs/)                       | [`libdave-rs`](https://crates.io/crates/libdave-rs)                    |
| Install         | `npm install @mineygg/libdave-rs`                                          | `pip install libdave-rs`                                                   | `cargo add libdave-rs`                                                 |
| Import name     | `@mineygg/libdave-rs`                                                      | `libdave_rs`                                                               | `libdave_rs`                                                           |
| Prebuilt binary | Yes, one package per platform                                              | Yes, one `abi3` wheel per platform                                         | No, built from source by Cargo                                         |
| Compiler needed | No                                                                         | No                                                                         | Yes (Rust 1.88+, C++17, Perl, make)                                    |
| Runtime         | Node.js 18 or newer                                                        | CPython 3.9 or newer                                                       | Rust 1.88 or newer                                                     |
| Naming          | `camelCase`                                                                | `snake_case`                                                               | `snake_case`                                                           |
| Documentation   | [Node.js docs](https://github.com/mineygg/libdave-rs/tree/main/docs/node)  | [Python docs](https://github.com/mineygg/libdave-rs/tree/main/docs/python) | [Rust docs](https://github.com/mineygg/libdave-rs/tree/main/docs/rust) |

**[Read the full documentation](https://github.com/mineygg/libdave-rs/tree/main/docs)**:
each language has a getting-started guide, an API reference and integration
notes. The Node.js package is also published without the scope as
[`libdave-rs`](https://www.npmjs.com/package/libdave-rs), at the same version.

## Quick start

Every example does the same thing: create a session manager for a voice
channel, add a user, get the key package to send to the voice gateway, then
encrypt and decrypt a frame.

### Node.js

```sh
npm install @mineygg/libdave-rs
```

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

### Python

```sh
pip install libdave-rs
```

```python
import libdave_rs as dave
from libdave_rs import MediaType

with dave.SessionManager(self_user_id, group_id) as manager:
    manager.add_user(other_user_id)
    manager.on_select_protocol_ack(dave.max_supported_protocol_version())
    key_package = manager.get_marshalled_key_package()  # send to the voice gateway
    encrypted = manager.encrypt(MediaType.AUDIO, ssrc, opus_frame)  # bytes | None
    plain = manager.decrypt(MediaType.AUDIO, other_user_id, received)  # bytes | None
```

`DaveSessionManager` is accepted as an alias of `SessionManager`, so code
ported from Node.js keeps its class name. The lower-level `Session`,
`Encryptor`, `Decryptor` and `KeyRatchet` classes are also available. The
package ships type stubs. `scripts/check-parity.py` fails CI if anything
Node.js exports is missing from Python. See
[the Python package README](https://github.com/mineygg/libdave-rs/tree/main/crates/libdave-py) for Python-specific notes.

### Rust

```sh
cargo add libdave-rs
```

```rust
use libdave_rs::{max_supported_protocol_version, MediaType, SessionManager};

fn main() -> libdave_rs::Result<()> {
    let mut manager = SessionManager::new("42", 1_234_567_890, None)?;
    manager.add_user("43")?;
    manager.on_select_protocol_ack(max_supported_protocol_version())?;
    let key_package = manager.marshalled_key_package(); // send to the voice gateway
    let encrypted = manager.encrypt(MediaType::Audio, ssrc, &opus_frame)?;
    let plain = manager.decrypt("43", MediaType::Audio, &received)?;
    Ok(())
}
```

Cargo compiles libdave, mlspp and OpenSSL from source and links them
statically. Turn off the default `vendored-openssl` feature to link a system
OpenSSL 3.0 or newer, or turn on `persistent-keys` for on-disk signature keys.
The low-level FFI crate is published as `libdave-rs-sys`.

## Platforms

The Node.js and Python packages support the same 13 platforms, and npm and pip
each install only the binary for your machine. Rust builds from source, so it
works wherever its toolchain does.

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

One `abi3` wheel per platform covers CPython 3.9 and newer. The table shows the
wheel compatibility tag each platform is built for.

| OS            | x64             | arm64           | armv7           | ppc64le          | s390x           | riscv64          |
| ------------- | --------------- | --------------- | --------------- | ---------------- | --------------- | ---------------- |
| Linux (glibc) | `manylinux2014` | `manylinux2014` | `manylinux2014` | `manylinux_2_19` | `manylinux2014` | `manylinux_2_27` |
| Linux (musl)  | `musllinux_1_2` | `musllinux_1_2` | `musllinux_1_2` |                  |                 |                  |
| macOS         | `macosx`        | `macosx`        |                 |                  |                 |                  |
| Windows       | `win_amd64`     | `win_arm64`     |                 |                  |                 |                  |

### Rust

Builds from source with Rust 1.88 or newer, a C++17 compiler, and Perl and
`make` for the default bundled OpenSSL.

## Layout

| Path                  | What it is                                                               |
| --------------------- | ------------------------------------------------------------------------ |
| `crates/libdave-sys`  | `libdave-rs-sys`: raw FFI over libdave, builds the C++                   |
| `crates/libdave`      | `libdave-rs`: the safe Rust crate                                        |
| `crates/libdave-node` | Node-API layer ([napi-rs](https://napi.rs))                              |
| `crates/libdave-py`   | Python layer ([PyO3](https://pyo3.rs), built with maturin) and its tests |
| `src/`                | TypeScript entry point, bundled with tsup (ESM and CJS)                  |
| `npm/`                | One small npm package per platform                                       |
| `docs/`               | Documentation for each language                                          |

## Development

```sh
git submodule update --init
```

**Rust** (needs Rust, C++17, Perl, make):

```sh
cargo build
cargo test
```

**Node.js:**

```sh
npm ci
npm run build      # native addon (needs Rust, C++17, Perl, make) + TypeScript
npm test           # vitest
npm run lint       # biome
npm run typecheck
npm run test:upstream  # Discord's libdave tests, see tests/upstream
```

To work on TypeScript only, download the `bindings-<platform>` and `js-binding`
artifacts from a CI run into the repository root and skip the native build.

**Python** (needs only Rust and a C++ compiler):

```sh
pip install maturin pytest
maturin develop --release -m crates/libdave-py/Cargo.toml
pytest crates/libdave-py/tests
python scripts/check-parity.py   # Python API still matches the Node API
```

Git hooks are managed by lefthook.

## Releasing

Set the `NPM_TOKEN` and `CARGO_REGISTRY_TOKEN` repository secrets, and register this
repository and `release.yml` as a [trusted publisher](https://docs.pypi.org/trusted-publishers/)
for `libdave-rs` on PyPI (or set a `PYPI_API_TOKEN` secret). Then run the commands below.
This publishes the npm packages, the `libdave-rs-sys` and `libdave-rs` crates and the Python
wheels, all with the same version. Nothing is published unless every platform builds.

1. In `CHANGELOG.md`, turn `## [Unreleased]` into `## [x.y.z] - YYYY-MM-DD`, add a fresh empty
   `## [Unreleased]` above it, update the links at the bottom, and commit.
2. Bump the version and push the tag:

```sh
npm version minor   # or patch / major; also bumps the platform packages and crates
git push --follow-tags
```

The tag also creates a GitHub Release whose notes are that version's `CHANGELOG.md` section.
The release workflow publishes to the registries, so check the changelog before you push.

### Updating libdave

The workflow `.github/workflows/update-libdave.yml` checks for new
[discord/libdave](https://github.com/discord/libdave) releases every day at
09:00 UTC (and on demand from the Actions tab).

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

## AI assistance

Co-authored by [Claude](https://claude.ai).
