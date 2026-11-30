# Changelog

All notable changes to the Cowchain Farm Soroban contract are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Unit coverage for breed pricing and appraisal calculations.
- A CI workflow that checks formatting, lints, tests and the WASM build.
- Contributor, security and deployment documentation.

### Changed

- Deployment settings are supplied through environment variables instead of being hard-coded.

## [0.1.2] - 2026-11-27

### Added

- `open_donation` entry point.

### Changed

- Upgraded the contract to the Soroban 20.0.0-rc1 SDK.
