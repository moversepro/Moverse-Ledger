<p align="center">
  <img src="assets/readme/hero.svg" alt="Moverse Ledger: the on-chain record of every fee, subscription and payout on Moverse" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/moversepro/Moverse-Ledger/actions/workflows/ci.yml"><img src="https://github.com/moversepro/Moverse-Ledger/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-FFEF46.svg?labelColor=0B0B0C" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/anchor-1.2.1-FFEF46.svg?labelColor=0B0B0C" alt="Anchor 1.2.1" />
  <img src="https://img.shields.io/badge/solana-4.3.0-FFEF46.svg?labelColor=0B0B0C" alt="Solana 4.3.0" />
  <a href="https://solscan.io/account/MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry"><img src="https://img.shields.io/badge/mainnet-live-3DDC84.svg?labelColor=0B0B0C" alt="Mainnet: live" /></a>
</p>

<p align="center">
  <a href="https://moverse.pro">Website</a> ·
  <a href="https://moverse.pro/stats">Stats</a> ·
  <a href="https://solscan.io/account/MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry">Solscan</a> ·
  <a href="docs/integration.md">Integration</a> ·
  <a href="docs/deployment.md">Deployment</a> ·
  <a href="SECURITY.md">Security</a>
</p>

<p align="center"><img src="assets/readme/sec-overview.svg" alt="01 Overview" width="100%" /></p>

Moverse Ledger is the on-chain record of everything that happens through
[Moverse](https://moverse.pro), the LP toolkit for Meteora: trading volume, fees, how each fee is split,
subscriptions, and every cashback and referral payout. Each of these is an event emitted by the
instruction that moves the funds, so the record and the payment can never disagree.

<table>
  <tr>
    <td width="25%" valign="top"><b>No custody</b><br /><sub>It holds no funds and creates no accounts.</sub></td>
    <td width="25%" valign="top"><b>Fixed destinations</b><br /><sub>Fees and subscriptions can only go to the platform wallet and the treasury, fixed in the source. Only the treasury can make payouts.</sub></td>
    <td width="25%" valign="top"><b>Bounded</b><br /><sub>A fee is at most 10 SOL; a subscription or a payout at most 100 SOL.</sub></td>
    <td width="25%" valign="top"><b>Small instructions</b><br /><sub><code>record</code> and <code>note</code> use one-byte discriminators (<code>1</code> and <code>2</code>) instead of Anchor's eight bytes.</sub></td>
  </tr>
</table>

<p align="center"><img src="assets/readme/flow.svg" alt="How a fee is recorded: user action, then the fee job after the action lands, then record (up to 12 per transaction), split between the platform wallet and the treasury, emitting LedgerEntry for indexers" width="100%" /></p>

Moverse pays fees in a separate transaction after the user's action has landed, with up to 12 `record`
instructions per transaction, so the action itself stays within Solana's 1232-byte limit.

Because every entry is an on-chain event, anyone can rebuild Moverse's volume, fees, revenue and
payouts from the chain alone. The public dashboard at [moverse.pro/stats](https://moverse.pro/stats)
and the DefiLlama adapter ([docs/defillama.md](docs/defillama.md)) are built this way.

<p align="center"><img src="assets/readme/sec-deployments.svg" alt="02 Deployments" width="100%" /></p>

| Network | Program ID | Version |
| --- | --- | --- |
| Mainnet | [`MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry`](https://solscan.io/account/MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry) | 1.0.0, deployed 8 December 2026 |
| Devnet | [`DEw316idvkd1GwbwBdVQApHSvJFaCtdk1XcVagpEsnXN`](https://solscan.io/account/DEw316idvkd1GwbwBdVQApHSvJFaCtdk1XcVagpEsnXN?cluster=devnet) | 1.0.0, built with the `devnet` feature |

| Mainnet account | Address |
| --- | --- |
| Program data | `5oKu9iN3ax9rSVH37FMhCbbfD8HpyMiMbuUAECHw2tgo` |
| Upgrade authority | `GzJqbSfbPWRBBx41pzfFnsbVbMATZybb5jTnnKqgMVRS` |

| Wallet | Address | Role |
| --- | --- | --- |
| Platform | `BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS` | Receives the platform share of fees and all subscriptions |
| Treasury | `CjmgAe16G4vxKbZeXoPNf7dd7RqM8crWxFcU2yVvMVRS` | Receives the reward share of fees and pays cashback, referral and other rewards |

<p align="center"><img src="assets/readme/sec-instructions.svg" alt="03 Instructions" width="100%" /></p>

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

<p align="center"><img src="assets/readme/sec-events.svg" alt="04 Events and errors" width="100%" /></p>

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

### Errors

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

<p align="center"><img src="assets/readme/sec-development.svg" alt="05 Development" width="100%" /></p>



### Deployment

See [docs/deployment.md](docs/deployment.md).

### Security

See [SECURITY.md](SECURITY.md). The program also embeds a
[security.txt](https://github.com/neodyme-labs/solana-security-txt) with the same contacts.

<br />

<p align="center">
  <img src="assets/logo.svg" alt="Moverse" width="40" height="40" /><br />
  <sub>MIT licensed · built for <a href="https://moverse.pro">Moverse</a></sub>
</p>
