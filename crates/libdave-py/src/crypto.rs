use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::PyBytes;

use crate::error::{destroy, parse_codec, parse_media_type, to_py, with};
use crate::types::{DecryptStats, EncryptStats};

/// Per-user media key ratchet, obtained from `Session.get_key_ratchet`.
#[pyclass(frozen, module = "libdave_rs")]
pub struct KeyRatchet {
    pub(crate) inner: Mutex<libdave_rs::KeyRatchet>,
}

/// Encrypts outgoing media frames.
#[pyclass(frozen, module = "libdave_rs")]
pub struct Encryptor {
    inner: Mutex<Option<libdave_rs::Encryptor>>,
    callback: Mutex<Option<Py<PyAny>>>,
    /// Protocol-version changes seen by libdave but not yet reported to `callback`.
    pending: Arc<AtomicUsize>,
}

impl Encryptor {
    /// Reports protocol-version changes to the Python callback.
    ///
    /// libdave raises the change while the encryptor is locked, so the callback runs here,
    /// after the triggering call has released the lock. It may therefore use the encryptor.
    fn flush(&self, py: Python<'_>) {
        if self.pending.swap(0, Ordering::AcqRel) == 0 {
            return;
        }
        let callback = self
            .callback
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|cb| cb.clone_ref(py));
        if let Some(callback) = callback {
            if let Err(error) = callback.call0(py) {
                error.write_unraisable(py, None);
            }
        }
    }
}

#[pymethods]
impl Encryptor {
    #[new]
    fn new() -> PyResult<Self> {
        Ok(Self {
            inner: Mutex::new(Some(libdave_rs::Encryptor::new().map_err(to_py)?)),
            callback: Mutex::new(None),
            pending: Arc::new(AtomicUsize::new(0)),
        })
    }

    fn set_key_ratchet(&self, py: Python<'_>, ratchet: &Bound<'_, KeyRatchet>) -> PyResult<()> {
        let ratchet = ratchet.get();
        with(py, &self.inner, "Encryptor", |e| {
            let guard = ratchet.inner.lock().unwrap_or_else(PoisonError::into_inner);
            e.set_key_ratchet(&guard);
        })?;
        self.flush(py);
        Ok(())
    }

    fn set_passthrough_mode(&self, py: Python<'_>, enabled: bool) -> PyResult<()> {
        with(py, &self.inner, "Encryptor", |e| {
            e.set_passthrough_mode(enabled)
        })?;
        self.flush(py);
        Ok(())
    }

    #[getter]
    fn passthrough_mode(&self, py: Python<'_>) -> PyResult<bool> {
        with(py, &self.inner, "Encryptor", |e| e.is_passthrough_mode())
    }

    #[getter]
    fn has_key_ratchet(&self, py: Python<'_>) -> PyResult<bool> {
        with(py, &self.inner, "Encryptor", |e| e.has_key_ratchet())
    }

    #[getter]
    fn protocol_version(&self, py: Python<'_>) -> PyResult<u16> {
        with(py, &self.inner, "Encryptor", |e| e.protocol_version())
    }

    /// Calls `callback()` after any call that changes `protocol_version`; pass `None` to remove it.
    #[pyo3(signature = (callback=None))]
    fn set_protocol_version_changed_callback(
        &self,
        py: Python<'_>,
        callback: Option<Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        if let Some(cb) = &callback {
            if !cb.is_callable() {
                return Err(pyo3::exceptions::PyTypeError::new_err(
                    "callback must be callable",
                ));
            }
        }
        let handler: Option<libdave_rs::ProtocolVersionHandler> = callback.as_ref().map(|_| {
            let pending = Arc::clone(&self.pending);
            Box::new(move || {
                pending.fetch_add(1, Ordering::AcqRel);
            }) as libdave_rs::ProtocolVersionHandler
        });
        *self.callback.lock().unwrap_or_else(PoisonError::into_inner) = callback.map(Bound::unbind);
        with(py, &self.inner, "Encryptor", |e| {
            e.set_protocol_version_changed_callback(handler)
        })
    }

