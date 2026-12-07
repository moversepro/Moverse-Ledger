# DefiLlama

Moverse reports volume, fees and revenue to DefiLlama from the events of this program alone. No
off-chain data is needed.

## Metrics

All amounts are in lamports and priced in SOL at the time of the event.

| DefiLlama metric | Source |
| --- | --- |
| Volume | Sum of `LedgerEntry.volume` for `Open`, `Add`, `Close`, `Zap`, `Swap` and `Send` |
| Fees | Sum of `LedgerEntry.fee`, plus `SubscriptionPaid.price` |
| Revenue | Sum of `LedgerEntry.platform_fee`, plus `SubscriptionPaid.price` |
| User incentives | Sum of `PayoutMade.amount` (cashback, referral and rewards) |

`LedgerEntry.treasury_fee` is the part of fees set aside for user incentives. Over time it funds the
payouts counted above.

Rebalance and Flip entries (`note`) move liquidity inside an existing position. They are recorded but
not counted as volume, so the same value is not counted twice.

## Adapter

The adapter for [DefiLlama/dimension-adapters](https://github.com/DefiLlama/dimension-adapters) reads
the program's events for the requested day and sums them as above. Inputs it needs:

- Program ID: `8WLC56L3bSPZ7G21cVSznGAQGYu7kqurfL47Zg3qAiae`
- Event layouts: `target/idl/moverse_ledger.json` (also published on-chain)
- Chain: `solana`

The same sums can be checked by anyone with the IDL and an RPC node, and against the balances of the
platform wallet and the treasury.
