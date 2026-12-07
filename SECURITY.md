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
| Moverse Ledger program | `8WLC56L3bSPZ7G21cVSznGAQGYu7kqurfL47Zg3qAiae` |
| Platform wallet | `BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS` |
| Treasury | `2pEKpYafSCj3ZC2Dvuvv7tRZ7PunXpF9Z7NnbaixMFEE` |

The program holds no funds and stores no state. In scope are any ways to make it pay an account other
than the platform wallet or the treasury, make a payout without the treasury signature, move more than
the requested amount, or emit an event that does not match the transaction.

## Supported versions

Only the version deployed on mainnet is supported. Each deployed version is tagged in this repository.
