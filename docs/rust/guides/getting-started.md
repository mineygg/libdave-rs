# Getting started

## Requirements

- Rust 1.88 or newer (edition 2021).
- A C++17 compiler.
- Perl and `make`, only for the default bundled OpenSSL (see [Features](#features)).

libdave, mlspp and OpenSSL are compiled from source and linked statically, so no system libraries are required by default. Unlike the npm and PyPI packages, there is no prebuilt binary: Cargo builds the C++ sources as part of your build.

## Install

```sh
cargo add libdave-rs
```

## Features

| Feature            | Default | Meaning                                                                                       |
| ------------------ | ------- | --------------------------------------------------------------------------------------------- |
| `vendored-openssl` | yes     | Build OpenSSL from source. Disable it to link a system OpenSSL 3.0 or newer instead.          |
| `persistent-keys`  | no      | Enable libdave's on-disk persistent signature keys (Keychain, CNG, or key files by platform). |

To link a system OpenSSL, turn the default features off:

```toml
[dependencies]
libdave-rs = { version = "0.3", default-features = false }
```

`Session::new`'s `auth_session_id` only matters when `persistent-keys` is enabled.

## Basic usage

```rust
use libdave_rs::{max_supported_protocol_version, MediaType, SessionManager};

fn main() -> libdave_rs::Result<()> {
    let mut manager = SessionManager::new("42", 1_234_567_890, None)?;

    manager.add_user("43")?;
    manager.on_select_protocol_ack(max_supported_protocol_version())?;

    let key_package = manager.marshalled_key_package();
    // Send key_package to the Discord voice gateway as required by the DAVE flow.

    // Both calls return Result<Vec<u8>>; see "Errors" in the integration notes.
    let encrypted = manager.encrypt(MediaType::Audio, ssrc, &opus_frame);
    let decrypted = manager.decrypt("43", MediaType::Audio, &received_frame);
    Ok(())
}
```

## Identifiers

- The group (voice channel) ID is a `u64`.
- User IDs are decimal `&str` values, because libdave takes them as C strings. A user ID containing a NUL byte is rejected with `Error::InvalidArgument`.
- User IDs inside results (`CommitOutcome::roster`, `WelcomeOutcome::roster`) are `u64`.

## Choose an API layer

Use `SessionManager` for the voice-gateway-oriented integration. It owns a `Session`, one `Encryptor` and one `Decryptor` per remote user, and keeps them in sync with the gateway's opcodes.

Use `Session`, `Encryptor` and `Decryptor` directly when you need to manage the MLS session and media cryptography separately. These lower-level types require the caller to coordinate the protocol flow correctly.

The `libdave-rs-sys` crate exposes the raw C API. Most users never need it; see [libdave-rs-sys](../api/sys.md).
