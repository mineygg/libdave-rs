use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::Receiver;

use napi::bindgen_prelude::*;
use napi_derive::napi;

use crate::crypto::KeyRatchet;
use crate::types::{Failures, MlsFailure};
use crate::{destroyed, parse_user_id, snowflake, to_napi};

#[napi(object)]
pub struct CommitOutcome {
    pub failed: bool,
    pub ignored: bool,
    /// User ids of the roster entries the commit added, changed or removed.
    pub roster: Vec<String>,
    /// Signature public key per user id in `roster`. Empty means the member was removed.
    pub roster_signatures: HashMap<String, Buffer>,
}

#[napi(object)]
pub struct WelcomeOutcome {
    /// User ids in the roster of the group that was joined.
    pub roster: Vec<String>,
    /// Signature public key per user id in `roster`.
    pub roster_signatures: HashMap<String, Buffer>,
}

fn ids(roster: Vec<u64>) -> Vec<String> {
    roster.into_iter().map(|id| id.to_string()).collect()
}

fn signatures(keys: BTreeMap<u64, Vec<u8>>) -> HashMap<String, Buffer> {
    keys.into_iter()
        .map(|(id, key)| (id.to_string(), key.into()))
        .collect()
}

/// Blocks until libdave delivers the fingerprint; an empty one means it could not be computed.
pub(crate) fn wait_fingerprint(receiver: &Receiver<Vec<u8>>) -> Result<Vec<u8>> {
    match receiver.recv() {
        Ok(bytes) if !bytes.is_empty() => Ok(bytes),
        _ => Err(Error::from_reason(
            "could not compute the pairwise fingerprint (no MLS group or unknown user)",
        )),
    }
}

pub struct FingerprintTask(pub(crate) Receiver<Vec<u8>>);

impl Task for FingerprintTask {
    type Output = Vec<u8>;
    type JsValue = Buffer;

    fn compute(&mut self) -> Result<Self::Output> {
        wait_fingerprint(&self.0)
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output.into())
    }
}

/// A DAVE MLS session.
#[napi]
pub struct Session {
    inner: Option<libdave_rs::Session>,
    failures: Failures,
}

impl Session {
    fn get(&self) -> Result<&libdave_rs::Session> {
        self.inner.as_ref().ok_or_else(|| destroyed("Session"))
    }

    fn get_mut(&mut self) -> Result<&mut libdave_rs::Session> {
        self.inner.as_mut().ok_or_else(|| destroyed("Session"))
    }
}

#[napi]
impl Session {
    #[napi(constructor)]
    pub fn new(auth_session_id: Option<String>) -> Result<Self> {
        let failures = Failures::default();
        let inner = libdave_rs::Session::new(auth_session_id.as_deref(), Some(failures.handler()))
            .map_err(to_napi)?;
        Ok(Self {
            inner: Some(inner),
            failures,
        })
    }

    /// Initializes the session for `groupId` (the voice channel id) as `selfUserId`.
    #[napi]
    pub fn init(
        &mut self,
        version: u16,
        group_id: Either<String, BigInt>,
        self_user_id: Either<String, BigInt>,
    ) -> Result<()> {
        let group_id = snowflake(group_id, "groupId")?;
        let self_user_id = parse_user_id(self_user_id)?;
        self.get_mut()?
            .init(version, group_id, &self_user_id)
            .map_err(to_napi)
    }

    #[napi]
    pub fn reset(&mut self) -> Result<()> {
        self.get_mut()?.reset();
        Ok(())
    }

    #[napi]
    pub fn set_protocol_version(&mut self, version: u16) -> Result<()> {
        self.get_mut()?.set_protocol_version(version);
        Ok(())
    }

    #[napi(getter)]
    pub fn protocol_version(&self) -> Result<u16> {
        Ok(self.get()?.protocol_version())
    }

    #[napi]
    pub fn set_external_sender(&mut self, external_sender: &[u8]) -> Result<()> {
        self.get_mut()?.set_external_sender(external_sender);
        Ok(())
    }

