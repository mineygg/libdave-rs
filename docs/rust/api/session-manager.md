# `SessionManager`

Voice-gateway-level DAVE coordinator. It owns one [`Session`](session.md), the local [`Encryptor`](crypto.md#encryptor) and one [`Decryptor`](crypto.md#decryptor) per remote user, and keeps them in sync with the opcodes the voice gateway sends (`SELECT_PROTOCOL_ACK`, `DAVE_PREPARE_TRANSITION`, `DAVE_EXECUTE_TRANSITION`, `DAVE_PREPARE_EPOCH`, and the MLS proposals, commits and welcomes).

## Constructor

```rust
pub fn new(
    self_user_id: impl Into<String>,
    group_id: u64,
    on_failure: Option<FailureHandler>,
) -> Result<Self>
```

- `self_user_id`: local Discord user ID as a decimal string.
- `group_id`: voice-channel/group ID.
- `on_failure`: optional callback for MLS failures. See [`FailureHandler`](session.md#failurehandler).

## Accessors

### `pub fn session(&self) -> &Session`

Borrows the underlying session, for example to read `last_epoch_authenticator()` or `pairwise_fingerprint()`.

### `pub fn encryptor_mut(&mut self) -> &mut Encryptor`

Borrows the local encryptor, for example to call `assign_ssrc_to_codec` or read `stats`.

### `pub fn protocol_version(&self) -> u16`

Current protocol version.

## Membership

### `pub fn add_user(&mut self, user_id: &str) -> Result<()>`

A user joined the call. Marks them as recognized and refreshes their ratchet at the current protocol version.

### `pub fn remove_user(&mut self, user_id: &str) -> Result<()>`

A user left the call. Removes them from the recognized set and drops their decryptor.

## Voice-gateway transition handlers

### `pub fn on_select_protocol_ack(&mut self, version: u16) -> Result<()>`

`SELECT_PROTOCOL_ACK` carried `dave_protocol_version`.

### `pub fn on_prepare_transition(&mut self, transition_id: u16, version: u16) -> Result<Option<u16>>`

`DAVE_PREPARE_TRANSITION`. Returns the transition ID to acknowledge with `DAVE_TRANSITION_READY`, or `None` for the implicit transition `0`.

### `pub fn on_execute_transition(&mut self, transition_id: u16) -> Result<()>`

`DAVE_EXECUTE_TRANSITION`.

### `pub fn on_prepare_epoch(&mut self, epoch: u64, version: u16) -> Result<()>`

`DAVE_PREPARE_EPOCH`. Epoch `1` starts a brand new MLS group.

### `pub fn on_external_sender_package(&mut self, data: &[u8])`

`DAVE_MLS_EXTERNAL_SENDER_PACKAGE`.

## MLS message handlers

### `pub fn on_mls_proposals(&mut self, proposals: &[u8]) -> Option<Vec<u8>>`

`DAVE_MLS_PROPOSALS`. Returns the commit/welcome bytes to send back, if any. Only users announced through `add_user` (and the local user) are accepted.

### `pub fn on_mls_commit(&mut self, transition_id: u16, commit: &[u8]) -> Result<CommitResult>`

`DAVE_MLS_ANNOUNCE_COMMIT_TRANSITION`.

```rust
pub struct CommitResult {
    /// The transition is prepared; send DAVE_TRANSITION_READY for the transition id.
    pub ready: bool,
    /// libdave rejected the commit; recover by re-sending DAVE_MLS_INVALID_COMMIT_WELCOME.
    pub failed: bool,
}
```

### `pub fn on_mls_welcome(&mut self, transition_id: u16, welcome: &[u8]) -> Result<WelcomeResult>`

`DAVE_MLS_WELCOME`.

```rust
pub struct WelcomeResult {
    /// The transition is prepared; send DAVE_TRANSITION_READY for the transition id.
    pub ready: bool,
}
```

Both result types derive `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`.

## Key package

### `pub fn marshalled_key_package(&self) -> Vec<u8>`

The key package to send in `DAVE_MLS_KEY_PACKAGE`.

## Media

### `pub fn encrypt(&mut self, media: MediaType, ssrc: u32, frame: &[u8]) -> Result<Vec<u8>>`

Encrypts an outgoing frame with the local encryptor. A failure is returned as `Err(Error::Encrypt(..))`. The Node.js and Python managers convert this to `null`/`None`; in Rust, match on the error (for example `EncryptError::MissingKeyRatchet` before the group is ready).

### `pub fn decrypt(&mut self, user_id: &str, media: MediaType, frame: &[u8]) -> Result<Vec<u8>>`

Decrypts a frame received from `user_id`. Creates a decryptor for the user on first use. A failure is returned as `Err(Error::Decrypt(..))`.

Note the argument order: `user_id` comes first, unlike `Decryptor::decrypt`, which takes the media type first.

## Statistics

### `pub fn decryptor_stats(&self, user_id: &str, media: MediaType) -> Option<DecryptorStats>`

Counters for the frames received from `user_id`, or `None` if no decryptor exists for that user.

For encryption counters, use `manager.encryptor_mut().stats(media)`.

## Typical flow (schematic)

```rust
let mut manager = SessionManager::new(self_user_id, channel_id, None)?;

manager.add_user(remote_user_id)?;
manager.on_select_protocol_ack(max_supported_protocol_version())?;

let key_package = manager.marshalled_key_package();
// Exchange key_package and subsequent MLS/transition messages with the gateway
// according to Discord's DAVE voice protocol.

manager.encryptor_mut().assign_ssrc_to_codec(ssrc, Codec::Opus);
let output = manager.encrypt(MediaType::Audio, ssrc, &encoded_frame);
let input = manager.decrypt(remote_user_id, MediaType::Audio, &encrypted_frame);
```

This is an API illustration, not a complete Discord voice-gateway implementation. The application must feed all gateway events and MLS messages in the order required by the protocol.
