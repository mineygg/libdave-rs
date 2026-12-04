# libdave-rs for Node.js

Documentation for **`@mineygg/libdave-rs`**, the prebuilt Node.js bindings for Discord's DAVE end-to-end encryption implementation.

## Contents

- [Getting started](guides/getting-started.md)
- [Node.js API reference](api/nodejs.md)
- [DaveSessionManager](api/dave-session-manager.md)
- [Session](api/session.md)
- [Encryptor, Decryptor, and KeyRatchet](api/crypto.md)
- [Types, statistics, failures, and logging](api/types-and-logging.md)
- [Integration notes and lifecycle](guides/integration.md)

Looking for another language? See the [Python docs](../python/README.md) or the [Rust crate overview](../rust.md).

## Scope and accuracy

This reference follows the repository's current `src/index.ts` exports and `crates/libdave-node/src/*.rs` napi-rs bindings. It documents the public JavaScript surface visible in those files.

APIs can change between releases; verify this reference against the version you install.

## Links

- Repository: https://github.com/mineygg/libdave-rs
- Upstream implementation: https://github.com/discord/libdave
- napi-rs: https://napi.rs/
