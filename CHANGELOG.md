# Changelog

All notable changes to this project are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project uses
[Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-08

### Added

- `record` instruction: pays the action fee to the treasury and emits `LedgerEntry`.
- `note` instruction: emits `LedgerEntry` for actions without a fee.
- Treasury address fixed in the program; fee capped at 10 SOL per action.
- Embedded `security.txt` and on-chain metadata (name, logo, contacts).
