<p align="center">
  <img src="assets/logo.png" alt="Moverse" width="96" height="96" />
</p>

<h1 align="center">Moverse Ledger</h1>

<p align="center">
  On-chain activity ledger for <a href="https://moverse.pro">Moverse</a>, the LP toolkit for Meteora.
</p>

<p align="center">
  <a href="https://github.com/moversepro/Moverse-Ledger/actions/workflows/ci.yml"><img src="https://github.com/moversepro/Moverse-Ledger/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/anchor-1.2.1-6b46c1.svg" alt="Anchor 1.2.1" />
  <img src="https://img.shields.io/badge/solana-4.3.0-14f195.svg" alt="Solana 4.3.0" />
</p>

## Overview

Moverse Ledger is the on-chain record of everything that happens through
[Moverse](https://moverse.pro): trading volume, fees, how each fee is split, subscriptions, and
every cashback and referral payout. Each of these is an event emitted by the instruction that
moves the funds, so the record and the payment can never disagree.

The program is deliberately small:

- **No custody.** It holds no funds and creates no accounts.
- **Fixed destinations.** The platform wallet and the treasury are fixed in the source. Fees and
  subscriptions can only be paid to them, and only the treasury can make payouts.
- **Bounded.** A fee is at most 10 SOL; a subscription or a payout at most 100 SOL.
- **Small instructions.** `record` and `note` use one-byte discriminators (`1` and `2`) instead of
  Anchor's eight bytes, so they stay cheap to include. Moverse pays fees in a separate transaction after
  the user's action has landed, with up to 12 `record` instructions per transaction, so the action
  itself stays within Solana's 1232-byte limit.

Because every entry is an on-chain event, anyone can rebuild Moverse's volume, fees, revenue and
payouts from the chain alone. The public dashboard at [moverse.pro/stats](https://moverse.pro/stats)
and the DefiLlama adapter ([docs/defillama.md](docs/defillama.md)) are built this way.

## Deployments

| Network | Program ID | Version |
| --- | --- | --- |
| Mainnet | `MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry` | 1.0.0, deployed 8 December 2026 |
| Devnet | `DEw316idvkd1GwbwBdVQApHSvJFaCtdk1XcVagpEsnXN` | 1.0.0, built with the `devnet` feature |

| Mainnet account | Address |
| --- | --- |
| Program data | `5oKu9iN3ax9rSVH37FMhCbbfD8HpyMiMbuUAECHw2tgo` |
| Upgrade authority | `GzJqbSfbPWRBBx41pzfFnsbVbMATZybb5jTnnKqgMVRS` |

| Wallet | Address | Role |
| --- | --- | --- |
| Platform | `BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS` | Receives the platform share of fees and all subscriptions |
| Treasury | `CjmgAe16G4vxKbZeXoPNf7dd7RqM8crWxFcU2yVvMVRS` | Receives the reward share of fees and pays cashback, referral and other rewards |

## Instructions

Instruction data is the discriminator followed by the Borsh-encoded arguments. `record` and `note`
use the one-byte discriminators `[1]` and `[2]`; `subscribe` and `payout` keep Anchor's default
eight-byte discriminators, whose first bytes never start with 1 or 2.

### `record` (discriminator `[1]`)

Pays the fee for an action and emits a `LedgerEntry`. `fee - treasury_fee` goes to the platform
wallet and `treasury_fee` goes to the treasury.

| Account | Writable | Signer | Notes |
| --- | --- | --- | --- |
| `user` | yes | yes | Pays the fee |
| `platform` | yes | no | Must equal the platform wallet |
| `treasury` | yes | no | Optional. Required when `treasury_fee` is not 0 |
| `pool` | no | no | Optional |
| `system_program` | no | no | |

| Argument | Type | Notes |
| --- | --- | --- |
| `action` | `Action` | See below |
| `volume` | `u64` | Value moved by the action, in lamports |
| `fee` | `u64` | Total fee, greater than 0 and at most 10 SOL |
| `treasury_fee` | `u64` | Part of `fee` paid to the treasury, at most `fee` |

Optional accounts are passed as the program ID when absent.

### `note` (discriminator `[2]`)

Emits a `LedgerEntry` for an action without a fee.

| Account | Writable | Signer |
| --- | --- | --- |
| `user` | no | yes |
| `pool` | no | no (optional) |

Arguments: `action: Action`, `volume: u64`.

### `subscribe`

Pays a subscription to the platform wallet and emits `SubscriptionPaid`.

| Account | Writable | Signer |
| --- | --- | --- |
| `user` | yes | yes |
| `platform` | yes | no |
| `system_program` | no | no |

Arguments: `plan: u8`, `months: u16`, `price: u64` (lamports, at most 100 SOL).

### `payout`

Pays cashback, a referral reward or another reward from the treasury and emits `PayoutMade`.
Only the treasury can sign it.

| Account | Writable | Signer |
| --- | --- | --- |
| `treasury` | yes | yes |
| `recipient` | yes | no |
| `system_program` | no | no |

Arguments: `kind: PayoutKind`, `amount: u64` (lamports, at most 100 SOL).

### Enums

| `Action` | | `PayoutKind` | |
| --- | --- | --- | --- |
| 0 | `Open` | 0 | `Cashback` |
| 1 | `Add` | 1 | `Referral` |
| 2 | `Close` | 2 | `Reward` |
| 3 | `Zap` | | |
| 4 | `Rebalance` | | |
| 5 | `Flip` | | |
| 6 | `Claim` | | |
| 7 | `Swap` | | |
| 8 | `Send` | | |

Variants are only ever appended. Clients and indexers rely on the numbering.

## Events

```rust
pub struct LedgerEntry {
    pub version: u8,
    pub action: Action,
    pub user: Pubkey,
    pub pool: Pubkey,          // default key when there is none
    pub volume: u64,           // lamports
    pub fee: u64,              // lamports, 0 for `note`
    pub platform_fee: u64,     // lamports
    pub treasury_fee: u64,     // lamports
    pub slot: u64,
    pub timestamp: i64,
}

pub struct SubscriptionPaid {
    pub version: u8,
    pub user: Pubkey,
    pub plan: u8,
    pub months: u16,
    pub price: u64,            // lamports
    pub slot: u64,
    pub timestamp: i64,
}

pub struct PayoutMade {
    pub version: u8,
    pub kind: PayoutKind,
    pub recipient: Pubkey,
    pub amount: u64,           // lamports
    pub slot: u64,
    pub timestamp: i64,
}
```

Events are written with `emit!` and appear in the transaction logs as `Program data:` lines.
The IDL published on-chain decodes them in any explorer.

## Errors

| Code | Name | Meaning |
| --- | --- | --- |
| 6000 | `InvalidPlatform` | The platform account is not the platform wallet |
| 6001 | `InvalidTreasury` | The treasury account or signer is not the treasury |
| 6002 | `ZeroFee` | `record` was called with a fee of 0. Use `note` instead |
| 6003 | `FeeTooHigh` | The fee is above 10 SOL |
| 6004 | `ShareExceedsFee` | `treasury_fee` is larger than `fee` |
| 6005 | `MissingTreasury` | `treasury_fee` is not 0 but no treasury account was passed |
| 6006 | `ZeroAmount` | A subscription or payout of 0 |
| 6007 | `AmountTooHigh` | A subscription or payout above 100 SOL |

## Development

Requirements: Rust (stable), Solana CLI 4.3.0, Anchor 1.2.1. The program is built as sBPF v3.

```sh
anchor build
cargo test --package moverse-ledger --test ledger
```

Tests run against the compiled program in [LiteSVM](https://github.com/LiteSVM/litesvm).

The `Devnet` workflow deploys a fresh build to devnet and runs `scripts/smoke.mjs` against it: fee split,
note, subscription, payouts (single and split by kind) and a payout signed by the wrong wallet. It runs on
tags named `devnet-*` or from the Actions tab, and closes the program afterwards to reclaim its rent.

Devnet builds use the `devnet` feature, which swaps the platform wallet and the treasury for devnet
wallets so the whole flow can be exercised without mainnet keys. Mainnet builds never enable it.

## Deployment

See [docs/deployment.md](docs/deployment.md).

## Security

See [SECURITY.md](SECURITY.md). The program also embeds a
[security.txt](https://github.com/neodyme-labs/solana-security-txt) with the same contacts.

## License

[MIT](LICENSE)
