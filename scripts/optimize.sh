#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ARTIFACT="${ROOT}/artifacts"
mkdir -p "$ARTIFACT"

if command -v cosmwasm-check >/dev/null 2>&1; then
  cargo build --release --target wasm32-unknown-unknown -p dsusd-vault
  cosmwasm-check target/wasm32-unknown-unknown/release/dsusd_vault.wasm
  cp target/wasm32-unknown-unknown/release/dsusd_vault.wasm "$ARTIFACT/"
  echo "Wasm copied to $ARTIFACT/dsusd_vault.wasm"
else
  echo "Install the pinned CosmWasm optimizer or cosmwasm-check before producing a production artifact." >&2
  exit 1
fi
