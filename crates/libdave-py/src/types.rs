//! Plain result objects returned to Python.

use std::sync::{Arc, Mutex, PoisonError};

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict};

/// An MLS failure reported by libdave.
#[pyclass(frozen, get_all, module = "libdave_rs")]
pub struct MlsFailure {
    pub source: String,
    pub reason: String,
}

#[pymethods]
impl MlsFailure {
    fn __repr__(&self) -> String {
        format!(
            "MlsFailure(source={:?}, reason={:?})",
            self.source, self.reason
        )
    }
}

/// Failures are queued here and drained from Python with `take_failures()`.
#[derive(Clone, Default)]
pub(crate) struct Failures(Arc<Mutex<Vec<(String, String)>>>);

impl Failures {
    const LIMIT: usize = 64;

    pub(crate) fn handler(&self) -> libdave_rs::FailureHandler {
        let queue = self.clone();
        Box::new(move |source, reason| {
            let mut items = queue.0.lock().unwrap_or_else(PoisonError::into_inner);
            if items.len() == Self::LIMIT {
                items.remove(0);
            }
            items.push((source.to_owned(), reason.to_owned()));
        })
    }

    pub(crate) fn take(&self) -> Vec<MlsFailure> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
            .into_iter()
            .map(|(source, reason)| MlsFailure { source, reason })
            .collect()
    }
}

/// Counters reported by an encryptor.
#[pyclass(frozen, get_all, module = "libdave_rs")]
pub struct EncryptStats {
    pub success: u64,
    pub failure: u64,
    pub passthrough: u64,
    pub missing_key: u64,
    pub attempts: u64,
    pub max_attempts: u64,
    pub duration: u64,
}

impl From<libdave_rs::EncryptorStats> for EncryptStats {
    fn from(s: libdave_rs::EncryptorStats) -> Self {
        Self {
            success: s.encryptSuccessCount as u64,
            failure: s.encryptFailureCount as u64,
            passthrough: s.passthroughCount as u64,
            missing_key: s.encryptMissingKeyCount as u64,
            attempts: s.encryptAttempts as u64,
            max_attempts: s.encryptMaxAttempts as u64,
            duration: s.encryptDuration as u64,
        }
    }
}

#[pymethods]
impl EncryptStats {
    fn __repr__(&self) -> String {
        format!(
            "EncryptStats(success={}, failure={}, passthrough={}, missing_key={}, attempts={}, max_attempts={}, duration={})",
            self.success, self.failure, self.passthrough, self.missing_key,
            self.attempts, self.max_attempts, self.duration
        )
    }
}

/// Counters reported by a decryptor.
#[pyclass(frozen, get_all, module = "libdave_rs")]
pub struct DecryptStats {
    pub success: u64,
    pub failure: u64,
    pub passthrough: u64,
    pub missing_key: u64,
    pub invalid_nonce: u64,
    pub attempts: u64,
    pub duration: u64,
}

impl From<libdave_rs::DecryptorStats> for DecryptStats {
    fn from(s: libdave_rs::DecryptorStats) -> Self {
        Self {
            success: s.decryptSuccessCount as u64,
            failure: s.decryptFailureCount as u64,
            passthrough: s.passthroughCount as u64,
            missing_key: s.decryptMissingKeyCount as u64,
            invalid_nonce: s.decryptInvalidNonceCount as u64,
            attempts: s.decryptAttempts as u64,
            duration: s.decryptDuration as u64,
        }
    }
}

#[pymethods]
impl DecryptStats {
    fn __repr__(&self) -> String {
        format!(
            "DecryptStats(success={}, failure={}, passthrough={}, missing_key={}, invalid_nonce={}, attempts={}, duration={})",
            self.success, self.failure, self.passthrough, self.missing_key,
            self.invalid_nonce, self.attempts, self.duration
        )
    }
}

/// Result of `SessionManager.on_mls_commit`.
#[pyclass(frozen, get_all, module = "libdave_rs")]
pub struct MlsCommitResult {
    pub ready: bool,
    pub failed: bool,
}

#[pymethods]
impl MlsCommitResult {
    fn __repr__(&self) -> String {
        format!(
            "MlsCommitResult(ready={}, failed={})",
            self.ready, self.failed
        )
    }
}

/// Result of `SessionManager.on_mls_welcome`.
#[pyclass(frozen, get_all, module = "libdave_rs")]
pub struct MlsWelcomeResult {
    pub ready: bool,
}

#[pymethods]
impl MlsWelcomeResult {
    fn __repr__(&self) -> String {
        format!("MlsWelcomeResult(ready={})", self.ready)
    }
}

/// Result of `Session.process_commit`.
#[pyclass(frozen, get_all, module = "libdave_rs")]
pub struct CommitOutcome {
    pub failed: bool,
    pub ignored: bool,
    /// User ids of the roster entries the commit added, changed or removed.
    pub roster: Vec<String>,
    /// Signature public key per user id in `roster`. Empty means the member was removed.
    pub roster_signatures: Py<PyDict>,
}

#[pymethods]
impl CommitOutcome {
    fn __repr__(&self) -> String {
        format!(
            "CommitOutcome(failed={}, ignored={}, roster={:?})",
            self.failed, self.ignored, self.roster
        )
    }
}

/// Result of `Session.process_welcome`.
#[pyclass(frozen, get_all, module = "libdave_rs")]
pub struct WelcomeOutcome {
    /// User ids in the roster of the group that was joined.
    pub roster: Vec<String>,
    /// Signature public key per user id in `roster`.
    pub roster_signatures: Py<PyDict>,
}

#[pymethods]
impl WelcomeOutcome {
    fn __repr__(&self) -> String {
        format!("WelcomeOutcome(roster={:?})", self.roster)
    }
}

pub(crate) fn ids(roster: Vec<u64>) -> Vec<String> {
    roster.into_iter().map(|id| id.to_string()).collect()
}

pub(crate) fn signatures<'py>(
    py: Python<'py>,
    keys: std::collections::BTreeMap<u64, Vec<u8>>,
) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new(py);
    for (id, key) in keys {
        dict.set_item(id.to_string(), PyBytes::new(py, &key))?;
    }
    Ok(dict)
}
