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
  <img src="https://img.shields.io/badge/anchor-1.1.2-6b46c1.svg" alt="Anchor 1.1.2" />
  <img src="https://img.shields.io/badge/solana-3.1.10-14f195.svg" alt="Solana 3.1.10" />
</p>

## Overview

Every action taken through Moverse (opening a position, closing, Zap, rebalancing, swapping, sending)
is recorded by this program as a `LedgerEntry` event. When the action carries a platform fee, the same
instruction transfers that fee to the Moverse treasury.

The program is deliberately small:

- **No custody.** It holds no funds and creates no accounts.
- **One destination.** The treasury address is fixed in the source. The program cannot pay anyone else.
- **Bounded.** A single fee can never exceed 10 SOL.
- **Same transaction.** It replaces the plain fee transfer that Moverse already adds, so it adds no
  extra transaction and no extra round trip.

Because every entry is an on-chain event, anyone can rebuild Moverse's activity and fee totals from
the chain alone. The public dashboard at [moverse.pro/stats](https://moverse.pro/stats) is built this way.

## Deployments

| Network | Program ID |
| --- | --- |
| Mainnet | `8WLC56L3bSPZ7G21cVSznGAQGYu7kqurfL47Zg3qAiae` |
| Devnet | `8WLC56L3bSPZ7G21cVSznGAQGYu7kqurfL47Zg3qAiae` |

Treasury: `BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS`

## Instructions

### `record`

Pays `fee` lamports from the user to the treasury and emits a `LedgerEntry`.

| Account | Writable | Signer | Notes |
| --- | --- | --- | --- |
| `user` | yes | yes | Pays the fee |
| `treasury` | yes | no | Must equal the program treasury |
| `pool` | no | no | Optional. Pass the program ID when there is none |
| `system_program` | no | no | |

| Argument | Type | Notes |
| --- | --- | --- |
| `action` | `Action` | See below |
| `amount` | `u64` | Value the action was measured on, in lamports |
| `fee` | `u64` | Greater than 0 and at most 10 SOL |

### `note`

Emits a `LedgerEntry` for an action without a fee.

| Account | Writable | Signer |
| --- | --- | --- |
| `user` | no | yes |
| `pool` | no | no (optional) |

Arguments: `action: Action`, `amount: u64`.

### `Action`

| Value | Name |
| --- | --- |
| 0 | `Open` |
| 1 | `Add` |
| 2 | `Close` |
| 3 | `Zap` |
| 4 | `Rebalance` |
| 5 | `Flip` |
| 6 | `Claim` |
| 7 | `Swap` |
| 8 | `Send` |

## Events

```rust
pub struct LedgerEntry {
    pub version: u8,
    pub action: Action,
    pub user: Pubkey,
    pub pool: Pubkey,   // default key when there is none
    pub amount: u64,    // lamports
    pub fee: u64,       // lamports, 0 for `note`
    pub slot: u64,
    pub timestamp: i64,
}
```

Events are written with `emit!` and appear in the transaction logs as `Program data:` lines.
The IDL published on-chain decodes them in any explorer.

## Errors

| Code | Name | Meaning |
| --- | --- | --- |
| 6000 | `InvalidTreasury` | The treasury account is not the program treasury |
| 6001 | `ZeroFee` | `record` was called with a fee of 0. Use `note` instead |
| 6002 | `FeeTooHigh` | The fee is above 10 SOL |

## Development

Requirements: Rust (stable), Solana CLI 3.1.10, Anchor 1.1.2.

```sh
anchor build
cargo test --package moverse-ledger --test ledger
```

Tests run against the compiled program in [LiteSVM](https://github.com/LiteSVM/litesvm).

## Deployment

See [docs/deployment.md](docs/deployment.md).

## Security

See [SECURITY.md](SECURITY.md). The program also embeds a
[security.txt](https://github.com/neodyme-labs/solana-security-txt) with the same contacts.

## License

[MIT](LICENSE)
