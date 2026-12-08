use cosmwasm_std::{
    coin, entry_point, to_json_binary, Addr, BankMsg, Coin, CosmosMsg, Deps, DepsMut, Env,
    MessageInfo, QueryResponse, Response, StakingMsg, Uint128, WasmMsg,
};
use cw20::{Cw20ExecuteMsg, Cw20ReceiveMsg};
use cw_storage_plus::Bound;

use crate::{error::ContractError, msg::*, state::*};

const DEFAULT_BATCH_DELAY: u64 = 3 * 24 * 60 * 60;
const DEFAULT_PROTOCOL_FEE_BPS: u64 = 10;
const MAX_PROTOCOL_FEE_BPS: u64 = 10_000;

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let admin = deps.api.addr_validate(&msg.admin)?;
    let dsusd_token = deps.api.addr_validate(&msg.dsusd_token)?;
    if msg.batch_delay_seconds == Some(0) {
        return Err(ContractError::ZeroAmount);
    }
    let protocol_fee_bps = msg.protocol_fee_bps.unwrap_or(DEFAULT_PROTOCOL_FEE_BPS);
    if protocol_fee_bps > MAX_PROTOCOL_FEE_BPS {
        return Err(ContractError::InvalidFunds);
    }
    CONFIG.save(
        deps.storage,
        &Config {
            admin,
            validator: msg.validator.clone(),
            native_denom: msg.native_denom.clone(),
            dsusd_token,
            batch_delay_seconds: msg.batch_delay_seconds.unwrap_or(DEFAULT_BATCH_DELAY),
            protocol_fee_bps,
        },
    )?;
    TOTAL_LOCKED.save(deps.storage, &Uint128::zero())?;
    NEXT_EXIT_ID.save(deps.storage, &1)?;
    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("validator", msg.validator)
        .add_attribute("native_denom", msg.native_denom))
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::Lock {} => lock(deps, info),
        ExecuteMsg::Receive(receive) => receive_dsusd(deps, env, info.sender, receive),
        ExecuteMsg::ClaimRewards {} => claim_rewards(deps, info),
        ExecuteMsg::SweepRewards {} => sweep_rewards(deps, env, info),
        ExecuteMsg::ClaimExit { exit_id } => claim_exit(deps, env, info, exit_id),
        ExecuteMsg::UpdateConfig {
            validator,
            batch_delay_seconds,
            protocol_fee_bps,
        } => update_config(deps, info, validator, batch_delay_seconds, protocol_fee_bps),
    }
}

fn lock(deps: DepsMut, info: MessageInfo) -> Result<Response, ContractError> {
    let cfg = CONFIG.load(deps.storage)?;
    if info.funds.len() != 1 {
        return Err(ContractError::InvalidFunds);
    }
    let funds = &info.funds[0];
    if funds.denom != cfg.native_denom {
        return Err(ContractError::WrongDenom);
    }
    if funds.amount.is_zero() {
        return Err(ContractError::ZeroAmount);
    }
    let gross_amount = funds.amount;
    let fee = gross_amount.multiply_ratio(cfg.protocol_fee_bps, 10_000u128);
    let amount = gross_amount
        .checked_sub(fee)
        .map_err(|_| ContractError::ZeroAmount)?;
    if amount.is_zero() {
        return Err(ContractError::ZeroAmount);
    }
    let mut position = POSITIONS
        .may_load(deps.storage, &info.sender)?
        .unwrap_or(Position {
            locked_principal: Uint128::zero(),
        });
    position.locked_principal += amount;
    POSITIONS.save(deps.storage, &info.sender, &position)?;
    TOTAL_LOCKED.update(deps.storage, |x| -> Result<_, ContractError> {
        Ok(x + amount)
    })?;
    let mint = CosmosMsg::Wasm(WasmMsg::Execute {
        contract_addr: cfg.dsusd_token.to_string(),
        msg: to_json_binary(&Cw20ExecuteMsg::Mint {
            recipient: info.sender.to_string(),
            amount,
        })?,
        funds: vec![],
    });
    let delegate = CosmosMsg::Staking(StakingMsg::Delegate {
        validator: cfg.validator.clone(),
        amount: Coin {
            denom: cfg.native_denom.clone(),
            amount,
        },
    });
    let mut response = Response::new().add_messages([delegate, mint]);
    if !fee.is_zero() {
        response = response.add_message(BankMsg::Send {
            to_address: cfg.admin.to_string(),
            amount: vec![coin(fee.u128(), cfg.native_denom.clone())],
        });
    }
    Ok(response.add_attributes([
        ("action", "lock"),
        ("owner", info.sender.as_str()),
        ("gross_amount", &gross_amount.to_string()),
        ("amount", &amount.to_string()),
        ("protocol_fee", &fee.to_string()),
        ("protocol_fee_bps", &cfg.protocol_fee_bps.to_string()),
    ]))
}

