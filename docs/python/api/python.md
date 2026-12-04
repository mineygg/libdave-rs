# Python API reference

## Package exports

```python
from libdave_rs import (
    Codec,
    CommitOutcome,
    DaveError,
    DaveSessionManager,  # alias of SessionManager
    DecryptStats,
    Decryptor,
    DestroyedError,
    EncryptStats,
    Encryptor,
    KeyRatchet,
    LogEntry,
    LogSeverity,
    MediaType,
    MlsCommitResult,
    MlsFailure,
    MlsWelcomeResult,
    Session,
    SessionManager,
    WelcomeOutcome,
    enable_logging,
    max_supported_protocol_version,
    set_log_sink,
)
```

`libdave_rs.__version__` holds the package version.

## Conventions

- Method and property names are the Node.js names in `snake_case`, with the same parameters in the same order.
- Binary inputs accept `bytes` or `bytearray`; outputs are `bytes`.
- IDs (users and groups) accept an `int` or a decimal `str`. IDs in results are `str`.
- `MediaType`, `Codec` and `LogSeverity` are `IntEnum`s, so bare integers are accepted wherever an enum is expected. An out-of-range value raises `ValueError`.
- Methods that return `bytes | None` use `None` when the operation produced no frame/message or could not be completed as described by that method.
- Bad arguments raise `ValueError` or `TypeError`. libdave failures raise [`DaveError`](types-and-logging.md#errors). Calls on a destroyed object raise `DestroyedError`.
- Every native call releases the GIL. Objects are thread-safe: calls on the same object are serialized, and calls on different objects run in parallel.
- `SessionManager`, `Session`, `Encryptor` and `Decryptor` are context managers; leaving the `with` block calls `destroy()`.

## Top-level function

### `max_supported_protocol_version() -> int`

Returns the highest DAVE protocol version supported by the bundled libdave.

## API pages

- [SessionManager](session-manager.md)
- [Session](session.md)
- [Media cryptography](crypto.md)
- [Enums, result objects, stats, failures, errors, and logs](types-and-logging.md)
