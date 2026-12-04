# Rust API reference

## Crate exports

The crate root exports:

```rust
pub use crypto::{
    Decryptor, DecryptorStats, Encryptor, EncryptorStats, KeyRatchet, ProtocolVersionHandler,
};
pub use error::{DecryptError, EncryptError, Error, Result};
pub use manager::{CommitResult, SessionManager, WelcomeResult};
pub use session::{CommitOutcome, FailureHandler, Session, WelcomeOutcome};

// Defined at the root:
pub enum MediaType { /* ... */ }
pub enum Codec { /* ... */ }
pub enum LogSeverity { /* ... */ }
pub type LogSink = /* ... */;
pub fn max_supported_protocol_version() -> u16;
pub fn set_log_sink(sink: Option<LogSink>);
```

`Session`, `Encryptor`, `Decryptor` and `KeyRatchet` are thin RAII wrappers over the libdave C API. `SessionManager` implements the voice-gateway transition and epoch bookkeeping on top of them.

## Conventions

- **Ownership instead of `destroy()`.** Native objects are released when the value is dropped. There is no explicit destroy method.
- **Fallible calls return [`Result`](types-and-logging.md#errors).** Operations that can fail because of an invalid argument or an allocation failure return `Result<_, Error>`. Methods that cannot fail are infallible.
- **`Option` for "no output".** Methods return `Option` when the operation can legitimately produce nothing (for example `Session::process_proposals`).
- **Byte slices in, `Vec<u8>` out.** Binary inputs are `&[u8]`; outputs are owned `Vec<u8>`.
- **Integer types.** Protocol versions and transition IDs are `u16`, epochs and group IDs are `u64`, SSRCs are `u32`, user IDs are `&str`.
- **Threads.** `Session`, `Encryptor`, `Decryptor`, `KeyRatchet` and `SessionManager` are `Send`. The wrappers hold raw native handles, so they are not `Sync`. See [Integration notes](../guides/integration.md#threads).

## Top-level function

### `pub fn max_supported_protocol_version() -> u16`

Returns the highest DAVE protocol version supported by the linked libdave.

## API pages

- [SessionManager](session-manager.md)
- [Session](session.md)
- [Media cryptography](crypto.md)
- [Enums, result types, stats, errors, and logging](types-and-logging.md)
- [libdave-rs-sys](sys.md)

## Naming compared with the bindings

The Node.js package uses `camelCase` and Python uses `snake_case`. The Rust names are `snake_case` like Python's, with a few differences.

| Node.js / Python                                    | Rust                                                                     |
| --------------------------------------------------- | ------------------------------------------------------------------------ |
| `getMarshalledKeyPackage()`                         | `marshalled_key_package()` (no `get_` prefix)                            |
| `getKeyRatchet(id)`                                 | `Session::key_ratchet(id)`                                               |
| `getLastEpochAuthenticator()`                       | `Session::last_epoch_authenticator()`                                    |
| `getPairwiseFingerprint(v, id)`                     | `Session::pairwise_fingerprint(v, id)` or `request_pairwise_fingerprint` |
| `getMaxCiphertextByteSize(m, n)`                    | `Encryptor::max_ciphertext_size(m, n)`                                   |
| `getMaxPlaintextByteSize(m, n)`                     | `Decryptor::max_plaintext_size(m, n)`                                    |
| `getStats(m)`                                       | `stats(m)`                                                               |
| `passthroughMode` (getter)                          | `is_passthrough_mode()`                                                  |
| `manager.assignSsrcCodec(ssrc, codec)`              | `manager.encryptor_mut().assign_ssrc_to_codec(ssrc, codec)`              |
| `manager.getEncryptStats(m)`                        | `manager.encryptor_mut().stats(m)`                                       |
| `manager.getLastEpochAuthenticator()`               | `manager.session().last_epoch_authenticator()`                           |
| `takeFailures()` queue (max 64)                     | `FailureHandler` callback you provide                                    |
| `encrypt`/`decrypt` return `null`/`None` on failure | `Err(Error)`                                                             |
| `destroy()`                                         | drop the value                                                           |
