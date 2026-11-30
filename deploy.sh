#!/usr/bin/env bash
set -euo pipefail

: "${SOROBAN_ACCOUNT:?Set SOROBAN_ACCOUNT to the named CLI account}"
: "${SOROBAN_RPC_URL:?Set SOROBAN_RPC_URL to the network RPC endpoint}"
: "${SOROBAN_NETWORK_PASSPHRASE:?Set SOROBAN_NETWORK_PASSPHRASE for the target network}"

WASM_PATH="target/wasm32-unknown-unknown/release/cowchain_farm.wasm"

echo "==> Cleaning build artifacts"
cargo clean

echo "==> Building contract"
cargo build --target wasm32-unknown-unknown --release

echo "==> Deploying contract to ${SOROBAN_RPC_URL}"
soroban contract deploy \
    --wasm "$WASM_PATH" \
    --source "$SOROBAN_ACCOUNT" \
    --rpc-url "$SOROBAN_RPC_URL" \
    --network-passphrase "$SOROBAN_NETWORK_PASSPHRASE"
