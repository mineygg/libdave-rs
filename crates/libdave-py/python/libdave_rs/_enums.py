"""Integer enums mirroring libdave's C API. They are plain ``int`` subclasses, so the native
layer accepts them (or bare ints) wherever a media type or codec is expected."""

from enum import IntEnum


class MediaType(IntEnum):
    """Media type of a frame."""

    AUDIO = 0
    VIDEO = 1


class Codec(IntEnum):
    """Codec carried by an SSRC."""

    UNKNOWN = 0
    OPUS = 1
    VP8 = 2
    VP9 = 3
    H264 = 4
    H265 = 5
    AV1 = 6


class LogSeverity(IntEnum):
    """Severity of a libdave log message."""

    VERBOSE = 0
    INFO = 1
    WARNING = 2
    ERROR = 3