    /// Marks a user as connected to the call. MLS messages naming other users are rejected.
    #[napi]
    pub fn add_recognized_user(&mut self, user_id: Either<String, BigInt>) -> Result<()> {
        let user_id = parse_user_id(user_id)?;
        self.get_mut()?
            .add_recognized_user(&user_id)
            .map_err(to_napi)
    }

    #[napi]
    pub fn remove_recognized_user(&mut self, user_id: Either<String, BigInt>) -> Result<()> {
        let user_id = parse_user_id(user_id)?;
        self.get_mut()?
            .remove_recognized_user(&user_id)
            .map_err(to_napi)
    }

    /// Returns the commit/welcome bytes to send back, or `null` if none were produced.
    #[napi]
    pub fn process_proposals(&mut self, proposals: &[u8]) -> Result<Option<Buffer>> {
        Ok(self
            .get_mut()?
            .process_proposals(proposals)
            .map(Buffer::from))
    }

    #[napi]
    pub fn process_commit(&mut self, commit: &[u8]) -> Result<CommitOutcome> {
        let outcome = self.get_mut()?.process_commit(commit);
        Ok(CommitOutcome {
            failed: outcome.failed,
            ignored: outcome.ignored,
            roster: ids(outcome.roster),
            roster_signatures: signatures(outcome.roster_signatures),
        })
    }

    /// Returns `null` if the welcome could not be processed.
    #[napi]
    pub fn process_welcome(&mut self, welcome: &[u8]) -> Result<Option<WelcomeOutcome>> {
        Ok(self
            .get_mut()?
            .process_welcome(welcome)
            .map(|outcome| WelcomeOutcome {
                roster: ids(outcome.roster),
                roster_signatures: signatures(outcome.roster_signatures),
            }))
    }

    #[napi]
    pub fn get_marshalled_key_package(&self) -> Result<Buffer> {
        Ok(self.get()?.marshalled_key_package().into())
    }

    #[napi]
    pub fn get_key_ratchet(
        &self,
        user_id: Either<String, BigInt>,
    ) -> Result<Option<KeyRatchet>> {
        let user_id = parse_user_id(user_id)?;
        Ok(self
            .get()?
            .key_ratchet(&user_id)
            .map_err(to_napi)?
            .map(|inner| KeyRatchet { inner }))
    }

    #[napi]
    pub fn get_last_epoch_authenticator(&self) -> Result<Buffer> {
        Ok(self.get()?.last_epoch_authenticator().into())
    }

    /// Derives the identity fingerprint shared with `userId` off the main thread.
    #[napi(ts_return_type = "Promise<Buffer>")]
    pub fn get_pairwise_fingerprint(
        &self,
        version: u16,
        user_id: Either<String, BigInt>,
    ) -> Result<AsyncTask<FingerprintTask>> {
        let user_id = parse_user_id(user_id)?;
        let receiver = self
            .get()?
            .request_pairwise_fingerprint(version, &user_id)
            .map_err(to_napi)?;
        Ok(AsyncTask::new(FingerprintTask(receiver)))
    }

    /// Blocking form of `getPairwiseFingerprint`. It blocks the event loop while libdave
    /// derives the fingerprint, so prefer the promise-returning method where you can.
    #[napi]
    pub fn get_pairwise_fingerprint_sync(
        &self,
        version: u16,
        user_id: Either<String, BigInt>,
    ) -> Result<Buffer> {
        let user_id = parse_user_id(user_id)?;
        let receiver = self
            .get()?
            .request_pairwise_fingerprint(version, &user_id)
            .map_err(to_napi)?;
        Ok(wait_fingerprint(&receiver)?.into())
    }

    /// Returns and clears the MLS failures reported since the last call.
    #[napi]
    pub fn take_failures(&mut self) -> Vec<MlsFailure> {
        self.failures.take()
    }

    #[napi]
    pub fn destroy(&mut self) {
        self.inner = None;
    }
}
