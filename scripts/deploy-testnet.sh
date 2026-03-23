#!/bin/bash
set -e

echo "Building WASM binaries..."
cargo build --target wasm32-unknown-unknown --release

echo "Deploying Vesting Engine..."
VESTING_ID=$(soroban contract deploy --wasm target/wasm32-unknown-unknown/release/tidesplit_vesting_engine.wasm --source admin --network testnet)

echo "Deploying Split Registry..."
REGISTRY_ID=$(soroban contract deploy --wasm target/wasm32-unknown-unknown/release/tidesplit_split_registry.wasm --source admin --network testnet)

echo "Deployment Successful."
echo "VESTING_ENGINE_ID=$VESTING_ID"
echo "SPLIT_REGISTRY_ID=$REGISTRY_ID"
