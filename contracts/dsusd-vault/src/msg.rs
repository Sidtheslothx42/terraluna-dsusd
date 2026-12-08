use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::Uint128;

#[cw_serde]
pub struct InstantiateMsg {
    pub admin: String,
    pub validator: String,
    pub native_denom: String,
    pub dsusd_token: String,
    /// Additional delay after the chain's unbonding period, in seconds. Defaults to 259200 (3 days).
    pub batch_delay_seconds: Option<u64>,
    /// Protocol fee in basis points charged on each lock. Defaults to 10 (0.1%).
    pub protocol_fee_bps: Option<u64>,
}

#[cw_serde]
pub enum ExecuteMsg {
    /// Lock native LUNA, delegate it, and mint the same amount of DSUSD to the sender.
    Lock {},
    /// CW20 receive hook. The DSUSD amount in the Receive message is burned and queued for exit.
    Receive(cw20::Cw20ReceiveMsg),
    /// Request a native reward withdrawal from the configured validator.
    ClaimRewards {},
    /// Transfer liquid native rewards to the admin without touching principal reserved for exits.
    SweepRewards {},
    /// Pay a matured exit after the 21-day unbonding plus the configured batch delay.
    ClaimExit { exit_id: u64 },
    /// Update operational settings. Admin only.
    UpdateConfig {
        validator: Option<String>,
        batch_delay_seconds: Option<u64>,
        protocol_fee_bps: Option<u64>,
    },
}

#[cw_serde]
pub enum Cw20HookMsg {
    BurnForUnlock {},
}

#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    #[returns(ConfigResponse)]
    Config {},
    #[returns(PositionResponse)]
    Position { address: String },
    #[returns(ExitResponse)]
    Exit { exit_id: u64 },
    #[returns(ListExitsResponse)]
    ListExits {
        start_after: Option<u64>,
        limit: Option<u32>,
    },
    #[returns(VaultResponse)]
    Vault {},
}

#[cw_serde]
pub struct ConfigResponse {
    pub admin: String,
    pub validator: String,
    pub native_denom: String,
    pub dsusd_token: String,
    pub batch_delay_seconds: u64,
    pub protocol_fee_bps: u64,
}

#[cw_serde]
pub struct PositionResponse {
    pub address: String,
    pub locked_principal: Uint128,
}

#[cw_serde]
pub struct ExitResponse {
    pub exit_id: u64,
    pub owner: String,
    pub amount: Uint128,
    pub undelegated_at: u64,
    pub ready_at: u64,
    pub claimed: bool,
}

#[cw_serde]
pub struct ListExitsResponse {
    pub exits: Vec<ExitResponse>,
}

#[cw_serde]
pub struct VaultResponse {
    pub total_locked_principal: Uint128,
    pub total_pending_exits: Uint128,
    pub next_exit_id: u64,
}
