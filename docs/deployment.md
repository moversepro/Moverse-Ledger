# Deployment

This guide covers a first deployment and every upgrade after it. Run it on Linux or WSL (Ubuntu).

## 1. Toolchain

| Tool | Version |
| --- | --- |
| Rust | stable (from `rust-toolchain.toml`) |
| Solana CLI | 4.3.0 |
| Anchor CLI | 1.2.1 |

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sh -c "$(curl -sSfL https://release.anza.xyz/v4.3.0/install)"
cargo install avm --git https://github.com/solana-foundation/anchor --tag v1.2.1 --locked
avm install 1.2.1 && avm use 1.2.1
```

## 2. Program ID (first deployment only)

Generate the program keypair. A short prefix makes the address recognisable.

```sh
solana-keygen grind --starts-with MVRS:1
mkdir -p target/deploy
mv MVRS*.json target/deploy/moverse_ledger-keypair.json
anchor keys sync
```

`anchor keys sync` writes the new address into `declare_id!` and `Anchor.toml`. Update the address in
`README.md` and `SECURITY.md`, then commit.

Keep `target/deploy/moverse_ledger-keypair.json` offline. It is only needed for the first deployment.

## 3. Build and test

```sh
anchor build
cargo test --package moverse-ledger --test ledger
```

Anchor 1.2 builds the program as sBPF v3, the format Solana requires for new deployments. Check it
with `readelf -h target/deploy/moverse_ledger.so | grep Flags`, which shows `0x3`.

Commit `Cargo.lock` so every build uses the same dependency versions.

Never build a mainnet release with `--features devnet`. That feature replaces the platform wallet and the
treasury with devnet wallets.

## 4. Release

```sh
git tag v1.0.0
git push origin main --tags
```

## 5. Deploy

Deploy to devnet first, then mainnet:

```sh
solana program deploy target/deploy/moverse_ledger.so \
  --program-id target/deploy/moverse_ledger-keypair.json \
  --url devnet

solana program deploy target/deploy/moverse_ledger.so \
  --program-id target/deploy/moverse_ledger-keypair.json \
  --url mainnet-beta \
  --with-compute-unit-price 100000 \
  --max-sign-attempts 50
```

## 6. IDL and metadata

Publish the IDL and the program metadata (name, logo, description, contacts) so explorers can show and
decode the program:

```sh
anchor idl init --filepath target/idl/moverse_ledger.json --provider.cluster mainnet
npx @solana-program/program-metadata@latest write security <PROGRAM_ID> ./metadata/security.json \
  --keypair ~/.config/solana/id.json --rpc https://api.mainnet-beta.solana.com
```

Both must be signed by the upgrade authority.

## 7. Upgrade authority

Move the upgrade authority to the Moverse multisig on [Squads](https://squads.so):

```sh
solana program set-upgrade-authority <PROGRAM_ID> \
  --new-upgrade-authority <SQUADS_VAULT_ADDRESS> \
  --skip-new-upgrade-authority-signer-check \
  --url mainnet-beta
```

After this, upgrades are proposed and approved in Squads.

## 8. Explorer listing

- **Solscan:** submit the program for a name label at https://solscan.io (Contact us, then Update label),
  with the program ID, the name "Moverse Ledger", the logo from `assets/logo.png` and a link to this
  repository.
- **Solana Explorer and SolanaFM** read the on-chain metadata from step 6.

## Upgrades

1. Bump the version in `programs/moverse-ledger/Cargo.toml`, `metadata/security.json` and
   `CHANGELOG.md`.
2. Repeat steps 3 to 6. Use `solana program deploy` with the same program ID, or a Squads proposal once
   the authority is a multisig.
3. Append new `Action` variants only at the end. Clients and indexers rely on the numbering.
