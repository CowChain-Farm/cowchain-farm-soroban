# Cowchain Farm — Soroban contract

[![Stellar](https://img.shields.io/badge/Stellar-7D00FF?style=for-the-badge&logo=Stellar&logoColor=white)](https://stellar.org)
[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![CI](https://github.com/CowChain-Farm/cowchain-farm-soroban/actions/workflows/ci.yml/badge.svg)](https://github.com/CowChain-Farm/cowchain-farm-soroban/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

<div align="center">
  <img src="cowchain_farm.png" alt="Cowchain Farm" width="480">
  <p>On-chain cow farming game written for the Stellar Soroban runtime.</p>
</div>

## Overview

This repository contains the smart contract behind Cowchain Farm. Players buy, feed and sell cows.
A cow's value changes with feeding discipline: timely feeding increases the price, late feeding
decreases it, and a cow that is not fed within a day expires from temporary storage.

The companion repositories in the [CowChain Farm organization](https://github.com/orgs/CowChain-Farm/repositories):

| Repository | Purpose |
| --- | --- |
| `cowchain-farm-soroban` | This contract |
| `CowChain_app` | Flutter client |
| `CowChain_alert` | Event ingestion and push notifications |

## Contract API

| Function | Auth | Description |
| --- | --- | --- |
| `init(admin, native_token, message)` | admin | Initializes the contract. `message` must match the configured init password. |
| `upgrade(new_wasm_hash)` | admin | Replaces the contract WASM. |
| `bump_instance(ledger_amount)` | admin | Extends instance storage lifetime. |
| `health_check()` | — | Returns the current ledger sequence. |
| `open_donation(from, amount)` | donor | Transfers native tokens to the contract. |
| `buy_cow(user, cow_name, cow_id, cow_breed)` | user | Purchases a cow and registers ownership. |
| `sell_cow(user, cow_id)` | user | Appraises and sells an adult cow. |
| `cow_appraisal(cow_id)` | — | Returns the current sale price. |
| `feed_the_cow(user, cow_id)` | user | Updates feeding stats and refreshes storage TTL. |
| `get_all_cow(user)` | user | Lists the user's living cows. |

### Breeds

`Jersey`, `Limousin`, `Hallikar`, `Hereford`, `Holstein`, `Simmental`. Base prices are defined in
[`src/constants.rs`](src/constants.rs) and are expressed in XLM, converted to stroops on chain.

### Feeding windows

Assuming roughly five seconds per ledger:

| Window | Ledgers | Effect on price |
| --- | --- | --- |
| Full | 0–4,320 | No action needed |
| On time | 4,320–8,640 | +0.5% |
| Late | 8,640–12,960 | +0.25% |
| Forgotten | > 12,960 | −1% |

A cow expires after 17,280 ledgers (about 24 hours) without feeding. The total price adjustment is
clamped so a cow can never be worth less than zero.

### Storage

- Contract instance: bumped at initialization and by `bump_instance`.
- Ownership records: persistent storage, bumped for one week on cow activity.
- Cow records: temporary storage, bumped for 24 hours on feeding.

## Project structure

```text
src/lib.rs         Contract entry points, pricing helpers and unit tests
src/interface.rs   Public trait implemented by the contract
src/types.rs       Return types and cow data structures
src/enums.rs       Storage keys, status codes and cow breeds
src/constants.rs   Timing, pricing and initialization constants
```

## Prerequisites

- Rust 1.85.1 with the `wasm32-unknown-unknown` target (pinned in [`rust-toolchain.toml`](rust-toolchain.toml)).
- Soroban CLI compatible with the SDK version pinned in [`Cargo.toml`](Cargo.toml).
- A funded Stellar account on the network you deploy to.

```shell
rustup target add wasm32-unknown-unknown
cargo install --locked soroban-cli
```

Check your setup with `rustc --version`, `soroban --version` and
`rustup target list --installed`.

## Build and test

```shell
cargo fmt --all -- --check
cargo test
cargo build --target wasm32-unknown-unknown --release
```

The release artifact is written to
`target/wasm32-unknown-unknown/release/cowchain_farm.wasm`.

Unit tests live next to their subjects: pricing and feeding arithmetic are covered in
[`src/lib.rs`](src/lib.rs), and default-value behavior in [`src/types.rs`](src/types.rs). CI runs
the same commands on every push and pull request.

## Deploy

[`deploy.sh`](deploy.sh) builds and deploys the contract. Configure it with environment variables
instead of editing the script:

```shell
export SOROBAN_ACCOUNT=<your-named-cli-account>
export SOROBAN_RPC_URL=<rpc-endpoint>
export SOROBAN_NETWORK_PASSPHRASE=<network-passphrase>
./deploy.sh
```

The script prints the deployed contract address. Store it and pass it to the client and the
notification service.

## Initialize

Before the first call, replace `INIT_PASSWORD` in [`src/constants.rs`](src/constants.rs) with a
value only you know, or use a deployer contract. The password only guards initialization; it is
not an admin credential.

```shell
soroban contract invoke \
  --id <contract-address> \
  --source <admin-secret> \
  --rpc-url "$SOROBAN_RPC_URL" \
  --network-passphrase "$SOROBAN_NETWORK_PASSPHRASE" \
  -- \
  init \
  --admin <admin-public-key> \
  --native_token <native-asset-contract-id> \
  --message "<your-init-password>"
```

> Never commit real secret keys. Use environment variables or a local, ignored file.

## Security

This contract is unaudited and targets an early Soroban SDK. Do not use it with real funds without
a security review. See [SECURITY.md](SECURITY.md) for reporting instructions.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Changes are summarized in [CHANGELOG.md](CHANGELOG.md).

## License

Distributed under the [MIT License](LICENSE).
