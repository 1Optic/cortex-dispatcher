# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Update Rust dependencies, including rusqlite 0.43.
- Use rustls's AWS-LC crypto provider to avoid the deprecated ring provider.
- Update the runtime image to the current Debian stable-slim digest.

## [2.0.4] - 2026-09-22

### Changed

-Upgrade to Rust edition 2024

### Fixed

- db: Improve connection logic and robustness

## [2.0.3] - 2026-09-10

### Fixed

- config: Add check on duplicate source directories
- db: Add periodic database retention enforcement
- sftp: Handle DNS outages gracefully

## [2.0.2] - 2026-06-17

### Fixed

- Add watch on new subdirectories on watched directories

## [2.0.1] - 2026-05-01

### Fixed

- Prevent errors on concurrent file move or deletion

## [2.0.0] - 2026-03-16

### Added

- Manage database with Refinery migrations

### Changed

- Switch database from PostgreSQL to SQLite

## [1.7.0] - 2025-02-09

### Added

- Added deduplication by file name

## [1.6.1] - 2024-10-29

### Fixed

- Use Debian Trixie for Docker image to fix OpenSSL error

## [1.6.0] - 2024-09-12

### Added

- Add TLS implementation

### Changed

- Upgrade dependencies

## [1.5.0] - 2024-09-03

### Added

- Option for specifying dev-stack root directory.

### Fixed

- Fix handling of stop signal (SIGTERM) for clean shutdown.

[1.5.0]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/1.4.0...1.5.0
[1.6.0]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/1.5.0...1.6.0
[1.6.1]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/1.6.0...1.6.1
[1.7.0]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/1.6.1...1.7.0
[2.0.0]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/1.7.0...2.0.0
[2.0.1]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/2.0.0...2.0.1
[2.0.2]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/2.0.1...2.0.2
[2.0.3]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/2.0.2...2.0.3
[2.0.4]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/2.0.3...2.0.4
[Unreleased]: https://gitlab.1optic.io/hitc/cortex-dispatcher/-/compare/2.0.4...HEAD
