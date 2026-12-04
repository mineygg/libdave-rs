use std::sync::mpsc::Receiver;
use std::sync::Mutex;

use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::PyBytes;

use crate::crypto::KeyRatchet;
use crate::error::{destroy, parse_snowflake, parse_user_id, to_py, with, DaveError};
use crate::types::{ids, signatures, CommitOutcome, Failures, MlsFailure, WelcomeOutcome};

/// Waits for a fingerprint without holding the GIL or any object lock.
pub(crate) fn wait_fingerprint<'py>(
    py: Python<'py>,
    receiver: Receiver<Vec<u8>>,
) -> PyResult<Bound<'py, PyBytes>> {
    let fingerprint = py.detach(move || receiver.recv().unwrap_or_default());
    if fingerprint.is_empty() {
        return Err(unavailable());
    }
    Ok(PyBytes::new(py, &fingerprint))
}

/// The running asyncio loop; raises `RuntimeError` when called outside one.
pub(crate) fn running_loop(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    py.import("asyncio")?.call_method0("get_running_loop")
}

/// Same as [`wait_fingerprint`], but returns an `asyncio` future instead of blocking.
///
/// A helper thread waits for libdave; the result is handed to the event loop with
/// `call_soon_threadsafe`, and a future the caller already cancelled is left alone.
pub(crate) fn fingerprint_future<'py>(
    py: Python<'py>,
    event_loop: Bound<'py, PyAny>,
    receiver: Receiver<Vec<u8>>,
) -> PyResult<Bound<'py, PyAny>> {
    let future = event_loop.call_method0("create_future")?;
    let settle = py.eval(
        c"lambda future, value, error: None if future.cancelled() else (future.set_exception(error) if error is not None else future.set_result(value))",
        None,
        None,
    )?;

    let (event_loop, settle, target) = (
        event_loop.unbind(),
        settle.unbind(),
        future.clone().unbind(),
    );
    std::thread::Builder::new()
        .name("libdave-fingerprint".into())
        .spawn(move || {
            let fingerprint = receiver.recv().unwrap_or_default();
            Python::attach(|py| {
                let (value, error) = if fingerprint.is_empty() {
                    (py.None(), Some(unavailable().into_value(py)))
                } else {
                    (PyBytes::new(py, &fingerprint).into_any().unbind(), None)
                };
                // The loop may already be closed; nobody is waiting then.
                let _ = event_loop
                    .bind(py)
                    .call_method1("call_soon_threadsafe", (settle, target, value, error));
            });
        })
        .map_err(|e| DaveError::new_err(format!("could not start fingerprint thread: {e}")))?;
    Ok(future)
}

fn unavailable() -> PyErr {
    DaveError::new_err("pairwise fingerprint unavailable (no group yet, or unknown user)")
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
        version: u16,
        group_id: &Bound<'_, PyAny>,
        self_user_id: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let group = parse_snowflake(group_id, "group_id")?;
        let me = parse_user_id(self_user_id)?;
        with(py, &self.inner, "Session", |s| s.init(version, group, &me))?.map_err(to_py)
    }

    fn reset(&self, py: Python<'_>) -> PyResult<()> {
        with(py, &self.inner, "Session", |s| s.reset())
    }

    fn set_protocol_version(&self, py: Python<'_>, version: u16) -> PyResult<()> {
        with(py, &self.inner, "Session", |s| {
            s.set_protocol_version(version)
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

    fn add_recognized_user(&self, py: Python<'_>, user_id: &Bound<'_, PyAny>) -> PyResult<()> {
        let id = parse_user_id(user_id)?;
        with(py, &self.inner, "Session", |s| s.add_recognized_user(&id))?.map_err(to_py)
    }

    fn remove_recognized_user(&self, py: Python<'_>, user_id: &Bound<'_, PyAny>) -> PyResult<()> {
        let id = parse_user_id(user_id)?;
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
        user_id: &Bound<'_, PyAny>,
    ) -> PyResult<Option<KeyRatchet>> {
        let id = parse_user_id(user_id)?;
        let ratchet = with(py, &self.inner, "Session", |s| s.key_ratchet(&id))?.map_err(to_py)?;
        Ok(ratchet.map(|inner| KeyRatchet {
            inner: Mutex::new(inner),
        }))
    }

    fn get_last_epoch_authenticator<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = with(py, &self.inner, "Session", |s| s.last_epoch_authenticator())?;
        Ok(PyBytes::new(py, &bytes))
    }

    /// Derives the identity fingerprint shared with `user_id`, for out-of-band verification.
    ///
    /// Returns an awaitable (`await session.get_pairwise_fingerprint(version, user_id)`), like
    /// the Promise in the Node bindings. Must be called with an event loop running; use
    /// `get_pairwise_fingerprint_sync` anywhere else.
    fn get_pairwise_fingerprint<'py>(
        &self,
        py: Python<'py>,
        version: u16,
        user_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let id = parse_user_id(user_id)?;
        let event_loop = running_loop(py)?;
        let receiver = with(py, &self.inner, "Session", |s| {
            s.request_pairwise_fingerprint(version, &id)
        })?
        .map_err(to_py)?;
        fingerprint_future(py, event_loop, receiver)
    }

    /// Blocking form of `get_pairwise_fingerprint`; releases the GIL while it waits.
    fn get_pairwise_fingerprint_sync<'py>(
        &self,
        py: Python<'py>,
        version: u16,
        user_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let id = parse_user_id(user_id)?;
        let receiver = with(py, &self.inner, "Session", |s| {
            s.request_pairwise_fingerprint(version, &id)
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
