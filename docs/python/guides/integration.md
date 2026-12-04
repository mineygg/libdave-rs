# Integration notes and lifecycle

## 1. Treat gateway messages as protocol state

`SessionManager` is not a generic encrypt/decrypt wrapper. It expects the caller to deliver voice-gateway protocol acknowledgements, transition events, epoch events, external-sender data, and MLS messages in the correct protocol order.

The documentation's snippets are intentionally schematic. Follow Discord's current DAVE voice protocol and gateway documentation for message transport and sequencing.

## 2. Distinguish no-frame from raised errors

- Manager `encrypt`/`decrypt`: return `bytes | None` when the operation cannot produce a frame, so a lost key never kills a voice loop.
- Standalone `Encryptor.encrypt`/`Decryptor.decrypt`: return `bytes` on success and raise when libdave rejects the operation.
- Methods on destroyed objects raise `DestroyedError`.

Handle both `None` and exceptions where applicable.

## 3. Drain MLS failures

Call `take_failures()` at suitable points in your event-processing loop or diagnostics path. Each call returns the current queued failures and empties the queue. The queue is capped at 64 entries.

## 4. Release native objects

Prefer a `with` block, or call `destroy()` explicitly, on `SessionManager`, `Session`, `Encryptor` and `Decryptor` when they are no longer needed. This frees the native object immediately instead of waiting for garbage collection. Do not call methods after destruction.

`KeyRatchet` is an opaque handle and does not expose `destroy()`.

## 5. Threads and the GIL

Every native call releases the GIL, so encrypting audio on one thread never stalls the rest of your program. Objects are thread-safe: calls on the same object are serialized, and calls on different objects run in parallel.

Callbacks (`Encryptor.set_protocol_version_changed_callback`) run on the calling thread right after the call that triggered them. The log sink may run on any thread.

## 6. asyncio

Every call is fast and non-blocking except the pairwise fingerprint, which libdave derives on a worker thread. `await session.get_pairwise_fingerprint(version, user_id)` needs a running event loop. Use `get_pairwise_fingerprint_sync` elsewhere; it blocks with the GIL released.

## 7. Observe logs and counters

Call `enable_logging()` to route libdave's output to the standard `logging` module, or `set_log_sink(callback)` for full control. Use `get_encrypt_stats`, `get_decrypt_stats`, or the standalone wrappers' `get_stats` methods to observe media processing counters.

## 8. Platform support

One `abi3` wheel per platform covers CPython 3.9 and newer:

| Platform       | Architectures                              |
| -------------- | ------------------------------------------ |
| Linux glibc    | x64, arm64, armv7, ppc64le, s390x, riscv64 |
| Linux musl     | x64, arm64, armv7                          |
| macOS          | x64, arm64                                 |
| Windows (MSVC) | x64, arm64                                 |

The package requires Python `>=3.9`. On a platform without a wheel, `pip install` builds from the source distribution, which needs Rust and a C++ compiler.
