# Terra DSUSD Vault

A CosmWasm vault for Terra that locks native LUNA (`uluna`) into a configured validator and mints/burns a synthetic CW20 token, DSUSD, on a 1:1 principal basis.

## User flow

1. A user calls `Lock` with native `uluna`.
2. The vault charges a default protocol fee of **0.1%** (10 basis points) in native LUNA to the admin wallet, delegates the net amount to the configured DeepState validator, and mints DSUSD equal to that net locked principal.
3. The user sends DSUSD to the vault with the `burn_for_unlock` CW20 hook. The vault burns the DSUSD and starts an undelegation for the same principal amount.
4. Terra's staking module releases the undelegated LUNA after its chain-level unbonding period, currently 21 days on the documented Terra configuration. The vault adds a configurable 3-day batch delay, so the default user-facing exit is 24 days.
5. After `ready_at`, the user calls `ClaimExit` to receive the returned native LUNA.

The DSUSD supply is not capped by this contract. Its practical supply is limited only by the amount of native principal successfully locked and by the configured DSUSD CW20 token's minter permissions. The vault must be configured as the DSUSD minter.

The protocol fee is stored as basis points in contract configuration. Only the admin can change it through `UpdateConfig`; it is bounded between 0% and 100%. The fee is charged at lock time, and the lock event records the gross amount, net amount, fee amount, and active fee rate.

## Admin and rewards

The vault contract address is the staking delegator. Only the configured admin can call `ClaimRewards`, which withdraws validator rewards to the vault, and `SweepRewards`, which transfers liquid native balance above all unclaimed exit obligations to the admin. This separation prevents reward sweeping from consuming user principal reserved for exits.

The repository does not store a private key or mnemonic. Create the operational admin wallet outside the repository, fund it for gas, and set its public address in the deployment environment. The `scripts/create-admin-wallet.sh` helper uses the Terra CLI's local keyring and never prints the mnemonic by default.

## Repository layout

- `contracts/dsusd-vault`: CosmWasm Rust vault contract.
- `frontend/src/keplr.ts`: Keplr chain suggestion, connection, lock, and unlock helpers.
- `scripts`: local wallet and optimized Wasm build helpers.
- `docs`: deployment runbook and security notes.

## Build and test

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

For a release Wasm artifact, install `cosmwasm/wasmvm`'s recommended optimizer or use the included Docker command in `scripts/optimize.sh`.

## Important deployment assumptions

- The exact Terra network must be selected before deployment. Current Terra mainnet and Terra Classic use different chain IDs, endpoints, governance, and native denominations in practice; do not deploy with placeholder configuration.
- `validator` must be the full `terravaloper...` address of DeepState on the selected network.
- `dsusd_token` must be a CW20 token whose minter is this vault contract. The vault cannot mint an arbitrary existing token without that permission.
- The contract intentionally uses the chain's staking module. It is not a liquid-staking derivative and does not guarantee a USD peg for DSUSD.
- Slashing, validator jailing, governance changes, fees, and chain parameter changes can reduce or delay recoverable principal. Mainnet deployment requires an independent audit and an operational incident plan.

## Sources

- Terra staking module: https://docs.terra.money/develop/module-specifications/spec-staking/
- CosmWasm staking messages: https://docs.rs/cosmwasm-std/latest/cosmwasm_std/enum.StakingMsg.html
- Keplr chain suggestion: https://docs.keplr.app/api/guide/suggest-chain
