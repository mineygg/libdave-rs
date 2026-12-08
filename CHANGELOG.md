# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The Node.js, Python and Rust packages are released together and share one version number.

## [Unreleased]

## [0.4.0] - 2026-12-08

### Added

- Node.js: `DaveSessionManager` now has `getLastEpochAuthenticator()`, `getPairwiseFingerprint()`
  and `getPairwiseFingerprintSync()`, matching the Python `SessionManager`.
- Node.js: `Session.getPairwiseFingerprintSync()`, a blocking form of `getPairwiseFingerprint()`.
- Node.js: every user ID parameter accepts `string | bigint`, like Python's `int | str`.
  Strings behave as before.
- The crates.io and PyPI READMEs now link to the documentation and match the npm README in
  detail.

### Changed

- Rust: `encrypt_into` and `decrypt_into` no longer zero-fill the output buffer on every frame.

### Fixed

- Empty MLS payloads (external sender, proposals, commit and welcome) are rejected before they
  reach libdave. mlspp reads the last byte of its input buffer without checking that it exists,
  so an empty payload could crash the process. An empty commit is reported as a failed commit.
  Truncated non-empty payloads can still hit the same check inside mlspp; that needs a fix
  upstream.
- PyPI README: build requirements now say C++17, Perl and make (not C++20 and CMake).

## [0.3.2] - 2026-12-05

### Added

- An unscoped `libdave-rs` npm package that depends on `@mineygg/libdave-rs`.

### Changed

- Smaller binaries: hidden C++ symbol visibility and fat LTO.

### Fixed

- GREASE is disabled in the mlspp build, matching upstream libdave.
- The version sync script handles CRLF line endings and keeps `libdave-py` in `Cargo.lock`.

## [0.3.1] - 2026-12-04

### Added

- Python bindings (PyO3, built with maturin) with prebuilt wheels for all 13 platforms.
- Separate Node.js, Python and Rust documentation.

### Security

- Updated `pyo3` to 0.29 to resolve Dependabot alerts.

## [0.3.0] - 2026-11-30

### Added

- Prebuilt Linux glibc packages for ppc64le, s390x and riscv64.

## [0.2.0] - 2026-11-27

### Added

- The remaining libdave C API functions.
- libdave's upstream tests now run against the shipped libraries in CI.

### Security

- Updated a development dependency (`esbuild`) to fix an arbitrary file read on Windows.

## [0.1.2] - 2026-11-26

### Added

- API documentation.

### Changed

- Platform packages are published under the `@mineygg-core` scope.

The 0.1.x releases also cover the first Node-API package, the `libdave-rs` and
`libdave-rs-sys` crates, libdave 1.3.0, and third-party license notices in every package.

[Unreleased]: https://github.com/mineygg/libdave-rs/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/mineygg/libdave-rs/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/mineygg/libdave-rs/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/mineygg/libdave-rs/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/mineygg/libdave-rs/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/mineygg/libdave-rs/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/mineygg/libdave-rs/releases/tag/v0.1.2
