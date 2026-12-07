# Integration

How Moverse calls the ledger and how indexers read it.

## Extension and app

The fee instruction that Moverse already appends to a transaction is replaced by one `record`
instruction. Actions without a fee append one `note` instruction instead.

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
when it is not 0, and pass the pool when the action touches one. Both are usually already in the
transaction.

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
