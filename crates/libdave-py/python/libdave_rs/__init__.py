"""Python bindings for Discord's DAVE end-to-end encryption (libdave), built on libdave-rs.

libdave, mlspp and OpenSSL are compiled in and linked statically, so the wheels have no
runtime dependencies.
"""

from __future__ import annotations

import logging
from typing import Callable, NamedTuple, Optional

from . import _native
from ._enums import Codec, LogSeverity, MediaType
from ._native import (
    CommitOutcome,
    DaveError,
    Decryptor,
    DecryptStats,
    DestroyedError,
    Encryptor,
    EncryptStats,
    KeyRatchet,
    MlsCommitResult,
    MlsFailure,
    MlsWelcomeResult,
    Session,
    SessionManager,
    WelcomeOutcome,
    max_supported_protocol_version,
)

#: The name the Node bindings use for :class:`SessionManager`.
DaveSessionManager = SessionManager

__version__: str = _native.__version__

__all__ = [
    "Codec",
    "CommitOutcome",
    "DaveError",
    "DaveSessionManager",
    "DecryptStats",
    "Decryptor",
    "DestroyedError",
    "EncryptStats",
    "Encryptor",
    "KeyRatchet",
    "LogEntry",
    "LogSeverity",
    "MediaType",
    "MlsCommitResult",
    "MlsFailure",
    "MlsWelcomeResult",
    "Session",
    "SessionManager",
    "WelcomeOutcome",
    "enable_logging",
    "max_supported_protocol_version",
    "set_log_sink",
]


class LogEntry(NamedTuple):
    """One libdave log message."""

    severity: LogSeverity
    file: str
    line: int
    message: str


def set_log_sink(callback: Optional[Callable[[LogEntry], None]]) -> None:
    """Route libdave's log output to ``callback`` (or stop with ``None``).

    The callback may run on any thread, including while libdave is encrypting or decrypting.
    Exceptions it raises are reported through :func:`sys.unraisablehook`.
    """
    if callback is None:
        _native.set_log_sink(None)
        return
    if not callable(callback):
        raise TypeError("callback must be callable")

    def adapter(severity: int, file: str, line: int, message: str) -> None:
        callback(LogEntry(LogSeverity(severity), file, line, message))

    _native.set_log_sink(adapter)


_LEVELS = {
    LogSeverity.VERBOSE: logging.DEBUG,
    LogSeverity.INFO: logging.INFO,
    LogSeverity.WARNING: logging.WARNING,
    LogSeverity.ERROR: logging.ERROR,
}


def enable_logging(logger: Optional[logging.Logger] = None) -> None:
    """Send libdave's log output to the standard :mod:`logging` module.

    Uses the ``libdave_rs`` logger unless ``logger`` is given.
    """
    target = logger if logger is not None else logging.getLogger("libdave_rs")

    def emit(entry: LogEntry) -> None:
        level = _LEVELS[entry.severity]
        if target.isEnabledFor(level):
            target.log(level, "%s (%s:%d)", entry.message, entry.file, entry.line)

    set_log_sink(emit)
