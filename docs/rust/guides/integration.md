# Integration notes and lifecycle

## 1. IDs

The group (voice channel) ID is a `u64`. User IDs are decimal `&str` values; roster results return them as `u64`. Convert with `to_string()` and `parse()` where needed. A string containing a NUL byte fails with `Error::InvalidArgument`.

## 2. Treat gateway messages as protocol state

`SessionManager` is not a generic encrypt/decrypt wrapper. It expects the caller to deliver voice-gateway acknowledgements, transition events, epoch events, external-sender data, and MLS messages in the correct protocol order.

The documentation's snippets are intentionally schematic. Follow Discord's current DAVE voice protocol and gateway documentation for message transport and sequencing.

## 3. Errors

Every failed encrypt or decrypt is an `Err`, including the manager's. A missing key is normal before the group is ready, so match on it rather than treating it as fatal:

```rust
use libdave_rs::{EncryptError, Error};

match manager.encrypt(MediaType::Audio, ssrc, &frame) {
    Ok(wire) => send(wire),
    // No key yet: drop the frame, or send it as-is, as your application decides.
    Err(Error::Encrypt(EncryptError::MissingKeyRatchet)) => {}
    Err(other) => return Err(other),
}
```

The Node.js and Python managers collapse all of these into `null`/`None`; Rust keeps the reason.

## MLS failures

`Session::new` and `SessionManager::new` take an optional `FailureHandler`. The Rust crate does not queue failures; collect them yourself. The handler must be `Send`, so share state through a thread-safe type:

```rust
use std::sync::{Arc, Mutex};

let failures = Arc::new(Mutex::new(Vec::<(String, String)>::new()));
let sink = Arc::clone(&failures);

let manager = SessionManager::new(
    self_user_id,
    channel_id,
    Some(Box::new(move |source, reason| {
        sink.lock().unwrap().push((source.to_owned(), reason.to_owned()));
    })),
)?;

// Later, in your event loop:
let drained = std::mem::take(&mut *failures.lock().unwrap());
```

The Node.js and Python bindings do exactly this and cap the queue at 64 entries. Consider bounding yours too.

## 4. Lifetime and cleanup

There is no `destroy()`. Dropping a `Session`, `Encryptor`, `Decryptor`, `KeyRatchet` or `SessionManager` frees the native object and any callback you installed. Drop them when you are done with the call.

A `KeyRatchet` can be dropped right after you install it on an `Encryptor` or `Decryptor`; libdave keeps its own reference.

## Threads

All the wrappers are `Send` but not `Sync`, and most methods take `&mut self`. To use one from several threads, move it to one thread, or wrap it in a `Mutex`.

Callbacks run synchronously on the thread that made the triggering call: the `ProtocolVersionHandler` during the `Encryptor` method that changed the version, and the `FailureHandler` during the `Session` call that hit the failure. The log sink may run on any thread libdave logs from. Panics inside any callback are caught and discarded.

## Reusing buffers

In a per-packet audio loop, prefer `encrypt_into` and `decrypt_into` with a `Vec<u8>` you keep between calls, to avoid an allocation per frame:

```rust
let mut out = Vec::new();
loop {
    let written = encryptor.encrypt_into(MediaType::Audio, ssrc, &frame, &mut out)?;
    send(&out[..written]);
}
```

## Blocking calls and async code

`Session::pairwise_fingerprint` blocks until libdave's worker thread delivers the result. In async code, do not call it on an executor thread. Use `request_pairwise_fingerprint` to get the `Receiver` and wait on it from a blocking context (for example `spawn_blocking`), or poll it with `try_recv`. An empty `Vec` means the fingerprint could not be computed.

## 5. Observe logs and counters

Use `set_log_sink` to route native logs to your logger. Use `Encryptor::stats`, `Decryptor::stats` and `SessionManager::decryptor_stats` to observe media processing counters.

## 6. Building and platforms

The crates compile libdave, mlspp and (by default) OpenSSL from source, so building needs a C++17 compiler, plus Perl and `make` for the bundled OpenSSL. The 13 platforms in the repository [README](../../../README.md#platforms) are the ones CI builds for the Node.js and Python packages, which use these same crates.

The minimum supported Rust version is 1.88.
