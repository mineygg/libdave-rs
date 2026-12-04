# Types, statistics, failures, errors, and logging

## Enums

All three are `IntEnum`s, so the native layer accepts either the member or a bare `int`.

### `MediaType`

```python
class MediaType(IntEnum):
    AUDIO = 0
    VIDEO = 1
```

### `Codec`

```python
class Codec(IntEnum):
    UNKNOWN = 0
    OPUS = 1
    VP8 = 2
    VP9 = 3
    H264 = 4
    H265 = 5
    AV1 = 6
```

Codec associated with an SSRC.

## Statistics

All statistic fields are read-only `int` attributes.

### `EncryptStats`

`success`, `failure`, `passthrough`, `missing_key`, `attempts`, `max_attempts`, `duration`.

### `DecryptStats`

`success`, `failure`, `passthrough`, `missing_key`, `invalid_nonce`, `attempts`, `duration`.

The fields mirror counters reported by libdave. The wrapper does not define units for `duration`; do not assume a unit without checking the upstream implementation/version.

## MLS result and failure objects

| Class              | Attributes                                                                                  |
| ------------------ | ------------------------------------------------------------------------------------------- |
| `MlsCommitResult`  | `ready: bool`, `failed: bool`                                                               |
| `MlsWelcomeResult` | `ready: bool`                                                                               |
| `MlsFailure`       | `source: str`, `reason: str`                                                                |
| `CommitOutcome`    | `failed: bool`, `ignored: bool`, `roster: list[str]`, `roster_signatures: dict[str, bytes]` |
| `WelcomeOutcome`   | `roster: list[str]`, `roster_signatures: dict[str, bytes]`                                  |

`take_failures()` on `Session` and `SessionManager` drains the queued failure list. The queue retains at most 64 recent entries, dropping the oldest entry when full.

## Errors

| Exception        | Base        | Raised when                                                            |
| ---------------- | ----------- | ---------------------------------------------------------------------- |
| `DaveError`      | `Exception` | libdave reports a failure.                                             |
| `DestroyedError` | `DaveError` | An object is used after `destroy()` or after leaving its `with` block. |

Invalid arguments raise `ValueError` (for example an out-of-range `MediaType`, or an ID that is not an unsigned 64-bit integer) or `TypeError`.

## Logging

### `LogSeverity`

```python
class LogSeverity(IntEnum):
    VERBOSE = 0
    INFO = 1
    WARNING = 2
    ERROR = 3
```

### `LogEntry`

A `NamedTuple` with the fields `severity: LogSeverity`, `file: str`, `line: int` and `message: str`.

### `set_log_sink(callback: Callable[[LogEntry], None] | None) -> None`

Installs a process-wide callback for libdave log messages. Pass `None` to remove it. libdave prints to stdout by default; installing a sink replaces that output.

The callback may run on any thread, including while libdave is encrypting or decrypting. Exceptions it raises are reported through `sys.unraisablehook`. Raises `TypeError` if `callback` is not callable.

```python
from libdave_rs import LogSeverity, set_log_sink

def on_log(entry):
    if entry.severity == LogSeverity.ERROR:
        print(f"[libdave] {entry.file}:{entry.line}", entry.message)

set_log_sink(on_log)

# Later:
set_log_sink(None)
```

Only one process-wide sink is installed at a time. Installing another replaces the previous one.

### `enable_logging(logger: logging.Logger | None = None) -> None`

Sends libdave's log output to the standard `logging` module, using the `libdave_rs` logger unless `logger` is given. Severities map to `DEBUG`, `INFO`, `WARNING` and `ERROR`. This also replaces the stdout output and any sink set with `set_log_sink`.

```python
import logging
import libdave_rs

logging.basicConfig(level=logging.INFO)
libdave_rs.enable_logging()
```
