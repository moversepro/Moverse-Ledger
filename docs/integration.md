# Integration

How the Moverse clients call the ledger and how the indexer reads it.

## Client

The fee instruction that Moverse already appends to a transaction is replaced by one `record`
instruction. Actions without a fee append one `note` instruction instead.

| Moverse action | Instruction | `action` | `amount` | `fee` |
| --- | --- | --- | --- | --- |
| Open position | `record` | `Open` | SOL value deposited | entry fee |
| Add liquidity | `record` | `Add` | SOL value added | entry fee |
| Close position | `record` | `Close` | LP fees claimed | performance fee |
| Zap out | `record` | `Zap` | LP fees claimed | performance fee |
| Claim fees | `record` | `Claim` | LP fees claimed | performance fee |
| Rebalance | `note` | `Rebalance` | position value | |
| Flip | `note` | `Flip` | position value | |
| Swap | `record` | `Swap` | input amount | swap fee |
| Send | `record` | `Send` | amount sent | send fee |

Pass the pool address as the `pool` account when the action touches a pool. It is usually already in
the transaction, so it costs one byte. Pass the program ID when there is no pool.

When a performance fee is 0, use `note` with the same `action`.

## Indexer

1. Subscribe to the program ID with a Helius webhook (enhanced or raw transactions).
2. For each successful transaction, read every `Program data:` log emitted by the program and decode it
   with the IDL as `LedgerEntry`.
3. Store `(signature, index)` as the unique key so retries and backfills are idempotent.
4. Backfill with `getSignaturesForAddress` on the program ID for any gap.

Totals published on the stats page (transactions, wallets, volume, fees by action) are sums over these
rows. Each row links to its transaction, so every number can be checked on an explorer.
