use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::{Item, Map};

#[cw_serde]
pub struct Config {
    pub admin: Addr,
    pub validator: String,
    pub native_denom: String,
    pub dsusd_token: Addr,
    pub batch_delay_seconds: u64,
    pub protocol_fee_bps: u64,
}

#[cw_serde]
pub struct Position {
    pub locked_principal: Uint128,
}

#[cw_serde]
pub struct Exit {
    pub owner: Addr,
    pub amount: Uint128,
    pub undelegated_at: u64,
    pub ready_at: u64,
    pub claimed: bool,
}

pub const CONFIG: Item<Config> = Item::new("config");
pub const TOTAL_LOCKED: Item<Uint128> = Item::new("total_locked");
pub const NEXT_EXIT_ID: Item<u64> = Item::new("next_exit_id");
pub const POSITIONS: Map<&Addr, Position> = Map::new("positions");
pub const EXITS: Map<u64, Exit> = Map::new("exits");