fn receive_dsusd(
    deps: DepsMut,
    env: Env,
    token_sender: Addr,
    receive: Cw20ReceiveMsg,
) -> Result<Response, ContractError> {
    let cfg = CONFIG.load(deps.storage)?;
    if token_sender != cfg.dsusd_token {
        return Err(ContractError::InvalidToken);
    }
    let hook: Cw20HookMsg = cosmwasm_std::from_json(receive.msg)?;
    let owner = deps.api.addr_validate(&receive.sender)?;
    match hook {
        Cw20HookMsg::BurnForUnlock {} => begin_exit(deps, env, owner, receive.amount),
    }
}

fn begin_exit(
    deps: DepsMut,
    env: Env,
    owner: Addr,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::ZeroAmount);
    }
    let cfg = CONFIG.load(deps.storage)?;
    let mut position = POSITIONS
        .may_load(deps.storage, &owner)?
        .unwrap_or(Position {
            locked_principal: Uint128::zero(),
        });
    if position.locked_principal < amount {
        return Err(ContractError::InsufficientRewards);
    }
    position.locked_principal -= amount;
    POSITIONS.save(deps.storage, &owner, &position)?;
    TOTAL_LOCKED.update(deps.storage, |x| -> Result<_, ContractError> {
        Ok(x - amount)
    })?;
    let exit_id = NEXT_EXIT_ID.load(deps.storage)?;
    NEXT_EXIT_ID.save(deps.storage, &(exit_id + 1))?;
    EXITS.save(
        deps.storage,
        exit_id,
        &Exit {
            owner: owner.clone(),
            amount,
            undelegated_at: env.block.time.seconds(),
            ready_at: env.block.time.seconds() + 21 * 24 * 60 * 60 + cfg.batch_delay_seconds,
            claimed: false,
        },
    )?;
    let burn = CosmosMsg::Wasm(WasmMsg::Execute {
        contract_addr: cfg.dsusd_token.to_string(),
        msg: to_json_binary(&Cw20ExecuteMsg::Burn { amount })?,
        funds: vec![],
    });
    let undelegate = CosmosMsg::Staking(StakingMsg::Undelegate {
        validator: cfg.validator,
        amount: coin(amount.u128(), cfg.native_denom),
    });
    Ok(Response::new()
        .add_messages([burn, undelegate])
        .add_attributes([
            ("action", "begin_exit"),
            ("exit_id", &exit_id.to_string()),
            ("owner", owner.as_str()),
            ("amount", &amount.to_string()),
            (
                "ready_at",
                &(env.block.time.seconds()
                    + 21 * 24 * 60 * 60
                    + CONFIG.load(deps.storage)?.batch_delay_seconds)
                    .to_string(),
            ),
        ]))
}

fn claim_rewards(deps: DepsMut, info: MessageInfo) -> Result<Response, ContractError> {
    let cfg = CONFIG.load(deps.storage)?;
    if info.sender != cfg.admin {
        return Err(ContractError::Unauthorized);
    }
    let msg = CosmosMsg::Distribution(cosmwasm_std::DistributionMsg::WithdrawDelegatorReward {
        validator: cfg.validator,
    });
    Ok(Response::new()
        .add_message(msg)
        .add_attribute("action", "claim_rewards")
        .add_attribute("admin", info.sender))
}

fn sweep_rewards(deps: DepsMut, env: Env, info: MessageInfo) -> Result<Response, ContractError> {
    let cfg = CONFIG.load(deps.storage)?;
    if info.sender != cfg.admin {
        return Err(ContractError::Unauthorized);
    }
    let balance = deps
        .querier
        .query_balance(env.contract.address, &cfg.native_denom)?
        .amount;
    let pending = EXITS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .try_fold(
            Uint128::zero(),
            |acc, item| -> Result<Uint128, ContractError> {
                let (_, exit) = item?;
                Ok(if exit.claimed { acc } else { acc + exit.amount })
            },
        )?;
    if balance <= pending {
        return Err(ContractError::InsufficientRewards);
    }
    let reward = balance - pending;
    Ok(Response::new()
        .add_message(BankMsg::Send {
            to_address: cfg.admin.to_string(),
            amount: vec![coin(reward.u128(), cfg.native_denom)],
        })
        .add_attributes([("action", "sweep_rewards"), ("amount", &reward.to_string())]))
}

fn claim_exit(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    exit_id: u64,
) -> Result<Response, ContractError> {
    let cfg = CONFIG.load(deps.storage)?;
    let mut exit = EXITS
        .may_load(deps.storage, exit_id)?
        .ok_or(ContractError::ExitNotFound)?;
    if exit.owner != info.sender {
        return Err(ContractError::Unauthorized);
    }
    if exit.claimed {
        return Err(ContractError::AlreadyClaimed);
    }
    if env.block.time.seconds() < exit.ready_at {
        return Err(ContractError::ExitNotReady);
    }
    let balance = deps
        .querier
        .query_balance(env.contract.address, &cfg.native_denom)?
        .amount;
    let pending_other = EXITS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .try_fold(
            Uint128::zero(),
            |acc, item| -> Result<Uint128, ContractError> {
                let (id, item) = item?;
                Ok(if id != exit_id && !item.claimed {
                    acc + item.amount
                } else {
                    acc
                })
            },
        )?;
    if balance < pending_other + exit.amount {
        return Err(ContractError::InsufficientRewards);
    }
    exit.claimed = true;
    EXITS.save(deps.storage, exit_id, &exit)?;
    Ok(Response::new()
        .add_message(BankMsg::Send {
            to_address: exit.owner.to_string(),
            amount: vec![coin(exit.amount.u128(), cfg.native_denom)],
        })
        .add_attributes([
            ("action", "claim_exit"),
            ("exit_id", &exit_id.to_string()),
            ("amount", &exit.amount.to_string()),
        ]))
}