    /// Largest output `encrypt` can produce for a frame of `frame_length` bytes.
    fn get_max_ciphertext_byte_size(
        &self,
        py: Python<'_>,
        media_type: i64,
        frame_length: usize,
    ) -> PyResult<usize> {
        let media = parse_media_type(media_type)?;
        with(py, &self.inner, "Encryptor", |e| {
            e.max_ciphertext_size(media, frame_length)
        })
    }

    fn assign_ssrc_to_codec(&self, py: Python<'_>, ssrc: u32, codec: i64) -> PyResult<()> {
        let codec = parse_codec(codec)?;
        with(py, &self.inner, "Encryptor", |e| {
            e.assign_ssrc_to_codec(ssrc, codec)
        })
    }

    /// Encrypts one frame. Raises `DaveError` if libdave rejects it.
    fn encrypt<'py>(
        &self,
        py: Python<'py>,
        media_type: i64,
        ssrc: u32,
        frame: PyBackedBytes,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let media = parse_media_type(media_type)?;
        let out = with(py, &self.inner, "Encryptor", |e| {
            e.encrypt(media, ssrc, &frame)
        })?;
        self.flush(py);
        Ok(PyBytes::new(py, &out.map_err(to_py)?))
    }

    fn get_stats(&self, py: Python<'_>, media_type: i64) -> PyResult<EncryptStats> {
        let media = parse_media_type(media_type)?;
        with(py, &self.inner, "Encryptor", |e| e.stats(media).into())
    }

    /// Frees the native encryptor now instead of waiting for garbage collection.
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

/// Decrypts media frames from one remote sender.
#[pyclass(frozen, module = "libdave_rs")]
pub struct Decryptor {
    inner: Mutex<Option<libdave_rs::Decryptor>>,
}

#[pymethods]
impl Decryptor {
    #[new]
    fn new() -> PyResult<Self> {
        Ok(Self {
            inner: Mutex::new(Some(libdave_rs::Decryptor::new().map_err(to_py)?)),
        })
    }

    fn transition_to_key_ratchet(
        &self,
        py: Python<'_>,
        ratchet: &Bound<'_, KeyRatchet>,
    ) -> PyResult<()> {
        let ratchet = ratchet.get();
        with(py, &self.inner, "Decryptor", |d| {
            let guard = ratchet.inner.lock().unwrap_or_else(PoisonError::into_inner);
            d.transition_to_key_ratchet(&guard);
        })
    }

    fn transition_to_passthrough_mode(&self, py: Python<'_>, enabled: bool) -> PyResult<()> {
        with(py, &self.inner, "Decryptor", |d| {
            d.transition_to_passthrough_mode(enabled)
        })
    }

    /// Decrypts one frame. Raises `DaveError` if libdave rejects it.
    fn decrypt<'py>(
        &self,
        py: Python<'py>,
        media_type: i64,
        frame: PyBackedBytes,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let media = parse_media_type(media_type)?;
        let out = with(py, &self.inner, "Decryptor", |d| d.decrypt(media, &frame))?;
        Ok(PyBytes::new(py, &out.map_err(to_py)?))
    }

    /// Largest output `decrypt` can produce for a frame of `frame_length` bytes.
    fn get_max_plaintext_byte_size(
        &self,
        py: Python<'_>,
        media_type: i64,
        frame_length: usize,
    ) -> PyResult<usize> {
        let media = parse_media_type(media_type)?;
        with(py, &self.inner, "Decryptor", |d| {
            d.max_plaintext_size(media, frame_length)
        })
    }

    fn get_stats(&self, py: Python<'_>, media_type: i64) -> PyResult<DecryptStats> {
        let media = parse_media_type(media_type)?;
        with(py, &self.inner, "Decryptor", |d| d.stats(media).into())
    }

    /// Frees the native decryptor now instead of waiting for garbage collection.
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
