# `SessionManager`

Voice-gateway-level DAVE coordinator. It manages protocol transitions, epochs, MLS processing, and media encryptor/decryptor state. `DaveSessionManager` is an alias for this class.

## Constructor

```python
SessionManager(self_user_id: int | str, group_id: int | str)
```

- `self_user_id`: local Discord user ID.
- `group_id`: voice-channel/group snowflake.

## Properties

### `protocol_version: int`

Current protocol version.

## Membership

### `add_user(user_id: int | str) -> None`

Adds a user to the manager's known membership.

### `remove_user(user_id: int | str) -> None`

Removes a user from the manager's known membership.

## Voice-gateway transition callbacks

### `on_select_protocol_ack(protocol_version: int) -> None`

Handles `DAVE_SELECT_PROTOCOL_ACK`: the voice gateway acknowledged the selected DAVE protocol version.

### `on_prepare_transition(transition_id: int, protocol_version: int) -> int | None`

Handles `DAVE_PREPARE_TRANSITION`. Returns the transition ID to acknowledge with `DAVE_TRANSITION_READY`, or `None` for the implicit transition `0`.

### `on_execute_transition(transition_id: int) -> None`

Handles `DAVE_EXECUTE_TRANSITION`.

### `on_prepare_epoch(epoch: int, protocol_version: int) -> None`

Handles `DAVE_PREPARE_EPOCH`. Epoch `1` starts a brand new MLS group. `epoch` is an unsigned 64-bit integer.

### `on_external_sender_package(data: bytes) -> None`

Handles `DAVE_MLS_EXTERNAL_SENDER_PACKAGE`: provides the external-sender package bytes to the MLS session.

## MLS message processing

### `on_mls_proposals(proposals: bytes) -> bytes | None`

Handles `DAVE_MLS_PROPOSALS`. Returns the commit/welcome bytes to send back when produced, otherwise `None`.

### `on_mls_commit(transition_id: int, commit: bytes) -> MlsCommitResult`

Handles `DAVE_MLS_ANNOUNCE_COMMIT_TRANSITION`.

`MlsCommitResult` has two read-only attributes: `ready: bool` and `failed: bool`.

### `on_mls_welcome(transition_id: int, welcome: bytes) -> MlsWelcomeResult`

Handles `DAVE_MLS_WELCOME`.

`MlsWelcomeResult` has one read-only attribute: `ready: bool`.

## Key package

### `get_marshalled_key_package() -> bytes`

Returns the marshalled MLS key package to send in `DAVE_MLS_KEY_PACKAGE`. The application is responsible for transporting it through the voice-gateway flow.

## Media

### `encrypt(media_type: MediaType, ssrc: int, frame: bytes) -> bytes | None`

Encrypts an outgoing media frame for the given SSRC. Returns `None` while no key is available (for example before the group is ready); the caller decides whether to drop or send the frame. Lower-level encryption errors become `None` for this convenience method.

### `decrypt(media_type: MediaType, user_id: int | str, frame: bytes) -> bytes | None`

Decrypts a frame received from `user_id`. Returns `None` if it cannot be decrypted.

### `assign_ssrc_codec(ssrc: int, codec: Codec) -> None`

Associates an SSRC with its codec. This informs the media encryptor about the codec carried by that SSRC.

## Statistics

### `get_encrypt_stats(media_type: MediaType) -> EncryptStats`

Returns aggregate encryption counters for the selected media type.

### `get_decrypt_stats(user_id: int | str, media_type: MediaType) -> DecryptStats | None`

Returns counters for the specified remote user and media type, or `None` if no decryptor state has been set up for that user.

## Identity

### `get_last_epoch_authenticator() -> bytes`

Returns the last epoch authenticator.

### `await get_pairwise_fingerprint(version: int, user_id: int | str) -> bytes`

Derives the identity fingerprint shared with `user_id`. libdave computes it on a worker thread, and the return value is an awaitable, so a running `asyncio` event loop is required. Raises `DaveError` if there is no MLS group yet or the user is unknown.

### `get_pairwise_fingerprint_sync(version: int, user_id: int | str) -> bytes`

Blocking form of `get_pairwise_fingerprint`, with the GIL released while it waits. Use it where no event loop is running.

> These identity methods exist on the Python manager. The Node.js manager does not expose them; use `Session` there.

## MLS failures

### `take_failures() -> list[MlsFailure]`

Returns and clears failures queued since the previous call. The internal queue is bounded to the most recent 64 entries.

## Lifecycle

### `destroy() -> None`

Immediately releases the native objects instead of waiting for garbage collection. Later calls raise `DestroyedError`. Using the manager in a `with` block calls this for you.

## Typical flow (schematic)

```python
with dave.SessionManager(self_user_id, channel_id) as manager:
    manager.add_user(remote_user_id)
    manager.on_select_protocol_ack(dave.max_supported_protocol_version())

    key_package = manager.get_marshalled_key_package()
    # Exchange key_package and subsequent MLS/transition messages with the gateway
    # according to Discord's DAVE voice protocol.

    output = manager.encrypt(MediaType.AUDIO, ssrc, encoded_frame)
    plain = manager.decrypt(MediaType.AUDIO, remote_user_id, encrypted_frame)

    failures = manager.take_failures()
```

This is an API illustration, not a complete Discord voice-gateway implementation. The application must feed all gateway events and MLS messages in the order required by the protocol.
