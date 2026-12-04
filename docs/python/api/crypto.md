# Media cryptography

## `KeyRatchet`

A per-user media key ratchet obtained from `Session.get_key_ratchet(user_id)`.

The ratchet is an opaque object. Pass it to an `Encryptor` or `Decryptor`; it has no public methods of its own.

## `Encryptor`

Encrypts outgoing media frames.

### Constructor

```python
Encryptor()
```

### `set_key_ratchet(ratchet: KeyRatchet) -> None`

Sets the media key ratchet used for encryption.

### `set_passthrough_mode(enabled: bool) -> None`

Enables or disables passthrough mode.

### `passthrough_mode: bool`

Read-only property: whether passthrough mode is enabled.

### `has_key_ratchet: bool`

Read-only property: whether a key ratchet has been installed.

### `protocol_version: int`

Read-only property with the encryptor's protocol version.

### `set_protocol_version_changed_callback(callback: Callable[[], None] | None = None) -> None`

Calls `callback` whenever `protocol_version` changes; pass `None` to remove it. The callback takes no arguments and runs on the calling thread right after the call that triggered the change, so it may safely use the encryptor.

### `get_max_ciphertext_byte_size(media_type: MediaType, frame_length: int) -> int`

Returns the largest output `encrypt` can produce for a frame of that length.

### `assign_ssrc_to_codec(ssrc: int, codec: Codec) -> None`

Associates an SSRC with its codec.

### `encrypt(media_type: MediaType, ssrc: int, frame: bytes) -> bytes`

Encrypts one frame. Unlike `SessionManager.encrypt`, this lower-level method raises an exception on a native encryption failure instead of returning `None`.

### `get_stats(media_type: MediaType) -> EncryptStats`

Returns encryption counters for the media type.

### `destroy() -> None`

Immediately releases the native encryptor. Using an `Encryptor` in a `with` block calls this for you.

## `Decryptor`

Decrypts media frames from one remote sender.

### Constructor

```python
Decryptor()
```

### `transition_to_key_ratchet(ratchet: KeyRatchet) -> None`

Transitions the decryptor to the supplied key ratchet.

### `transition_to_passthrough_mode(enabled: bool) -> None`

Transitions into or out of passthrough mode.

### `decrypt(media_type: MediaType, frame: bytes) -> bytes`

Decrypts one frame. Native decryption failures are raised as exceptions.

### `get_max_plaintext_byte_size(media_type: MediaType, frame_length: int) -> int`

Returns the largest output `decrypt` can produce for a frame of that length.

### `get_stats(media_type: MediaType) -> DecryptStats`

Returns decryption counters for the media type.

### `destroy() -> None`

Immediately releases the native decryptor. Using a `Decryptor` in a `with` block calls this for you.

## Important distinction

The manager's `encrypt` and `decrypt` convenience methods return `bytes | None` for an unprocessable frame. The standalone `Encryptor.encrypt` and `Decryptor.decrypt` methods return `bytes` on success and raise on native errors.
