//! Exceptions and argument helpers shared by every class.

use std::sync::{Mutex, PoisonError};

use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;

pyo3::create_exception!(
    libdave_rs,
    DaveError,
    PyException,
    "Base class for libdave errors."
);
pyo3::create_exception!(
    libdave_rs,
    DestroyedError,
    DaveError,
    "Raised when an object is used after `destroy()`."
);

pub(crate) fn to_py(error: libdave_rs::Error) -> PyErr {
    match error {
        // A bad argument is the caller's mistake, so surface it the Pythonic way.
        libdave_rs::Error::InvalidArgument(_) => PyValueError::new_err(error.to_string()),
        _ => DaveError::new_err(error.to_string()),
    }
}

pub(crate) fn destroyed(what: &str) -> PyErr {
    DestroyedError::new_err(format!("{what} has been destroyed"))
}

/// Runs `f` on the wrapped handle with the GIL released.
///
/// Every libdave call goes through here: audio frames are encrypted per packet, so other
/// Python threads must keep running meanwhile. The lock is taken inside the detached section.
pub(crate) fn with<T: Send, R: Send>(
    py: Python<'_>,
    cell: &Mutex<Option<T>>,
    what: &'static str,
    f: impl FnOnce(&mut T) -> R + Send,
) -> PyResult<R> {
    py.detach(move || {
        let mut guard = cell.lock().unwrap_or_else(PoisonError::into_inner);
        guard.as_mut().map(f)
    })
    .ok_or_else(|| destroyed(what))
}

/// Drops the wrapped handle now instead of waiting for garbage collection.
pub(crate) fn destroy<T: Send>(py: Python<'_>, cell: &Mutex<Option<T>>) {
    let old = py.detach(|| cell.lock().unwrap_or_else(PoisonError::into_inner).take());
    // Freed outside the lock; libdave teardown can be slow.
    py.detach(move || drop(old));
}

/// Accepts a snowflake as an `int` or a decimal `str`.
pub(crate) fn parse_snowflake(value: &Bound<'_, PyAny>, what: &str) -> PyResult<u64> {
    let invalid = || PyValueError::new_err(format!("{what} must be an unsigned 64-bit integer"));
    if let Ok(number) = value.extract::<u64>() {
        return Ok(number);
    }
    match value.extract::<String>() {
        Ok(text) => text.trim().parse().map_err(|_| invalid()),
        Err(_) => Err(invalid()),
    }
}

/// libdave identifies users by decimal strings; accept an `int` too.
pub(crate) fn parse_user_id(value: &Bound<'_, PyAny>) -> PyResult<String> {
    if let Ok(number) = value.extract::<u64>() {
        return Ok(number.to_string());
    }
    value
        .extract::<String>()
        .map_err(|_| PyValueError::new_err("user id must be an int or a str"))
}

pub(crate) fn parse_media_type(value: i64) -> PyResult<libdave_rs::MediaType> {
    match value {
        0 => Ok(libdave_rs::MediaType::Audio),
        1 => Ok(libdave_rs::MediaType::Video),
        _ => Err(PyValueError::new_err("invalid MediaType (expected 0 or 1)")),
    }
}

pub(crate) fn parse_codec(value: i64) -> PyResult<libdave_rs::Codec> {
    use libdave_rs::Codec::*;
    Ok(match value {
        0 => Unknown,
        1 => Opus,
        2 => Vp8,
        3 => Vp9,
        4 => H264,
        5 => H265,
        6 => Av1,
        _ => return Err(PyValueError::new_err("invalid Codec (expected 0-6)")),
    })
}
