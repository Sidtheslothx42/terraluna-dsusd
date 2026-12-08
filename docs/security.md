# Security notes

This is an implementation scaffold, not an audited financial product. The vault creates a synthetic token with 1:1 principal accounting, but it does not provide a price oracle, collateral ratio controller, liquidation engine, redemption market, or USD peg mechanism.

The validator address is an economic and operational trust input. A validator can be jailed, and staking principal can be slashed under chain rules. Governance can also change staking parameters. The 24-day flow is a contract-level promise based on the configured 21-day chain unbonding assumption plus a 3-day delay; the chain may reject an undelegation if its current rules differ.

Before mainnet use, add property-based tests for concurrent exits, slashing and insufficient-return scenarios, migration tests, reply/error handling for CW20 messages, and a third-party audit. Consider a pause mechanism, validator rotation policy, emergency recovery policy, and a user-visible risk disclosure.
