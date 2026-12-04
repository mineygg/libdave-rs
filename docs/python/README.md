# libdave-rs for Python

Documentation for **`libdave-rs`** on PyPI (import name `libdave_rs`), Python bindings for Discord's DAVE end-to-end encryption implementation. The API mirrors the [Node.js API](../node/README.md) in `snake_case`.

## Contents

- [Getting started](guides/getting-started.md)
- [Python API reference](api/python.md)
- [SessionManager](api/session-manager.md)
- [Session](api/session.md)
- [Encryptor, Decryptor, and KeyRatchet](api/crypto.md)
- [Types, statistics, failures, errors, and logging](api/types-and-logging.md)
- [Integration notes and lifecycle](guides/integration.md)

Looking for another language? See the [Node.js docs](../node/README.md) or the [Rust crate overview](../rust.md).

## Scope and accuracy

This reference follows the type stubs in `crates/libdave-py/python/libdave_rs/_native.pyi`, the Python layer in `crates/libdave-py/python/libdave_rs/`, and the PyO3 bindings in `crates/libdave-py/src/*.rs`.

`scripts/check-parity.py` fails CI if anything the Node.js package exports is missing from Python, so the [Node.js reference](../node/README.md) is a good guide to behavior that is not repeated here.

## Links

- Repository: https://github.com/mineygg/libdave-rs
- Python package notes: [crates/libdave-py](../../crates/libdave-py)
- Upstream implementation: https://github.com/discord/libdave
- PyO3: https://pyo3.rs/
