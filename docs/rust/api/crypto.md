# Media cryptography

## `KeyRatchet`

A per-user media key ratchet obtained from `Session::key_ratchet(user_id)`.

The ratchet is an opaque handle. Pass it by reference to `Encryptor::set_key_ratchet` or `Decryptor::transition_to_key_ratchet`; it has no public methods of its own. libdave keeps its own reference when you install it, so you may drop the `KeyRatchet` afterwards.

## `Encryptor`

Encrypts outgoing media frames.

### `pub fn new() -> Result<Self>`

Creates an encryptor. Returns `Error::CreateFailed("encryptor")` if libdave cannot allocate one.

### `pub fn set_key_ratchet(&mut self, ratchet: &KeyRatchet)`

Installs the sender's key ratchet.

### `pub fn set_passthrough_mode(&mut self, enabled: bool)`

Enables or disables passthrough mode.

### `pub fn is_passthrough_mode(&self) -> bool`

Whether passthrough mode is enabled.

### `pub fn has_key_ratchet(&self) -> bool`

Whether a key ratchet has been installed.

### `pub fn protocol_version(&self) -> u16`

The encryptor's protocol version.

### `pub fn set_protocol_version_changed_callback(&mut self, handler: Option<ProtocolVersionHandler>)`

Installs (or removes, with `None`) a callback run whenever `protocol_version()` changes.

```rust
pub type ProtocolVersionHandler = Box<dyn FnMut() + Send>;
```

libdave calls it synchronously, from the method that caused the change, so the callback runs on the calling thread. Panics inside it are caught and discarded. Replacing or removing a handler releases the previous one immediately.

### `pub fn assign_ssrc_to_codec(&mut self, ssrc: u32, codec: Codec)`

Tells the encryptor which codec an SSRC carries (needed for codec-aware framing).

### `pub fn max_ciphertext_size(&self, media: MediaType, frame_len: usize) -> usize`

The largest output `encrypt` can produce for a frame of that length.

### `pub fn encrypt_into(&mut self, media: MediaType, ssrc: u32, frame: &[u8], out: &mut Vec<u8>) -> Result<usize>`

Encrypts one frame into `out`, returning the number of bytes written. `out` is cleared and resized first, so one `Vec` can be reused across frames to avoid allocating per packet. On failure `out` is left empty.

### `pub fn encrypt(&mut self, media: MediaType, ssrc: u32, frame: &[u8]) -> Result<Vec<u8>>`

Convenience wrapper around `encrypt_into` that allocates.

Failures are `Error::Encrypt(EncryptError)`; see [Errors](types-and-logging.md#errors).

### `pub fn stats(&self, media: MediaType) -> EncryptorStats`

Encryption counters for the media type. See [Statistics](types-and-logging.md#statistics).

## `Decryptor`

Decrypts media frames from one remote sender.

### `pub fn new() -> Result<Self>`

Creates a decryptor. Returns `Error::CreateFailed("decryptor")` if libdave cannot allocate one.

### `pub fn transition_to_key_ratchet(&mut self, ratchet: &KeyRatchet)`

Schedules a switch to `ratchet`. libdave keeps the old ratchet for a grace period.

### `pub fn transition_to_passthrough_mode(&mut self, enabled: bool)`

Transitions into or out of passthrough mode.

### `pub fn max_plaintext_size(&self, media: MediaType, frame_len: usize) -> usize`

The largest output `decrypt` can produce for a frame of that length.

### `pub fn decrypt_into(&mut self, media: MediaType, frame: &[u8], out: &mut Vec<u8>) -> Result<usize>`

Decrypts one frame into `out`, returning the number of bytes written. Like `encrypt_into`, it clears and resizes `out` first and leaves it empty on failure.

### `pub fn decrypt(&mut self, media: MediaType, frame: &[u8]) -> Result<Vec<u8>>`

Convenience wrapper around `decrypt_into` that allocates. Failures are `Error::Decrypt(DecryptError)`.

### `pub fn stats(&self, media: MediaType) -> DecryptorStats`

Decryption counters for the media type.

## Lifetime

None of these types has a `destroy()`. Dropping the value destroys the native object.

## Important distinction

`SessionManager::encrypt` and `decrypt` also return `Result`. The "`null`/`None` on failure" behavior belongs only to the Node.js and Python manager wrappers. In Rust, every failed encrypt or decrypt is an `Err`.
