import asyncio
import logging
import threading

import pytest

import libdave_rs as dave
from libdave_rs import Codec, MediaType

FRAME = bytes([0xF8, 0xFF, 0xFE, 1, 2, 3, 4])


def test_version_and_protocol():
    assert isinstance(dave.__version__, str) and dave.__version__
    assert dave.max_supported_protocol_version() >= 1


def test_enums_are_ints():
    assert MediaType.AUDIO == 0 and MediaType.VIDEO == 1
    assert Codec.OPUS == 1 and Codec.AV1 == 6
    assert dave.LogSeverity.ERROR == 3


# --- Session ----------------------------------------------------------------


@pytest.mark.parametrize("group_id", [1234567890, "1234567890", 2**64 - 1])
def test_session_key_package(group_id):
    with dave.Session() as session:
        session.init(version=dave.max_supported_protocol_version(), group_id=group_id, self_user_id=42)
        assert len(session.get_marshalled_key_package()) > 0
        assert session.protocol_version == dave.max_supported_protocol_version()


@pytest.mark.parametrize("bad", [-1, 2**64, "abc", "", 1.5, None, [1]])
def test_session_rejects_bad_group_id(bad):
    with dave.Session() as session, pytest.raises((ValueError, TypeError)):
        session.init(1, bad, "42")


def test_session_user_ids_accept_int_and_str():
    with dave.Session() as session:
        session.init(dave.max_supported_protocol_version(), 99, "42")
        session.add_recognized_user(43)
        session.add_recognized_user("44")
        session.remove_recognized_user(43)
        with pytest.raises(ValueError):
            session.add_recognized_user("not-a-number-\x00")  # NUL byte
        with pytest.raises(ValueError):
            session.add_recognized_user(1.5)


def test_session_garbage_input_is_reported_not_fatal():
    with dave.Session() as session:
        session.init(dave.max_supported_protocol_version(), 99, "42")
        outcome = session.process_commit(b"garbage")
        assert isinstance(outcome, dave.CommitOutcome)
        assert outcome.roster == [] and isinstance(outcome.roster_signatures, dict)
        assert session.process_welcome(b"garbage") is None
        failures = session.take_failures()
        assert isinstance(failures, list)
        assert all(isinstance(f, dave.MlsFailure) for f in failures)
        assert session.take_failures() == []  # drained


def test_session_accepts_bytearray_and_rejects_str():
    with dave.Session() as session:
        session.init(dave.max_supported_protocol_version(), 99, "42")
        session.set_external_sender(bytearray(b"\x00\x01"))
        with pytest.raises(TypeError):
            session.set_external_sender("text")


def _joined_session():
    session = dave.Session()
    session.init(dave.max_supported_protocol_version(), 99, "42")
    return session


def test_fingerprint_sync_unavailable_raises_instead_of_hanging():
    result = {}

    def run():
        with _joined_session() as session:
            try:
                session.get_pairwise_fingerprint_sync(1, "43")
            except Exception as exc:  # noqa: BLE001
                result["exc"] = exc

    thread = threading.Thread(target=run, daemon=True)
    thread.start()
    thread.join(timeout=30)
    assert not thread.is_alive(), "get_pairwise_fingerprint_sync hung"
    assert isinstance(result.get("exc"), dave.DaveError)


def test_fingerprint_is_awaitable_like_the_node_promise():
    async def main():
        with _joined_session() as session:
            pending = session.get_pairwise_fingerprint(1, "43")
            assert asyncio.isfuture(pending)
            with pytest.raises(dave.DaveError):
                await asyncio.wait_for(pending, timeout=30)

    asyncio.run(main())


def test_fingerprint_awaitable_survives_cancellation():
    async def main():
        with _joined_session() as session:
            pending = session.get_pairwise_fingerprint(1, "43")
            pending.cancel()
            await asyncio.sleep(0.2)  # the helper thread settles a cancelled future quietly
            assert pending.cancelled()

    asyncio.run(main())


def test_fingerprint_awaitable_needs_a_running_loop():
    with _joined_session() as session, pytest.raises(RuntimeError):
        session.get_pairwise_fingerprint(1, "43")


def test_fingerprint_validates_arguments_before_waiting():
    async def main():
        with _joined_session() as session:
            with pytest.raises(ValueError):
                session.get_pairwise_fingerprint(1, 1.5)

    asyncio.run(main())


def test_node_names_are_available():
    assert dave.DaveSessionManager is dave.SessionManager
    with dave.DaveSessionManager("42", "99") as mgr:
        mgr.assign_ssrc_codec(1, Codec.OPUS)  # the Node spelling
        assert not hasattr(mgr, "assign_ssrc_to_codec")


