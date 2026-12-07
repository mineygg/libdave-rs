import { describe, expect, it } from 'vitest';
import {
  Codec,
  DaveSessionManager,
  Decryptor,
  Encryptor,
  MediaType,
  maxSupportedProtocolVersion,
  Session,
  setLogSink,
} from '../src/index.js';

const GROUP = 1234567890123456789n;
const FRAME = Buffer.from([0xf8, 0xff, 0xfe, 1, 2, 3, 4]);

describe('library', () => {
  it('reports a protocol version', () => {
    expect(maxSupportedProtocolVersion()).toBeGreaterThanOrEqual(1);
  });

  it('accepts and removes a log sink', () => {
    expect(() => setLogSink(() => {})).not.toThrow();
    expect(() => setLogSink(null)).not.toThrow();
  });
});

describe('Session', () => {
  it('produces a key package', () => {
    const session = new Session();
    session.init(maxSupportedProtocolVersion(), GROUP, '42');
    expect(session.getMarshalledKeyPackage().length).toBeGreaterThan(0);
    session.destroy();
  });

  it('rejects an invalid group id', () => {
    const session = new Session();
    expect(() => session.init(1, 'nope', '42')).toThrow(/groupId/);
    expect(() => session.init(1, -1n, '42')).toThrow(/groupId/);
    expect(() => session.init(1, 2n ** 64n, '42')).toThrow(/groupId/);
  });

  it('survives garbage MLS input', () => {
    const session = new Session();
    session.init(maxSupportedProtocolVersion(), GROUP, '42');
    const junk = Buffer.from([1, 2, 3]);
    const commit = session.processCommit(junk);
    expect(commit.roster).toEqual([]);
    expect(commit.rosterSignatures).toEqual({});
    expect(session.processWelcome(junk)).toBeNull();
    expect(session.processProposals(junk)).toBeNull();
    expect(Array.isArray(session.takeFailures())).toBe(true);
  });

  it('tracks recognized users', () => {
    const session = new Session();
    session.addRecognizedUser('43');
    session.removeRecognizedUser('43');
    expect(() => session.addRecognizedUser('4\u00003')).toThrow(/user id/);
  });

  it('rejects a fingerprint request without an MLS group', async () => {
    const session = new Session();
    session.init(maxSupportedProtocolVersion(), GROUP, '42');
    await expect(session.getPairwiseFingerprint(0, '43')).rejects.toThrow(
      /fingerprint/,
    );
  });

  it('throws from the blocking fingerprint without an MLS group', () => {
    const session = new Session();
    session.init(maxSupportedProtocolVersion(), GROUP, '42');
    expect(() => session.getPairwiseFingerprintSync(0, '43')).toThrow(
      /fingerprint/,
    );
  });

  it('accepts bigint user ids', () => {
    const session = new Session();
    session.init(maxSupportedProtocolVersion(), GROUP, 42n);
    session.addRecognizedUser(43n);
    session.removeRecognizedUser(43n);
    expect(() => session.addRecognizedUser(-1n)).toThrow(/user id/);
  });

  it('throws after destroy', () => {
    const session = new Session();
    session.destroy();
    session.destroy();
    expect(() => session.getMarshalledKeyPackage()).toThrow(/destroyed/);
  });
});

describe('Encryptor and Decryptor', () => {
  it('round-trips in passthrough mode', () => {
    const encryptor = new Encryptor();
    encryptor.setPassthroughMode(true);
    encryptor.assignSsrcToCodec(1, Codec.Opus);
    expect(encryptor.passthroughMode).toBe(true);
    const wire = encryptor.encrypt(MediaType.Audio, 1, FRAME);

    const decryptor = new Decryptor();
    decryptor.transitionToPassthroughMode(true);
    expect(decryptor.decrypt(MediaType.Audio, wire)).toEqual(FRAME);
  });

  it('reports protocol version changes', async () => {
    const encryptor = new Encryptor();
    let calls = 0;
    // The callback does not keep the event loop alive, so wait with a timer.
    const tick = () => new Promise((resolve) => setTimeout(resolve, 20));
    encryptor.setProtocolVersionChangedCallback(() => {
      calls += 1;
    });
    encryptor.setPassthroughMode(true);
    await tick();
    expect(calls).toBe(1);

    encryptor.setProtocolVersionChangedCallback(null);
    encryptor.setPassthroughMode(false);
    await tick();
    expect(calls).toBe(1);
    encryptor.destroy();
    expect(() => encryptor.setProtocolVersionChangedCallback(null)).toThrow(
      /destroyed/,
    );
  });

  it('reports maximum frame sizes', () => {
    const encryptor = new Encryptor();
    const decryptor = new Decryptor();
    expect(
      encryptor.getMaxCiphertextByteSize(MediaType.Audio, FRAME.length),
    ).toBeGreaterThanOrEqual(FRAME.length);
    expect(
      decryptor.getMaxPlaintextByteSize(MediaType.Audio, FRAME.length),
    ).toBeGreaterThanOrEqual(FRAME.length);
  });

  it('throws when encrypting without keys', () => {
    const encryptor = new Encryptor();
    encryptor.assignSsrcToCodec(7, Codec.Opus);
    expect(() => encryptor.encrypt(MediaType.Audio, 7, FRAME)).toThrow(
      /encryption failed/i,
    );
  });
});

describe('DaveSessionManager', () => {
  it('drives a downgrade transition', () => {
    const manager = new DaveSessionManager('42', '99');
    manager.addUser('43');
    manager.onSelectProtocolAck(maxSupportedProtocolVersion());
    expect(manager.getMarshalledKeyPackage().length).toBeGreaterThan(0);

    expect(manager.onPrepareTransition(5, 0)).toBe(5);
    manager.onExecuteTransition(5);
    expect(manager.encrypt(MediaType.Audio, 1, FRAME)).toEqual(FRAME);
    expect(manager.decrypt(MediaType.Audio, '43', FRAME)).toEqual(FRAME);
    expect(manager.getDecryptStats('43', MediaType.Audio)).not.toBeNull();
    expect(manager.getDecryptStats('nobody', MediaType.Audio)).toBeNull();
    manager.destroy();
    expect(() => manager.addUser('44')).toThrow(/destroyed/);
  });
});

describe('DaveSessionManager identity', () => {
  it('accepts bigint user ids', () => {
    const manager = new DaveSessionManager(42n, GROUP);
    manager.addUser(43n);
    expect(manager.getDecryptStats(43n, MediaType.Audio)).toEqual(
      manager.getDecryptStats('43', MediaType.Audio),
    );
    manager.removeUser(43n);
    expect(() => manager.addUser(2n ** 64n)).toThrow(/user id/);
    manager.destroy();
  });

  it('exposes the epoch authenticator and fingerprints like Session', async () => {
    const manager = new DaveSessionManager('42', GROUP);
    manager.onSelectProtocolAck(maxSupportedProtocolVersion());
    expect(Buffer.isBuffer(manager.getLastEpochAuthenticator())).toBe(true);
    await expect(manager.getPairwiseFingerprint(0, '43')).rejects.toThrow(
      /fingerprint/,
    );
    expect(() => manager.getPairwiseFingerprintSync(0, '43')).toThrow(
      /fingerprint/,
    );
    manager.destroy();
    expect(() => manager.getLastEpochAuthenticator()).toThrow(/destroyed/);
  });
});
