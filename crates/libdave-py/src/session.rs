use std::sync::mpsc::Receiver;
use std::sync::Mutex;

use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::PyBytes;

use crate::crypto::KeyRatchet;
use crate::error::{destroy, snowflake, to_py, user_id, with, DaveError};
use crate::types::{ids, signatures, CommitOutcome, Failures, MlsFailure, WelcomeOutcome};

/// Waits for a fingerprint without holding the GIL or any object lock.
pub(crate) fn wait_fingerprint<'py>(
    py: Python<'py>,
    receiver: Receiver<Vec<u8>>,
) -> PyResult<Bound<'py, PyBytes>> {
    let fingerprint = py.detach(move || receiver.recv().unwrap_or_default());
    if fingerprint.is_empty() {
        return Err(DaveError::new_err(
            "pairwise fingerprint unavailable (no group yet, or unknown user)",
        ));
    }
    Ok(PyBytes::new(py, &fingerprint))
}

/// A DAVE MLS session.
#[pyclass(frozen, module = "libdave_rs")]
pub struct Session {
    inner: Mutex<Option<libdave_rs::Session>>,
    failures: Failures,
}

#[pymethods]
impl Session {
    #[new]
    #[pyo3(signature = (auth_session_id=None))]
    fn new(auth_session_id: Option<&str>) -> PyResult<Self> {
        let failures = Failures::default();
        let session =
            libdave_rs::Session::new(auth_session_id, Some(failures.handler())).map_err(to_py)?;
        Ok(Self {
            inner: Mutex::new(Some(session)),
            failures,
        })
    }

    /// Returns (and clears) the MLS failures libdave reported since the last call.
    fn take_failures(&self) -> Vec<MlsFailure> {
        self.failures.take()
    }

    /// Starts (or restarts) the session for `group_id` as `self_user_id`.
    fn init(
        &self,
        py: Python<'_>,
        protocol_version: u16,
        group_id: &Bound<'_, PyAny>,
        self_user_id: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let group = snowflake(group_id, "group_id")?;
        let me = user_id(self_user_id)?;
        with(py, &self.inner, "Session", |s| {
            s.init(protocol_version, group, &me)
        })?
        .map_err(to_py)
    }

    fn reset(&self, py: Python<'_>) -> PyResult<()> {
        with(py, &self.inner, "Session", |s| s.reset())
    }

    fn set_protocol_version(&self, py: Python<'_>, protocol_version: u16) -> PyResult<()> {
        with(py, &self.inner, "Session", |s| {
            s.set_protocol_version(protocol_version)
        })
    }

    #[getter]
    fn protocol_version(&self, py: Python<'_>) -> PyResult<u16> {
        with(py, &self.inner, "Session", |s| s.protocol_version())
    }

    fn set_external_sender(&self, py: Python<'_>, external_sender: PyBackedBytes) -> PyResult<()> {
        with(py, &self.inner, "Session", |s| {
            s.set_external_sender(&external_sender)
        })
    }

    fn add_recognized_user(&self, py: Python<'_>, user: &Bound<'_, PyAny>) -> PyResult<()> {
        let id = user_id(user)?;
        with(py, &self.inner, "Session", |s| s.add_recognized_user(&id))?.map_err(to_py)
    }

    fn remove_recognized_user(&self, py: Python<'_>, user: &Bound<'_, PyAny>) -> PyResult<()> {
        let id = user_id(user)?;
        with(py, &self.inner, "Session", |s| {
            s.remove_recognized_user(&id)
        })?
        .map_err(to_py)
    }

    /// Returns the commit/welcome bytes to send back, if any.
    fn process_proposals<'py>(
        &self,
        py: Python<'py>,
        proposals: PyBackedBytes,
    ) -> PyResult<Option<Bound<'py, PyBytes>>> {
        let out = with(py, &self.inner, "Session", |s| {
            s.process_proposals(&proposals)
        })?;
        Ok(out.map(|bytes| PyBytes::new(py, &bytes)))
    }

    fn process_commit(&self, py: Python<'_>, commit: PyBackedBytes) -> PyResult<CommitOutcome> {
        let outcome = with(py, &self.inner, "Session", |s| s.process_commit(&commit))?;
        Ok(CommitOutcome {
            failed: outcome.failed,
            ignored: outcome.ignored,
            roster: ids(outcome.roster),
            roster_signatures: signatures(py, outcome.roster_signatures)?.unbind(),
        })
    }

    fn process_welcome(
        &self,
        py: Python<'_>,
        welcome: PyBackedBytes,
    ) -> PyResult<Option<WelcomeOutcome>> {
        let Some(outcome) = with(py, &self.inner, "Session", |s| s.process_welcome(&welcome))?
        else {
            return Ok(None);
        };
        Ok(Some(WelcomeOutcome {
            roster: ids(outcome.roster),
            roster_signatures: signatures(py, outcome.roster_signatures)?.unbind(),
        }))
    }

    fn get_marshalled_key_package<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = with(py, &self.inner, "Session", |s| s.marshalled_key_package())?;
        Ok(PyBytes::new(py, &bytes))
    }

    /// The key ratchet for `user`, or `None` if libdave has none for them yet.
    fn get_key_ratchet(
        &self,
        py: Python<'_>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Option<KeyRatchet>> {
        let id = user_id(user)?;
        let ratchet = with(py, &self.inner, "Session", |s| s.key_ratchet(&id))?.map_err(to_py)?;
        Ok(ratchet.map(|inner| KeyRatchet {
            inner: Mutex::new(inner),
        }))
    }

    fn get_last_epoch_authenticator<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = with(py, &self.inner, "Session", |s| s.last_epoch_authenticator())?;
        Ok(PyBytes::new(py, &bytes))
    }

    /// Pairwise identity fingerprint with `user`, for out-of-band verification.
    ///
    /// Blocks until libdave has derived it (the GIL is released meanwhile). From asyncio use
    /// `await asyncio.to_thread(session.get_pairwise_fingerprint, ...)`.
    fn get_pairwise_fingerprint<'py>(
        &self,
        py: Python<'py>,
        protocol_version: u16,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let id = user_id(user)?;
        let receiver = with(py, &self.inner, "Session", |s| {
            s.request_pairwise_fingerprint(protocol_version, &id)
        })?
        .map_err(to_py)?;
        wait_fingerprint(py, receiver)
    }

    /// Frees the native session now instead of waiting for garbage collection.
    fn destroy(&self, py: Python<'_>) {
        destroy(py, &self.inner);
    }

    fn __enter__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    #[pyo3(signature = (_exc_type=None, _exc_value=None, _traceback=None))]
    fn __exit__(
        &self,
        py: Python<'_>,
        _exc_type: Option<&Bound<'_, PyAny>>,
        _exc_value: Option<&Bound<'_, PyAny>>,
        _traceback: Option<&Bound<'_, PyAny>>,
    ) {
        destroy(py, &self.inner);
    }
}
