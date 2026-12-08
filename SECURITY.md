# Security Policy

## Reporting a vulnerability

Please report security issues privately. Do not open a public issue.

- Discord: https://discord.gg/7fR9RnDUJ (open a ticket and ask for the security team)
- Telegram: [@moversepro](https://t.me/moversepro)
- X: [@moversepro](https://x.com/moversepro)

Include the program ID, a description of the issue, and steps or a transaction that reproduces it.
We acknowledge reports within 48 hours and keep you informed until the issue is resolved.

## Scope

| Item | Address |
| --- | --- |
| Moverse Ledger program | `MVRSWPiNhrqVsSrbdCF6B3vcMF6ExvKmuUAg8ELhfry` |
| Platform wallet | `BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS` |
| Treasury | `CjmgAe16G4vxKbZeXoPNf7dd7RqM8crWxFcU2yVvMVRS` |

The program holds no funds and stores no state. In scope are any ways to make it pay an account other
than the platform wallet or the treasury, make a payout without the treasury signature, move more than
the requested amount, or emit an event that does not match the transaction.

## Supported versions

Only the version deployed on mainnet is supported. Each deployed version is tagged in this repository.