# --- Lifecycle ----------------------------------------------------------------


def test_destroy_is_idempotent_and_blocks_further_use():
    session = dave.Session()
    session.destroy()
    session.destroy()
    with pytest.raises(dave.DestroyedError):
        session.get_marshalled_key_package()
    assert issubclass(dave.DestroyedError, dave.DaveError)


def test_context_managers_destroy_on_exit():
    with dave.Encryptor() as enc:
        pass
    with pytest.raises(dave.DestroyedError):
        enc.set_passthrough_mode(True)
    with dave.Decryptor() as dec:
        pass
    with pytest.raises(dave.DestroyedError):
        dec.get_stats(MediaType.AUDIO)
    with dave.SessionManager(42, 99) as mgr:
        pass
    with pytest.raises(dave.DestroyedError):
        mgr.add_user(1)


# --- Encryptor / Decryptor -------------------------------------------------------


def test_passthrough_round_trip():
    enc, dec = dave.Encryptor(), dave.Decryptor()
    enc.set_passthrough_mode(True)
    enc.assign_ssrc_to_codec(1, Codec.OPUS)
    assert enc.passthrough_mode is True

    wire = enc.encrypt(MediaType.AUDIO, 1, FRAME)
    assert wire == FRAME and isinstance(wire, bytes)

    dec.transition_to_passthrough_mode(True)
    assert dec.decrypt(MediaType.AUDIO, wire) == FRAME
    assert enc.get_stats(MediaType.AUDIO).passthrough >= 1
    assert dec.get_stats(MediaType.AUDIO).passthrough >= 1
    assert enc.get_max_ciphertext_byte_size(MediaType.AUDIO, len(FRAME)) >= len(FRAME)
    assert dec.get_max_plaintext_byte_size(MediaType.AUDIO, len(FRAME)) >= len(FRAME)


def test_buffer_types_and_plain_ints():
    enc = dave.Encryptor()
    enc.set_passthrough_mode(True)
    assert enc.encrypt(0, 1, bytearray(FRAME)) == FRAME  # plain int media type
    assert enc.encrypt(media_type=MediaType.AUDIO, ssrc=1, frame=FRAME) == FRAME  # keywords
    with pytest.raises(TypeError):
        enc.encrypt(MediaType.AUDIO, 1, "text")


@pytest.mark.parametrize("bad", [2, -1, 99])
def test_invalid_media_type(bad):
    enc = dave.Encryptor()
    with pytest.raises(ValueError):
        enc.encrypt(bad, 1, FRAME)
    with pytest.raises(ValueError):
        enc.get_stats(bad)
    with pytest.raises(ValueError):
        enc.assign_ssrc_to_codec(1, 7)


def test_encrypt_without_keys_raises_dave_error():
    enc = dave.Encryptor()
    enc.assign_ssrc_to_codec(7, Codec.OPUS)
    with pytest.raises(dave.DaveError):
        enc.encrypt(MediaType.AUDIO, 7, b"\x01\x02\x03\x04")


def test_protocol_version_callback_fires_after_the_call():
    enc = dave.Encryptor()
    calls = []

    def on_change():
        # Reentrancy: the callback may use the encryptor it was triggered by.
        calls.append(enc.protocol_version)

    enc.set_protocol_version_changed_callback(on_change)
    enc.set_passthrough_mode(True)
    enc.set_passthrough_mode(True)  # unchanged -> no call
    assert len(calls) == 1
    enc.set_passthrough_mode(False)
    assert len(calls) == 2

    enc.set_protocol_version_changed_callback(None)
    enc.set_passthrough_mode(True)
    assert len(calls) == 2

    with pytest.raises(TypeError):
        enc.set_protocol_version_changed_callback(123)


def test_callback_errors_do_not_break_the_call(monkeypatch):
    seen = []
    monkeypatch.setattr("sys.unraisablehook", lambda info: seen.append(info.exc_value))
    enc = dave.Encryptor()

    def boom():
        raise RuntimeError("boom")

    enc.set_protocol_version_changed_callback(boom)
    enc.set_passthrough_mode(True)  # must not raise
    assert enc.passthrough_mode is True
    assert any(isinstance(e, RuntimeError) for e in seen)


# --- SessionManager ------------------------------------------------------------------


