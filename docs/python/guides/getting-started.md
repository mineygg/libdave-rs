# Getting started

## Requirements

- CPython 3.9 or newer.
- A supported platform. See [Platforms](../../../README.md#platforms) in the repository README.

libdave, mlspp and OpenSSL are compiled in and linked statically, so the wheels have no runtime dependencies. One `abi3` wheel per platform covers every CPython 3.9+, and a normal `pip install` does not require a local Rust or C++ toolchain.

## Install

```sh
pip install libdave-rs
```

## Basic usage

```python
import libdave_rs as dave
from libdave_rs import MediaType

print(dave.max_supported_protocol_version())

with dave.SessionManager(self_user_id=42, group_id=1234567890) as manager:
    manager.add_user(43)
    manager.on_select_protocol_ack(dave.max_supported_protocol_version())
    key_package = manager.get_marshalled_key_package()
    # Send key_package to the Discord voice gateway as required by the DAVE flow.

    encrypted = manager.encrypt(MediaType.AUDIO, ssrc, opus_frame)
    decrypted = manager.decrypt(MediaType.AUDIO, 43, received_frame)

    # Both frame methods return bytes | None.
```

`DaveSessionManager` is the Node.js name for `SessionManager`. Both names refer to the same class.

## Identifiers

User and group IDs are Discord snowflakes. Pass an `int` or its decimal `str`; Python integers are arbitrary precision, so there is no rounding concern as there is in JavaScript. User IDs returned by the library (for example `roster`) are always `str`.

## Binary data

Binary inputs may be `bytes` or `bytearray`. Binary outputs are `bytes`.

## Choose an API layer

Use `SessionManager` for the voice-gateway-oriented integration. It owns transition and epoch bookkeeping and coordinates media encryptors/decryptors.

Use `Session`, `Encryptor`, and `Decryptor` when you need to manage the MLS session and media cryptography separately. These lower-level classes require the caller to coordinate the protocol flow correctly.

## Typing

The package ships a `py.typed` marker and type stubs, so editors and type checkers see the full API.
