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
- One-byte discriminators for `record` (`[1]`) and `note` (`[2]`), so they cost as little space as
  possible in Moverse transactions.
- `devnet` build feature with devnet platform and treasury wallets, and a devnet workflow that deploys a
  fresh build and runs the full smoke test, payouts included.

### Deployed

- Mainnet program `MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry`, deployed 8 December 2026.
- Devnet program `DEw316idvkd1GwbwBdVQApHSvJFaCtdk1XcVagpEsnXN`.
