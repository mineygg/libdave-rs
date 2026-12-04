use std::sync::Mutex;

use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::PyBytes;

use crate::error::{
    destroy, parse_codec, parse_media_type, parse_snowflake, parse_user_id, to_py, with,
};
use crate::session::{fingerprint_future, running_loop, wait_fingerprint};
use crate::types::{
    DecryptStats, EncryptStats, Failures, MlsCommitResult, MlsFailure, MlsWelcomeResult,
};

/// Voice-gateway DAVE bookkeeping (transitions, epochs, per-user ratchets) on top of a
/// session, one encryptor and one decryptor per remote user.
#[pyclass(frozen, module = "libdave_rs")]
pub struct SessionManager {
    inner: Mutex<Option<libdave_rs::SessionManager>>,
    failures: Failures,
}

#[pymethods]
impl SessionManager {
    #[new]
    fn new(self_user_id: &Bound<'_, PyAny>, group_id: &Bound<'_, PyAny>) -> PyResult<Self> {
        let me = parse_user_id(self_user_id)?;
        let group = parse_snowflake(group_id, "group_id")?;
        let failures = Failures::default();
        let manager =
            libdave_rs::SessionManager::new(me, group, Some(failures.handler())).map_err(to_py)?;
        Ok(Self {
            inner: Mutex::new(Some(manager)),
            failures,
        })
    }

    /// Returns (and clears) the MLS failures libdave reported since the last call.
    fn take_failures(&self) -> Vec<MlsFailure> {
        self.failures.take()
    }

    #[getter]
    fn protocol_version(&self, py: Python<'_>) -> PyResult<u16> {
        with(py, &self.inner, "SessionManager", |m| m.protocol_version())
    }

    fn add_user(&self, py: Python<'_>, user_id: &Bound<'_, PyAny>) -> PyResult<()> {
        let id = parse_user_id(user_id)?;
        with(py, &self.inner, "SessionManager", |m| m.add_user(&id))?.map_err(to_py)
    }

    fn remove_user(&self, py: Python<'_>, user_id: &Bound<'_, PyAny>) -> PyResult<()> {
        let id = parse_user_id(user_id)?;
        with(py, &self.inner, "SessionManager", |m| m.remove_user(&id))?.map_err(to_py)
    }

    /// `DAVE_SELECT_PROTOCOL_ACK`.
    fn on_select_protocol_ack(&self, py: Python<'_>, protocol_version: u16) -> PyResult<()> {
        with(py, &self.inner, "SessionManager", |m| {
            m.on_select_protocol_ack(protocol_version)
        })?
        .map_err(to_py)
    }

    /// `DAVE_PREPARE_TRANSITION`. Returns the transition id to acknowledge with
    /// `DAVE_TRANSITION_READY`, or `None` for the implicit transition 0.
    fn on_prepare_transition(
        &self,
        py: Python<'_>,
        transition_id: u16,
        protocol_version: u16,
    ) -> PyResult<Option<u16>> {
        with(py, &self.inner, "SessionManager", |m| {
            m.on_prepare_transition(transition_id, protocol_version)
        })?
        .map_err(to_py)
    }

    /// `DAVE_EXECUTE_TRANSITION`.
    fn on_execute_transition(&self, py: Python<'_>, transition_id: u16) -> PyResult<()> {
        with(py, &self.inner, "SessionManager", |m| {
            m.on_execute_transition(transition_id)
        })?
        .map_err(to_py)
    }

    /// `DAVE_PREPARE_EPOCH`. Epoch 1 starts a brand new MLS group.
    fn on_prepare_epoch(&self, py: Python<'_>, epoch: u64, protocol_version: u16) -> PyResult<()> {
        with(py, &self.inner, "SessionManager", |m| {
            m.on_prepare_epoch(epoch, protocol_version)
        })?
        .map_err(to_py)
    }

    /// `DAVE_MLS_EXTERNAL_SENDER_PACKAGE`.
    fn on_external_sender_package(&self, py: Python<'_>, data: PyBackedBytes) -> PyResult<()> {
        with(py, &self.inner, "SessionManager", |m| {
            m.on_external_sender_package(&data)
        })
    }

