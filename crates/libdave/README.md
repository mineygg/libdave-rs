# libdave-rs

[![builds](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Fbuilds.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)
[![tests](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Fsuite.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)
[![libdave tests](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fmineygg%2Flibdave-rs%2Fbadges%2Ftests.json)](https://github.com/mineygg/libdave-rs/actions/workflows/ci.yml?query=branch%3Amain)

Safe Rust bindings to Discord's official [libdave](https://github.com/discord/libdave),
the DAVE end-to-end encryption library (MLS) for voice and video.

This crate is the Rust core of [libdave-rs](https://github.com/mineygg/libdave-rs). The
Node.js and Python packages are built on it, released together, and share its version number
and API.

**[Read the Rust documentation](https://github.com/mineygg/libdave-rs/tree/main/docs/rust)**
(getting started, integration notes and API reference) or the
[API docs on docs.rs](https://docs.rs/libdave-rs).

## Install

```sh
cargo add libdave-rs
```

Requires Rust 1.88 or newer. Cargo compiles libdave, mlspp and OpenSSL from source and links
them statically, so you also need a C++17 compiler, plus Perl and make for the bundled OpenSSL.

## Quick start

`SessionManager` does the voice-gateway bookkeeping (transitions, epochs, per-user ratchets)
and owns the encryptor and decryptors:

```rust
use libdave_rs::{max_supported_protocol_version, MediaType, SessionManager};

fn main() -> libdave_rs::Result<()> {
    let mut manager = SessionManager::new("42", 1_234_567_890, None)?;
    manager.add_user("43")?;
    manager.on_select_protocol_ack(max_supported_protocol_version())?;
    let key_package = manager.marshalled_key_package(); // send to the voice gateway

    // ...feed the voice-gateway opcodes into the `on_*` methods...

    let encrypted = manager.encrypt(MediaType::Audio, ssrc, &opus_frame)?;
    let plain = manager.decrypt("43", MediaType::Audio, &received)?;
    Ok(())
}
```

The building blocks it is made of are public too:

```rust
let version = libdave_rs::max_supported_protocol_version();
let mut session = libdave_rs::Session::new(None, None)?;
session.init(version, channel_id, &self_user_id)?;
let key_package = session.marshalled_key_package();
```

`Encryptor`, `Decryptor` and `KeyRatchet` are available as well. `encrypt_into` and
`decrypt_into` write into a buffer you own, so a hot audio loop can reuse one allocation.

## Features

| Feature            | Default | What it does                                                   |
| ------------------ | ------- | -------------------------------------------------------------- |
| `vendored-openssl` | yes     | Builds OpenSSL from source. Turn it off to link a system OpenSSL 3.0 or newer. |
| `persistent-keys`  | no      | Stores signature keys on disk.                                 |

The low-level FFI crate is published as
[`libdave-rs-sys`](https://crates.io/crates/libdave-rs-sys).

## Other languages

|         | Package                                                                    | Documentation                                                              |
| ------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Node.js | [`@mineygg/libdave-rs`](https://www.npmjs.com/package/@mineygg/libdave-rs) | [Node.js docs](https://github.com/mineygg/libdave-rs/tree/main/docs/node)   |
| Python  | [`libdave-rs`](https://pypi.org/project/libdave-rs/)                       | [Python docs](https://github.com/mineygg/libdave-rs/tree/main/docs/python) |

Both ship prebuilt binaries for 13 platforms, so they need no compiler.

## License

MIT. The bundled libraries keep their own licenses, listed in
[`THIRD_PARTY_LICENSES`](https://github.com/mineygg/libdave-rs/blob/main/THIRD_PARTY_LICENSES).
