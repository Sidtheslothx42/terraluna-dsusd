use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("std error: {0}")]
    Std(#[from] StdError),
    #[error("unauthorized")]
    Unauthorized,
    #[error("expected exactly one native coin")]
    InvalidFunds,
    #[error("wrong native denomination")]
    WrongDenom,
    #[error("amount must be greater than zero")]
    ZeroAmount,
    #[error("only the configured DSUSD token may call Receive")]
    InvalidToken,
    #[error("unsupported CW20 hook")]
    UnsupportedHook,
    #[error("exit not found")]
    ExitNotFound,
    #[error("exit is not ready")]
    ExitNotReady,
    #[error("exit already claimed")]
    AlreadyClaimed,
    #[error("insufficient liquid rewards")]
    InsufficientRewards,
}
