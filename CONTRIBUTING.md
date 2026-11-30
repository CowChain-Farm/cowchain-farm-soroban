# Contributing

Thanks for helping improve Cowchain Farm.

## Workflow

1. Fork or branch from the default branch (`futurenet`).
2. Make small, focused changes with descriptive commit messages.
3. Run the checks below before opening a pull request.
4. Describe the behavior change and any contract interface impact in the PR.

## Local checks

```shell
cargo fmt --all -- --check
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
cargo build --target wasm32-unknown-unknown --release
```

## Contract changes

- Any change to a contract function, storage key or data type is a breaking change for clients.
  Call it out explicitly and update `README.md` and `CHANGELOG.md`.
- Do not commit secrets, account keys, RPC credentials or deployment addresses.
- Keep numerical constants in `src/constants.rs` with a short explanation of the unit.

## Reporting issues

Open an issue with the toolchain versions (`rustc --version`, `soroban --version`), the network,
the call that failed and the status value returned by the contract.