    /// `DAVE_MLS_PROPOSALS`. Returns the commit/welcome bytes to send back, if any.
    fn on_mls_proposals<'py>(
        &self,
        py: Python<'py>,
        proposals: PyBackedBytes,
    ) -> PyResult<Option<Bound<'py, PyBytes>>> {
        let out = with(py, &self.inner, "SessionManager", |m| {
            m.on_mls_proposals(&proposals)
        })?;
        Ok(out.map(|bytes| PyBytes::new(py, &bytes)))
    }

    /// `DAVE_MLS_ANNOUNCE_COMMIT_TRANSITION`.
    fn on_mls_commit(
        &self,
        py: Python<'_>,
        transition_id: u16,
        commit: PyBackedBytes,
    ) -> PyResult<MlsCommitResult> {
        let result = with(py, &self.inner, "SessionManager", |m| {
            m.on_mls_commit(transition_id, &commit)
        })?
        .map_err(to_py)?;
        Ok(MlsCommitResult {
            ready: result.ready,
            failed: result.failed,
        })
    }

    /// `DAVE_MLS_WELCOME`.
    fn on_mls_welcome(
        &self,
        py: Python<'_>,
        transition_id: u16,
        welcome: PyBackedBytes,
    ) -> PyResult<MlsWelcomeResult> {
        let result = with(py, &self.inner, "SessionManager", |m| {
            m.on_mls_welcome(transition_id, &welcome)
        })?
        .map_err(to_py)?;
        Ok(MlsWelcomeResult {
            ready: result.ready,
        })
    }

    /// The key package to send in `DAVE_MLS_KEY_PACKAGE`.
    fn get_marshalled_key_package<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = with(py, &self.inner, "SessionManager", |m| {
            m.marshalled_key_package()
        })?;
        Ok(PyBytes::new(py, &bytes))
    }

    fn assign_ssrc_codec(&self, py: Python<'_>, ssrc: u32, codec: i64) -> PyResult<()> {
        let codec = parse_codec(codec)?;
        with(py, &self.inner, "SessionManager", |m| {
            m.encryptor_mut().assign_ssrc_to_codec(ssrc, codec)
        })
    }

    /// Encrypts an outgoing frame. Returns `None` while no key is available (e.g. before the
    /// group is ready); the caller decides whether to drop or send the frame.
    fn encrypt<'py>(
        &self,
        py: Python<'py>,
        media_type: i64,
        ssrc: u32,
        frame: PyBackedBytes,
    ) -> PyResult<Option<Bound<'py, PyBytes>>> {
        let media = parse_media_type(media_type)?;
        let out = with(py, &self.inner, "SessionManager", |m| {
            m.encrypt(media, ssrc, &frame)
        })?;
        Ok(out.ok().map(|bytes| PyBytes::new(py, &bytes)))
    }

    /// Decrypts a frame received from `user`. Returns `None` if it cannot be decrypted.
    fn decrypt<'py>(
        &self,
        py: Python<'py>,
        media_type: i64,
        user_id: &Bound<'_, PyAny>,
        frame: PyBackedBytes,
    ) -> PyResult<Option<Bound<'py, PyBytes>>> {
        let id = parse_user_id(user_id)?;
        let media = parse_media_type(media_type)?;
        let out = with(py, &self.inner, "SessionManager", |m| {
            m.decrypt(&id, media, &frame)
        })?;
        Ok(out.ok().map(|bytes| PyBytes::new(py, &bytes)))
    }

    fn get_encrypt_stats(&self, py: Python<'_>, media_type: i64) -> PyResult<EncryptStats> {
        let media = parse_media_type(media_type)?;
        with(py, &self.inner, "SessionManager", |m| {
            m.encryptor_mut().stats(media).into()
        })
    }

    fn get_decrypt_stats(
        &self,
        py: Python<'_>,
        user_id: &Bound<'_, PyAny>,
        media_type: i64,
    ) -> PyResult<Option<DecryptStats>> {
        let id = parse_user_id(user_id)?;
        let media = parse_media_type(media_type)?;
        let stats = with(py, &self.inner, "SessionManager", |m| {
            m.decryptor_stats(&id, media)
        })?;
        Ok(stats.map(Into::into))
    }

    fn get_last_epoch_authenticator<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = with(py, &self.inner, "SessionManager", |m| {
            m.session().last_epoch_authenticator()
        })?;
        Ok(PyBytes::new(py, &bytes))
    }

    /// Derives the identity fingerprint shared with `user_id`. Awaitable, see
    /// `Session.get_pairwise_fingerprint`. (Not available on the Node manager.)
    fn get_pairwise_fingerprint<'py>(
        &self,
        py: Python<'py>,
        version: u16,
        user_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let id = parse_user_id(user_id)?;
        let event_loop = running_loop(py)?;
        let receiver = with(py, &self.inner, "SessionManager", |m| {
            m.session().request_pairwise_fingerprint(version, &id)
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
        let receiver = with(py, &self.inner, "SessionManager", |m| {
            m.session().request_pairwise_fingerprint(version, &id)
        })?
        .map_err(to_py)?;
        wait_fingerprint(py, receiver)
    }

    /// Frees the native objects now instead of waiting for garbage collection.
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
