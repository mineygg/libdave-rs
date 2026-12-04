# `libdave-rs-sys`

Raw FFI bindings to Discord's [libdave](https://github.com/discord/libdave) C API (`dave/dave.h`), built from bundled C++ sources (libdave, mlspp and nlohmann/json).

Most users want the safe [`libdave-rs`](https://crates.io/crates/libdave-rs) crate instead, which wraps everything below. Reach for the sys crate only if you need a libdave call the safe crate does not expose, or you are writing your own wrapper.

```sh
cargo add libdave-rs-sys
```

## Features

| Feature            | Default | Meaning                                                                    |
| ------------------ | ------- | -------------------------------------------------------------------------- |
| `vendored-openssl` | yes     | Build OpenSSL from source. Disable to link a system OpenSSL 3.0 or newer.  |
| `persistent-keys`  | no      | Enable libdave's on-disk persistent signature keys.                        |

`libdave-rs` forwards both features. It depends on the sys crate with default features off and re-enables `vendored-openssl` through its own default.

## Building

- A C++17 compiler.
- With `vendored-openssl`: Perl and `make`.
- `persistent-keys` links platform libraries: the `CoreFoundation` and `Security` frameworks on macOS, and `ncrypt` and `crypt32` on Windows.

The crate declares `links = "dave"`. Its `build.rs` compiles libdave and mlspp straight from the vendored sources, bypassing CMake, and OpenSSL comes from `openssl-sys`.

When building from a git checkout, initialize the submodules first, or the build stops with a message saying the vendored sources are missing:

```sh
git submodule update --init
```

The published crate already includes the sources it compiles.

## What it exports

Everything is `unsafe` to call. Names follow the C header.

**Opaque handles** (pointer aliases to zero-sized `#[repr(C)]` structs):
`DAVESessionHandle`, `DAVECommitResultHandle`, `DAVEWelcomeResultHandle`, `DAVEKeyRatchetHandle`, `DAVEEncryptorHandle`, `DAVEDecryptorHandle`.

**Constants** (`u32` aliases):
- `DAVECodec`: `DAVE_CODEC_UNKNOWN` to `DAVE_CODEC_AV1` (0 to 6).
- `DAVEMediaType`: `DAVE_MEDIA_TYPE_AUDIO` (0), `DAVE_MEDIA_TYPE_VIDEO` (1).
- `DAVEEncryptorResultCode`: `DAVE_ENCRYPTOR_RESULT_CODE_SUCCESS` (0), `..._ENCRYPTION_FAILURE`, `..._MISSING_KEY_RATCHET`, `..._MISSING_CRYPTOR`, `..._TOO_MANY_ATTEMPTS`.
- `DAVEDecryptorResultCode`: `DAVE_DECRYPTOR_RESULT_CODE_SUCCESS` (0), `..._DECRYPTION_FAILURE`, `..._MISSING_KEY_RATCHET`, `..._INVALID_NONCE`, `..._MISSING_CRYPTOR`.
- `DAVELoggingSeverity`: `DAVE_LOGGING_SEVERITY_VERBOSE` to `..._ERROR` (0 to 3), plus `DAVE_LOGGING_SEVERITY_NONE` (4).

**Callback types:** `DAVEMLSFailureCallback`, `DAVEPairwiseFingerprintCallback`, `DAVEEncryptorProtocolVersionChangedCallback`, `DAVELogSinkCallback`.

**Stats structs:** `DAVEEncryptorStats` and `DAVEDecryptorStats` (`#[repr(C)]`, all `u64`). These are what `libdave_rs::EncryptorStats` and `DecryptorStats` alias.

**Functions**, grouped:
- Version and memory: `daveMaxSupportedProtocolVersion`, `daveFree`.
- Session: `daveSessionCreate`, `daveSessionDestroy`, `daveSessionInit`, `daveSessionReset`, `daveSessionSetProtocolVersion`, `daveSessionGetProtocolVersion`, `daveSessionGetLastEpochAuthenticator`, `daveSessionSetExternalSender`, `daveSessionAddRecognizedUser`, `daveSessionRemoveRecognizedUser`, `daveSessionProcessProposals`, `daveSessionProcessCommit`, `daveSessionProcessWelcome`, `daveSessionGetMarshalledKeyPackage`, `daveSessionGetKeyRatchet`, `daveSessionGetPairwiseFingerprint`.
- Key ratchet: `daveKeyRatchetDestroy`.
- Commit and welcome results: `daveCommitResultIsFailed`, `daveCommitResultIsIgnored`, `daveCommitResultGetRosterMemberIds`, `daveCommitResultGetRosterMemberSignature`, `daveCommitResultDestroy`, and the matching `daveWelcomeResult*` functions.
- Encryptor: `daveEncryptorCreate`, `daveEncryptorDestroy`, `daveEncryptorSetKeyRatchet`, `daveEncryptorSetPassthroughMode`, `daveEncryptorAssignSsrcToCodec`, `daveEncryptorGetProtocolVersion`, `daveEncryptorGetMaxCiphertextByteSize`, `daveEncryptorHasKeyRatchet`, `daveEncryptorIsPassthroughMode`, `daveEncryptorEncrypt`, `daveEncryptorSetProtocolVersionChangedCallback`, `daveEncryptorGetStats`.
- Decryptor: `daveDecryptorCreate`, `daveDecryptorDestroy`, `daveDecryptorTransitionToKeyRatchet`, `daveDecryptorTransitionToPassthroughMode`, `daveDecryptorDecrypt`, `daveDecryptorGetMaxPlaintextByteSize`, `daveDecryptorGetStats`.
- Logging: `daveSetLogSinkCallback`.

## Using it safely

The safe crate follows these rules, and so should any direct caller:

- Buffers that libdave allocates (key packages, roster arrays, signatures, commit/welcome bytes) must be copied out and released with `daveFree`.
- Every handle returned by a `...Create` or result-returning call must be released with its matching `...Destroy`.
- A roster member ID passed to a `...GetRosterMemberSignature` call must come from the same result handle's roster.
- Callback `user_data` must outlive the object it was registered on. libdave cannot unregister the encryptor's protocol-version callback, so the safe crate passes a null `user_data` to disable it and ignores null in its trampoline.
- Do not let a panic unwind out of a callback; catch it, as the safe crate does.

For the exact C semantics, see `dave/dave.h` in the [upstream repository](https://github.com/discord/libdave).
