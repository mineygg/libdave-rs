# `Session`

Lower-level DAVE MLS session (a wrapper over `DAVESessionHandle`). Use this when the application needs to drive MLS processing directly rather than using [`SessionManager`](session-manager.md).

## Constructor

```rust
pub fn new(auth_session_id: Option<&str>, on_failure: Option<FailureHandler>) -> Result<Self>
```

- `auth_session_id`: scopes persistent key lifetimes. Only relevant with the `persistent-keys` feature.
- `on_failure`: invoked as `(source, reason)` whenever libdave reports an MLS failure.

Returns `Error::CreateFailed("session")` if libdave cannot create the session, or `Error::InvalidArgument` if `auth_session_id` contains a NUL byte.

## `FailureHandler`

```rust
pub type FailureHandler = Box<dyn FnMut(&str, &str) + Send>;
```

Called as `(source, reason)`. Panics inside the handler are caught and discarded, so they never unwind into libdave. Unlike the Node.js and Python bindings, the Rust crate does not queue failures for you; collect them in the handler (see [Integration notes](../guides/integration.md#mls-failures)).

## Initialization and protocol

### `pub fn init(&mut self, version: u16, group_id: u64, self_user_id: &str) -> Result<()>`

Initializes the session for `group_id` (the voice channel ID) as `self_user_id`.

### `pub fn reset(&mut self)`

Resets all MLS state.

### `pub fn set_protocol_version(&mut self, version: u16)`

Sets the protocol version.

### `pub fn protocol_version(&self) -> u16`

Returns the current protocol version.

### `pub fn set_external_sender(&mut self, external_sender: &[u8])`

Feeds the voice gateway's `DAVE_MLS_EXTERNAL_SENDER_PACKAGE` payload.

## Recognized users

### `pub fn add_recognized_user(&mut self, user_id: &str) -> Result<()>`

Marks `user_id` as connected to the call, allowing it in the MLS group. libdave rejects proposals, commits and welcomes that name unrecognized users. The local user is always recognized, and the set survives `init` and `reset`.

### `pub fn remove_recognized_user(&mut self, user_id: &str) -> Result<()>`

Marks `user_id` as no longer connected to the call.

## MLS processing

### `pub fn process_proposals(&mut self, proposals: &[u8]) -> Option<Vec<u8>>`

Processes `DAVE_MLS_PROPOSALS`. Returns the serialized commit (and welcome) to send back, if one was produced. An empty result is reported as `None`.

### `pub fn process_commit(&mut self, commit: &[u8]) -> CommitOutcome`

Processes `DAVE_MLS_ANNOUNCE_COMMIT_TRANSITION`.

```rust
pub struct CommitOutcome {
    pub failed: bool,
    pub ignored: bool,
    /// User ids of the roster entries the commit added, changed or removed.
    pub roster: Vec<u64>,
    /// Signature public key of each id in `roster`. An empty key means the member was removed.
    pub roster_signatures: BTreeMap<u64, Vec<u8>>,
}
```

If libdave cannot produce a result at all, the outcome has `failed: true` and an empty roster. The roster is only read when the commit neither failed nor was ignored.

### `pub fn process_welcome(&mut self, welcome: &[u8]) -> Option<WelcomeOutcome>`

Processes `DAVE_MLS_WELCOME`. Returns `None` if the welcome could not be processed.

```rust
pub struct WelcomeOutcome {
    /// User ids in the roster of the group that was joined.
    pub roster: Vec<u64>,
    /// Signature public key of each id in `roster`.
    pub roster_signatures: BTreeMap<u64, Vec<u8>>,
}
```

Both outcome types derive `Debug`, `Clone`, `PartialEq` and `Eq`.

## Key material and identity

### `pub fn marshalled_key_package(&self) -> Vec<u8>`

The marshalled MLS key package to send in `DAVE_MLS_KEY_PACKAGE`.

### `pub fn key_ratchet(&self, user_id: &str) -> Result<Option<KeyRatchet>>`

Returns the media key ratchet for `user_id`, if the session has one. `Err` means the ID was invalid (a NUL byte); `Ok(None)` means no ratchet is available.

### `pub fn last_epoch_authenticator(&self) -> Vec<u8>`

Authenticator of the last MLS epoch, for out-of-band verification.

### `pub fn request_pairwise_fingerprint(&self, version: u16, user_id: &str) -> Result<Receiver<Vec<u8>>>`

Starts computing the pairwise identity fingerprint with `user_id`. libdave derives it on a background thread; the returned `std::sync::mpsc::Receiver` yields it exactly once. An empty vector means it could not be computed (no group yet, or unknown user).

### `pub fn pairwise_fingerprint(&self, version: u16, user_id: &str) -> Result<Vec<u8>>`

Blocking convenience wrapper around `request_pairwise_fingerprint`. Returns an empty vector on failure. Do not call it directly on an async executor thread; see [Integration notes](../guides/integration.md#blocking-calls-and-async-code).

## Lifetime

`Session` has no `destroy()`. Dropping it destroys the native session and frees the failure handler.
