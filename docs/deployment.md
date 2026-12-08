# Deployment runbook

## 1. Choose the target Terra network

Set these values only after checking the network's current chain ID, RPC, LCD, native denomination, and staking parameters:

```bash
export CHAIN_ID="phoenix-1"
export RPC="https://terra-rpc.publicnode.com:443"
export REST="https://terra-lcd.publicnode.com"
export NATIVE_DENOM="uluna"
export DEEPSTATE_VALIDATOR="terravaloper1re2zywqcy5j9a55mzln0c8wya35qluen2w5vnr"
```

This is the Deep State operator address published by the validator's official site. Still verify it from the selected network's staking endpoint immediately before deployment.

## 2. Create the admin wallet

```bash
./scripts/create-admin-wallet.sh dsusd-admin
terrada keys show dsusd-admin -a
```

Back up the keyring and recovery material outside this repository. The admin address is the only address allowed to claim and sweep rewards and update operational settings.

## 3. Build the contract

```bash
cargo test --workspace
cargo build --release -p dsusd-vault --target wasm32-unknown-unknown
```

For production, use the pinned CosmWasm optimizer workflow in `scripts/optimize.sh`, verify the checksum, and upload the exact artifact.

## 4. Instantiate a DSUSD CW20 token

Instantiate a standard CW20 token with:

- name: `DeepState USD`
- symbol: `DSUSD`
- decimals: `6`
- initial balances: empty
- minter: the vault contract address

The vault must be known before the token's minter is finalized. If the token is instantiated first, use a token design that allows setting its minter exactly once, or instantiate through a deterministic address workflow. Never give the vault an unrestricted admin capability unrelated to minting.

## 5. Instantiate the vault

```json
{
  "admin": "terra1...",
  "validator": "terravaloper1...",
  "native_denom": "uluna",
  "dsusd_token": "terra1...",
  "batch_delay_seconds": 259200,
  "protocol_fee_bps": 10
}
```

The default exit readiness time is `undelegation time + 259200 seconds`. The contract records a fixed `ready_at` per exit so later config changes do not rewrite existing user promises.

`protocol_fee_bps: 10` means a 0.1% native LUNA fee on each lock. The fee is transferred to the configured admin wallet, while DSUSD is minted only against the net delegated amount. Only the admin can change this value with `UpdateConfig`; set it to `0` to disable the fee.

## 6. Configure Keplr

The frontend calls `experimentalSuggestChain` with the chain ID, RPC/LCD, Terra bech32 prefixes, `uluna` currency metadata, and `cosmwasm` feature. Keep endpoint configuration in environment variables and never hard-code a private RPC key.

## 7. Operational checks

Before accepting deposits:

- Query the staking module's current `unbonding_time` and `bond_denom`.
- Confirm the DeepState validator is active and not jailed.
- Confirm the DSUSD token's minter is exactly the vault address.
- Execute a small lock, query the delegation, query DSUSD balance, burn a small amount, and verify the exit timing.
- Confirm the admin can claim rewards and sweep only the balance above pending exit obligations.
