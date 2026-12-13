# Integration

How Moverse calls the ledger and how indexers read it.

## Extension and app

The user's action transaction (entry, zap, close and so on) carries no fee instruction: those
transactions are often close to Solana's 1232-byte limit. Once an action has landed, its fee is kept as
a pending item on the device and paid shortly after in a separate transaction signed by the same wallet,
with one `record` per item (at most 12 per transaction). Actions without a fee are kept as `note`
items and sent with the next fee payment, or on their own once enough of them have collected.

Instruction data is a one-byte discriminator (`[1]` for `record`, `[2]` for `note`) followed by the
Borsh-encoded arguments.

| Moverse action | Instruction | `action` | `volume` | `fee` |
| --- | --- | --- | --- | --- |
| Open position | `record` | `Open` | SOL value deposited | entry fee |
| Add liquidity | `record` | `Add` | SOL value added | entry fee |
| Close position | `record` | `Close` | SOL value withdrawn | performance fee |
| Zap out | `record` | `Zap` | SOL value withdrawn | performance fee |
| Claim fees | `record` | `Claim` | SOL value of the fees claimed | performance fee |
| Rebalance | `note` | `Rebalance` | position value | |
| Flip | `note` | `Flip` | position value | |
| Swap | `record` | `Swap` | SOL value of the input | swap fee |
| Send | `record` | `Send` | SOL value sent | send fee |

`treasury_fee` is the part of the fee that funds cashback and referral rewards for this user. The
client computes it from the user's cashback rate and referral chain. Pass the treasury account only
when it is not 0, and pass the pool when the action touches one.

When a fee is 0, use `note` with the same `action`.

## Subscriptions

Paid plans are bought with one `subscribe` instruction signed by the user. `plan` is the plan number
used by the website and `months` is the length bought.

## Payouts

Cashback, referral and reward claims are paid by the Moverse backend with one `payout` instruction
signed by the treasury key. Each claim becomes one `PayoutMade` event.

## Indexer

1. Subscribe to the program ID with a Helius webhook.
2. For each successful transaction, decode every `Program data:` log emitted by the program with
   the IDL (`LedgerEntry`, `SubscriptionPaid`, `PayoutMade`).
3. Store `(signature, index)` as the unique key so retries and backfills are idempotent.
4. Backfill with `getSignaturesForAddress` on the program ID for any gap.

Every number on the stats page is a sum over these rows, and each row links to its transaction.