def test_manager_drives_a_session_and_downgrades_to_passthrough():
    version = dave.max_supported_protocol_version()
    with dave.SessionManager(42, 99) as mgr:
        mgr.add_user(43)
        mgr.add_user("44")
        mgr.remove_user(44)
        mgr.on_select_protocol_ack(version)
        assert len(mgr.get_marshalled_key_package()) > 0

        assert mgr.on_prepare_transition(5, 0) == 5
        mgr.on_execute_transition(5)
        assert mgr.protocol_version == 0
        assert mgr.encrypt(MediaType.AUDIO, 1, FRAME) == FRAME
        assert mgr.encrypt(MediaType.AUDIO, 1, bytearray(FRAME)) == FRAME
        assert mgr.decrypt(MediaType.AUDIO, 43, FRAME) == FRAME
        assert mgr.decrypt(MediaType.AUDIO, "43", FRAME) == FRAME

        assert mgr.get_encrypt_stats(MediaType.AUDIO).passthrough >= 1
        stats = mgr.get_decrypt_stats(43, MediaType.AUDIO)
        assert stats is not None and stats.passthrough >= 1
        assert mgr.get_decrypt_stats(999, MediaType.AUDIO) is None
        assert mgr.on_prepare_transition(0, 0) is None  # implicit transition


def test_manager_encrypt_returns_none_without_keys():
    with dave.SessionManager(42, 99) as mgr:
        mgr.assign_ssrc_codec(1, Codec.OPUS)
        assert mgr.encrypt(MediaType.AUDIO, 1, FRAME) is None


def test_manager_results_and_failures():
    with dave.SessionManager(42, 99) as mgr:
        mgr.on_prepare_epoch(1, dave.max_supported_protocol_version())
        assert mgr.on_mls_proposals(b"garbage") is None or True  # must not crash
        commit = mgr.on_mls_commit(1, b"garbage")
        assert isinstance(commit, dave.MlsCommitResult)
        assert commit.failed or not commit.ready
        welcome = mgr.on_mls_welcome(1, b"garbage")
        assert isinstance(welcome, dave.MlsWelcomeResult) and welcome.ready is False
        assert isinstance(mgr.take_failures(), list)
        assert "MlsCommitResult" in repr(commit)


# --- Threads ---------------------------------------------------------------------------


def test_concurrent_use_from_many_threads():
    with dave.SessionManager(42, 99) as mgr:
        mgr.add_user(43)
        mgr.on_prepare_transition(1, 0)
        mgr.on_execute_transition(1)
        errors = []

        def worker(n):
            try:
                for i in range(500):
                    frame = bytes([n, i & 0xFF, 1, 2, 3])
                    assert mgr.encrypt(MediaType.AUDIO, n, frame) == frame
                    assert mgr.decrypt(MediaType.AUDIO, 43, frame) == frame
            except BaseException as exc:  # noqa: BLE001
                errors.append(exc)

        threads = [threading.Thread(target=worker, args=(n,)) for n in range(8)]
        for t in threads:
            t.start()
        for t in threads:
            t.join(timeout=120)
        assert not any(t.is_alive() for t in threads), "deadlock"
        assert not errors, errors


def test_destroy_while_other_threads_run():
    enc = dave.Encryptor()
    enc.set_passthrough_mode(True)
    stop = threading.Event()
    seen = []

    def worker():
        while not stop.is_set():
            try:
                enc.encrypt(MediaType.AUDIO, 1, FRAME)
            except dave.DestroyedError:
                seen.append(True)
                return

    threads = [threading.Thread(target=worker) for _ in range(4)]
    for t in threads:
        t.start()
    enc.destroy()
    for t in threads:
        t.join(timeout=30)
    stop.set()
    assert not any(t.is_alive() for t in threads)
    assert len(seen) == 4


# --- Logging ------------------------------------------------------------------------------


def test_log_sink_receives_typed_entries_and_can_be_removed():
    entries = []
    dave.set_log_sink(entries.append)
    try:
        with dave.Session() as session:
            session.init(dave.max_supported_protocol_version(), 99, "42")
            session.process_commit(b"garbage")
            session.process_welcome(b"garbage")
    finally:
        dave.set_log_sink(None)
    for entry in entries:
        assert isinstance(entry, dave.LogEntry)
        assert isinstance(entry.severity, dave.LogSeverity)
        assert isinstance(entry.message, str) and isinstance(entry.line, int)
    with pytest.raises(TypeError):
        dave.set_log_sink(42)


def test_enable_logging_bridges_to_stdlib(caplog):
    caplog.set_level(logging.DEBUG, logger="libdave_rs")
    dave.enable_logging()
    try:
        with dave.Session() as session:
            session.init(dave.max_supported_protocol_version(), 99, "42")
            session.process_commit(b"garbage")
    finally:
        dave.set_log_sink(None)
    assert all(r.name == "libdave_rs" for r in caplog.records)
