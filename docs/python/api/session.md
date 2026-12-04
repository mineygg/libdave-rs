# `Session`

Lower-level DAVE MLS session wrapper. Use this when the application needs to drive MLS processing directly rather than using [`SessionManager`](session-manager.md).

## Constructor

```python
Session(auth_session_id: str | None = None)
```

Creates a session. `auth_session_id` is optional.

## Initialization and protocol

### `init(version: int, group_id: int | str, self_user_id: int | str) -> None`

Initializes the session for a voice-channel/group ID and local user ID.

### `reset() -> None`

Resets the session state.

### `set_protocol_version(version: int) -> None`

Sets the protocol version.

### `protocol_version: int`

Read-only property with the current protocol version.

### `set_external_sender(external_sender: bytes) -> None`

Sets the MLS external-sender data.

## Recognized users

### `add_recognized_user(user_id: int | str) -> None`

Marks a user as connected/recognized. MLS messages naming users outside the recognized set are rejected.

### `remove_recognized_user(user_id: int | str) -> None`

Removes a user from the recognized set.

## MLS processing

### `process_proposals(proposals: bytes) -> bytes | None`

Processes proposals and returns commit/welcome response bytes when produced, or `None` when no response bytes are produced.

### `process_commit(commit: bytes) -> CommitOutcome`

Processes an MLS commit.

`CommitOutcome` attributes:

| Attribute           | Type              | Meaning                                                      |
| ------------------- | ----------------- | ------------------------------------------------------------ |
| `failed`            | `bool`            | The commit failed.                                           |
| `ignored`           | `bool`            | The commit was ignored.                                      |
| `roster`            | `list[str]`       | User IDs added, changed or removed by the commit.            |
| `roster_signatures` | `dict[str, bytes]` | Signature key per ID; empty if the user was removed.        |

### `process_welcome(welcome: bytes) -> WelcomeOutcome | None`

Processes a Welcome message. Returns `None` if it could not be processed.

`WelcomeOutcome` attributes:

| Attribute           | Type              | Meaning                              |
| ------------------- | ----------------- | ------------------------------------ |
| `roster`            | `list[str]`       | User IDs in the joined group.        |
| `roster_signatures` | `dict[str, bytes]` | Signature key per ID.               |

## Key material and identity

### `get_marshalled_key_package() -> bytes`

Returns the marshalled key package.

### `get_key_ratchet(user_id: int | str) -> KeyRatchet | None`

Returns the media key ratchet for a user when available. A libdave error is raised as `DaveError`.

### `get_last_epoch_authenticator() -> bytes`

Returns the last epoch authenticator.

### `await get_pairwise_fingerprint(version: int, user_id: int | str) -> bytes`

Derives the identity fingerprint shared with `user_id`. libdave computes it on a worker thread, so the call is awaitable and needs a running `asyncio` event loop. Raises `DaveError` if there is no MLS group or the user is unknown.

### `get_pairwise_fingerprint_sync(version: int, user_id: int | str) -> bytes`

Blocking form, with the GIL released while it waits. Use it where no event loop is running.

## MLS failures

### `take_failures() -> list[MlsFailure]`

Returns and clears queued MLS failures.

## Lifecycle

### `destroy() -> None`

Immediately releases the native session. Later calls raise `DestroyedError`. Using a `Session` in a `with` block calls this for you.

## Choosing this class

`Session` exposes MLS operations and key-derivation helpers. It does not itself provide the manager's voice-gateway transition/epoch bookkeeping or the convenience per-user media routing of `SessionManager`. Applications using it directly must coordinate those responsibilities.
