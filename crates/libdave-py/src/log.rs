use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;

fn severity(level: libdave_rs::LogSeverity) -> u8 {
    match level {
        libdave_rs::LogSeverity::Verbose => 0,
        libdave_rs::LogSeverity::Info => 1,
        libdave_rs::LogSeverity::Warning => 2,
        libdave_rs::LogSeverity::Error => 3,
    }
}

/// Installs (or, with `None`, removes) a process-wide sink for libdave's log output.
///
/// `callback(severity: int, file: str, line: int, message: str)` may be called from any
/// thread. See `libdave_rs.set_log_sink` for the typed wrapper.
#[pyfunction]
#[pyo3(signature = (callback=None))]
pub fn set_log_sink(py: Python<'_>, callback: Option<Bound<'_, PyAny>>) -> PyResult<()> {
    let sink: Option<libdave_rs::LogSink> = match callback {
        None => None,
        Some(callback) => {
            if !callback.is_callable() {
                return Err(PyTypeError::new_err("callback must be callable"));
            }
            let callback = callback.unbind();
            Some(Box::new(move |level, file, line, message| {
                Python::attach(|py| {
                    if let Err(error) = callback.call1(py, (severity(level), file, line, message)) {
                        error.write_unraisable(py, None);
                    }
                });
            }))
        }
    };
    // libdave may be logging (holding the sink's read lock, waiting for the GIL) while we hold
    // the GIL and want the write lock; releasing the GIL here avoids that deadlock.
    py.detach(move || libdave_rs::set_log_sink(sink));
    Ok(())
}
