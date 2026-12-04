# Types, statistics, errors, and logging

## `MediaType`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaType {
    Audio = 0,
    Video = 1,
}
```

## `Codec`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Codec {
    Unknown = 0,
    Opus = 1,
    Vp8 = 2,
    Vp9 = 3,
    H264 = 4,
    H265 = 5,
    Av1 = 6,
}
```

Codec associated with an SSRC.

## Statistics

`EncryptorStats` and `DecryptorStats` are type aliases for the raw counter structs of `libdave-rs-sys`. They derive `Debug`, `Clone`, `Copy` and `Default`, all fields are public `u64`, and the field names are libdave's own `camelCase` names. You can read the fields without depending on the sys crate directly.

### `EncryptorStats`

| Field                    | Node.js / Python name |
| ------------------------ | --------------------- |
| `passthroughCount`       | `passthrough`         |
| `encryptSuccessCount`    | `success`             |
| `encryptFailureCount`    | `failure`             |
| `encryptDuration`        | `duration`            |
| `encryptAttempts`        | `attempts`            |
| `encryptMaxAttempts`     | `max_attempts`        |
| `encryptMissingKeyCount` | `missing_key`         |

### `DecryptorStats`

| Field                      | Node.js / Python name |
| -------------------------- | --------------------- |
| `passthroughCount`         | `passthrough`         |
| `decryptSuccessCount`      | `success`             |
| `decryptFailureCount`      | `failure`             |
| `decryptDuration`          | `duration`            |
| `decryptAttempts`          | `attempts`            |
| `decryptMissingKeyCount`   | `missing_key`         |
| `decryptInvalidNonceCount` | `invalid_nonce`       |

The fields mirror counters reported by libdave. The wrapper does not define units for the `*Duration` fields; do not assume a unit without checking the upstream implementation/version.

## Result types

| Type             | Fields                                                                               | Returned by                      |
| ---------------- | ------------------------------------------------------------------------------------ | -------------------------------- |
| `CommitResult`   | `ready: bool`, `failed: bool`                                                        | `SessionManager::on_mls_commit`  |
| `WelcomeResult`  | `ready: bool`                                                                        | `SessionManager::on_mls_welcome` |
| `CommitOutcome`  | `failed`, `ignored`, `roster: Vec<u64>`, `roster_signatures: BTreeMap<u64, Vec<u8>>` | `Session::process_commit`        |
| `WelcomeOutcome` | `roster: Vec<u64>`, `roster_signatures: BTreeMap<u64, Vec<u8>>`                      | `Session::process_welcome`       |

See [SessionManager](session-manager.md) and [Session](session.md) for the meaning of each field.

## Errors

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// libdave failed to allocate / create an object.
    CreateFailed(&'static str),
    /// An argument could not be passed to libdave (e.g. a user id containing a NUL byte).
    InvalidArgument(&'static str),
    /// Encryption failed with the given libdave result code.
    Encrypt(EncryptError),
    /// Decryption failed with the given libdave result code.
    Decrypt(DecryptError),
}

pub type Result<T> = std::result::Result<T, Error>;
```

`Error` implements `Display` and `std::error::Error`.

### `EncryptError`

Result codes of the encrypt call other than success.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptError {
    EncryptionFailure,
    MissingKeyRatchet,
    MissingCryptor,
    TooManyAttempts,
    Unknown(u32),
}
```

### `DecryptError`

Result codes of the decrypt call other than success.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecryptError {
    DecryptionFailure,
    MissingKeyRatchet,
    InvalidNonce,
    MissingCryptor,
    Unknown(u32),
}
```

`Unknown(code)` carries any result code this crate does not recognize, so a newer libdave does not cause a panic.

## Logging

### `LogSeverity`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogSeverity {
    Verbose,
    Info,
    Warning,
    Error,
}
```

Ordered from least to most severe, so `severity >= LogSeverity::Warning` works for filtering.

### `LogSink`

```rust
pub type LogSink = Box<dyn Fn(LogSeverity, &str, i32, &str) + Send + Sync>;
```

Called as `(severity, file, line, message)`.

### `pub fn set_log_sink(sink: Option<LogSink>)`

Installs (or removes, with `None`) a process-wide sink for libdave's log output.

The sink is called synchronously, on whichever thread libdave logs from, which can be while it is encrypting or decrypting. Keep it fast and do not block. Panics inside the sink are caught and discarded. Only one sink is installed at a time; installing another replaces the previous one. Messages that libdave reports with a severity outside the four above are dropped.

```rust
use libdave_rs::{set_log_sink, LogSeverity};

set_log_sink(Some(Box::new(|severity, file, line, message| {
    if severity >= LogSeverity::Warning {
        eprintln!("[libdave] {file}:{line} {message}");
    }
})));

// Later:
set_log_sink(None);
```
