# libdave-rs for Rust

Documentation for the **`libdave-rs`** crate (imported as `libdave_rs`), safe Rust bindings to Discord's DAVE end-to-end encryption implementation, plus the low-level **`libdave-rs-sys`** crate it is built on.

The Node.js and Python packages are thin layers over these crates, so the concepts, the protocol flow and most method names carry over. The [Node.js](../node/README.md) and [Python](../python/README.md) docs are good companions.

## Contents

- [Getting started](guides/getting-started.md)
- [Rust API reference](api/rust.md)
- [SessionManager](api/session-manager.md)
- [Session](api/session.md)
- [Encryptor, Decryptor, and KeyRatchet](api/crypto.md)
- [Types, statistics, errors, and logging](api/types-and-logging.md)
- [libdave-rs-sys (raw FFI)](api/sys.md)
- [Integration notes and lifecycle](guides/integration.md)

Looking for another language? See the [Node.js docs](../node/README.md) or the [Python docs](../python/README.md).

## Scope and accuracy

This reference follows `crates/libdave/src/*.rs` and `crates/libdave-sys/src/lib.rs` in this repository. Signatures are given as they appear in the source.

For generated rustdoc of the exact revision you depend on, run:

```sh
cargo doc --no-deps --open
```

## Links

- Repository: https://github.com/mineygg/libdave-rs
- Upstream implementation: https://github.com/discord/libdave
- crates.io: https://crates.io/crates/libdave-rs and https://crates.io/crates/libdave-rs-sys
