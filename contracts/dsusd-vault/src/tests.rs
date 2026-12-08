use crate::{
    contract::{execute, instantiate, query},
    error::ContractError,
    msg::{ExecuteMsg, InstantiateMsg, QueryMsg, VaultResponse},
};
use cosmwasm_std::{
    coin, from_json,
    testing::{message_info, mock_dependencies, mock_env},
    Addr,
};

#[test]
fn instantiate_sets_config_and_empty_vault() {
    let mut deps = mock_dependencies();
    let admin = deps.api.addr_make("admin");
    let token = deps.api.addr_make("token");
    instantiate(
        deps.as_mut(),
        mock_env(),
        message_info(&Addr::unchecked("creator"), &[]),
        InstantiateMsg {
            admin: admin.to_string(),
            validator: "terravaloper1validator".into(),
            native_denom: "uluna".into(),
            dsusd_token: token.to_string(),
            batch_delay_seconds: None,
        },
    )
    .unwrap();
    let response: VaultResponse =
        from_json(query(deps.as_ref(), mock_env(), QueryMsg::Vault {}).unwrap()).unwrap();
    assert_eq!(response.total_locked_principal.u128(), 0);
    assert_eq!(response.next_exit_id, 1);
}

#[test]
fn lock_rejects_wrong_denom() {
    let mut deps = mock_dependencies();
    let admin = deps.api.addr_make("admin");
    let token = deps.api.addr_make("token");
    instantiate(
        deps.as_mut(),
        mock_env(),
        message_info(&Addr::unchecked("creator"), &[]),
        InstantiateMsg {
            admin: admin.to_string(),
            validator: "terravaloper1validator".into(),
            native_denom: "uluna".into(),
            dsusd_token: token.to_string(),
            batch_delay_seconds: Some(259200),
        },
    )
    .unwrap();
    let err = execute(
        deps.as_mut(),
        mock_env(),
        message_info(&Addr::unchecked("user"), &[coin(5, "uusd")]),
        ExecuteMsg::Lock {},
    )
    .unwrap_err();
    assert_eq!(err, ContractError::WrongDenom);
}
