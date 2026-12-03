//! Python bindings for libdave-rs (Discord's DAVE end-to-end encryption).
//!
//! The compiled module is `libdave_rs._native`; the public API is re-exported from the
//! pure-Python `libdave_rs` package, which also adds the `IntEnum`s and logging helpers.

mod crypto;
mod error;
mod log;
mod manager;
mod session;
mod types;

use pyo3::prelude::*;

/// Highest DAVE protocol version supported by the linked libdave.
#[pyfunction]
fn max_supported_protocol_version() -> u16 {
    libdave_rs::max_supported_protocol_version()
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("DaveError", py.get_type::<error::DaveError>())?;
    m.add("DestroyedError", py.get_type::<error::DestroyedError>())?;

    m.add_function(wrap_pyfunction!(max_supported_protocol_version, m)?)?;
    m.add_function(wrap_pyfunction!(log::set_log_sink, m)?)?;

    m.add_class::<crypto::KeyRatchet>()?;
    m.add_class::<crypto::Encryptor>()?;
    m.add_class::<crypto::Decryptor>()?;
    m.add_class::<session::Session>()?;
    m.add_class::<manager::SessionManager>()?;
    m.add_class::<types::MlsFailure>()?;
    m.add_class::<types::EncryptStats>()?;
    m.add_class::<types::DecryptStats>()?;
    m.add_class::<types::MlsCommitResult>()?;
    m.add_class::<types::MlsWelcomeResult>()?;
    m.add_class::<types::CommitOutcome>()?;
    m.add_class::<types::WelcomeOutcome>()?;
    Ok(())
}