fn update_config(
    deps: DepsMut,
    info: MessageInfo,
    validator: Option<String>,
    batch_delay_seconds: Option<u64>,
    protocol_fee_bps: Option<u64>,
) -> Result<Response, ContractError> {
    CONFIG.update(deps.storage, |mut cfg| -> Result<_, ContractError> {
        if info.sender != cfg.admin {
            return Err(ContractError::Unauthorized);
        }
        if let Some(v) = validator {
            cfg.validator = v;
        }
        if let Some(d) = batch_delay_seconds {
            if d == 0 {
                return Err(ContractError::ZeroAmount);
            }
            cfg.batch_delay_seconds = d;
        }
        if let Some(fee) = protocol_fee_bps {
            if fee > MAX_PROTOCOL_FEE_BPS {
                return Err(ContractError::InvalidFunds);
            }
            cfg.protocol_fee_bps = fee;
        }
        Ok(cfg)
    })?;
    Ok(Response::new().add_attribute("action", "update_config"))
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> Result<QueryResponse, ContractError> {
    match msg {
        QueryMsg::Config {} => Ok(to_json_binary(&config_response(deps)?)?),
        QueryMsg::Position { address } => Ok(to_json_binary(&position_response(deps, address)?)?),
        QueryMsg::Exit { exit_id } => Ok(to_json_binary(&exit_response(deps, exit_id)?)?),
        QueryMsg::ListExits { start_after, limit } => {
            Ok(to_json_binary(&list_exits(deps, start_after, limit)?)?)
        }
        QueryMsg::Vault {} => Ok(to_json_binary(&vault_response(deps)?)?),
    }
}

fn config_response(deps: Deps) -> Result<ConfigResponse, ContractError> {
    let c = CONFIG.load(deps.storage)?;
    Ok(ConfigResponse {
        admin: c.admin.to_string(),
        validator: c.validator,
        native_denom: c.native_denom,
        dsusd_token: c.dsusd_token.to_string(),
        batch_delay_seconds: c.batch_delay_seconds,
        protocol_fee_bps: c.protocol_fee_bps,
    })
}
fn position_response(deps: Deps, address: String) -> Result<PositionResponse, ContractError> {
    let a = deps.api.addr_validate(&address)?;
    let p = POSITIONS.may_load(deps.storage, &a)?.unwrap_or(Position {
        locked_principal: Uint128::zero(),
    });
    Ok(PositionResponse {
        address,
        locked_principal: p.locked_principal,
    })
}
fn exit_response(deps: Deps, id: u64) -> Result<ExitResponse, ContractError> {
    let e = EXITS
        .may_load(deps.storage, id)?
        .ok_or(ContractError::ExitNotFound)?;
    Ok(ExitResponse {
        exit_id: id,
        owner: e.owner.to_string(),
        amount: e.amount,
        undelegated_at: e.undelegated_at,
        ready_at: e.ready_at,
        claimed: e.claimed,
    })
}
fn list_exits(
    deps: Deps,
    start_after: Option<u64>,
    limit: Option<u32>,
) -> Result<ListExitsResponse, ContractError> {
    let start = start_after.map(Bound::exclusive);
    let take = limit.unwrap_or(30).min(100) as usize;
    let exits = EXITS
        .range(deps.storage, start, None, cosmwasm_std::Order::Ascending)
        .take(take)
        .map(|r| {
            let (id, e) = r?;
            Ok(ExitResponse {
                exit_id: id,
                owner: e.owner.to_string(),
                amount: e.amount,
                undelegated_at: e.undelegated_at,
                ready_at: e.ready_at,
                claimed: e.claimed,
            })
        })
        .collect::<Result<Vec<_>, ContractError>>()?;
    Ok(ListExitsResponse { exits })
}
fn vault_response(deps: Deps) -> Result<VaultResponse, ContractError> {
    Ok(VaultResponse {
        total_locked_principal: TOTAL_LOCKED.load(deps.storage)?,
        total_pending_exits: EXITS
            .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
            .try_fold(Uint128::zero(), |acc, item| -> Result<_, ContractError> {
                let (_, e) = item?;
                Ok(if e.claimed { acc } else { acc + e.amount })
            })?,
        next_exit_id: NEXT_EXIT_ID.load(deps.storage)?,
    })
}
