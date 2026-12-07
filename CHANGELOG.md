# Changelog

All notable changes to this project are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project uses
[Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-08

### Added

- `record` instruction: pays the action fee, split between the platform wallet and the treasury, and
  emits `LedgerEntry` with volume, fee, platform share and treasury share.
- `note` instruction: emits `LedgerEntry` for actions without a fee.
- `subscribe` instruction: pays a subscription to the platform wallet and emits `SubscriptionPaid`.
- `payout` instruction: pays cashback, referral and other rewards from the treasury and emits
  `PayoutMade`. Only the treasury can sign it.
- Platform wallet and treasury fixed in the program; limits of 10 SOL per fee and 100 SOL per
  subscription or payout.
- Embedded `security.txt` and on-chain metadata (name, logo, contacts).
