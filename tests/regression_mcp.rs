//! Tests d'anti-régression de bout en bout sur le serveur MCP LiteMCP réel.
//!
//! Vérifie sans dépendance réseau externe :
//! 1. Verrouillage du catalogue complet (exactement 64 outils nommés + 1 ressource).
//! 2. Validation Zod stricte (`-32602` sur champs inconnus, enums invalides, hors bornes).
//! 3. Cycle de vie complet du wallet via MCP (`status`, `set_network`, `connect_readonly`,
//!    `generate_agent`, `connect_private_key`, `set_vault`, `disconnect`).
//! 4. Invariant sécurité : **aucune fuite de clé privée** dans `wallet_status`,
//!    `hyperliquid://status` ou `wallet_disconnect`.
//! 5. Séparation de privilèges : un Agent Wallet ne peut jamais exécuter `transfer_withdraw`,
//!    `transfer_usd_class`, `staking_delegate` ou `wallet_approve_agent`.
//! 6. Lecture de la ressource MCP `hyperliquid://status`.

use litemcp::prelude::*;
use litemcp_hyperliquid::client::HyperliquidClient;
use litemcp_hyperliquid::config::{AppState, Network};
use litemcp_hyperliquid::{EXPECTED_TOOL_COUNT, build_server};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::thread;

/// Clé de test publique Foundry/Anvil #0 (aucun secret réel).
const TEST_KEY_0: &str = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
const TEST_ADDR_0: &str = "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266";
const TEST_KEY_1: &str = "0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d";
const TEST_ADDR_1: &str = "0x70997970c51812dc3a010c7d01b50e0d17dc79c8";

struct TestServer {
    url: String,
    handle: ServerHandle,
    join: Option<thread::JoinHandle<std::io::Result<()>>>,
}

impl TestServer {
    fn start(legacy: bool) -> Self {
        let state = Arc::new(AppState::new(Network::Mainnet));
        let client = Arc::new(HyperliquidClient::new());
        let bound = build_server(state, client, legacy, false)
            .bind("127.0.0.1:0")
            .expect("bind ephemeral loopback port");
        let addr = bound.local_addr().expect("local_addr");
        let handle = bound.handle();
        let join = thread::spawn(move || bound.serve());
        Self {
            url: format!("http://{addr}/mcp"),
            handle,
            join: Some(join),
        }
    }

    fn client(&self) -> Client {
        Client::new(&self.url)
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.handle.shutdown();
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

const EXPECTED_TOOLS: &[&str] = &[
    // Wallet (9)
    "wallet_status",
    "wallet_set_network",
    "wallet_connect_readonly",
    "wallet_connect_private_key",
    "wallet_generate_agent",
    "wallet_approve_agent",
    "wallet_list_agents",
    "wallet_set_vault",
    "wallet_disconnect",
    // Market (10)
    "market_meta",
    "market_spot_meta",
    "market_all_mids",
    "market_l2_book",
    "market_candles",
    "market_recent_trades",
    "market_funding_history",
    "market_predicted_fundings",
    "market_perp_dexs",
    "market_resolve_asset",
    // Account (12)
    "account_summary",
    "account_positions",
    "account_open_orders",
    "account_order_status",
    "account_fills",
    "account_funding_payments",
    "account_portfolio_history",
    "account_fees",
    "account_rate_limit",
    "account_ledger_updates",
    "account_twap_history",
    "account_sub_accounts",
    // Trading (14)
    "trade_market_order",
    "trade_limit_order",
    "trade_trigger_order",
    "trade_scale_orders",
    "trade_modify_order",
    "trade_cancel_order",
    "trade_cancel_by_cloid",
    "trade_cancel_all_orders",
    "trade_schedule_cancel",
    "trade_update_leverage",
    "trade_update_isolated_margin",
    "trade_twap_order",
    "trade_twap_cancel",
    "trade_close_position",
    // Transfers & Sub-Accounts (9)
    "transfer_usd_class",
    "transfer_usd_send",
    "transfer_spot_send",
    "transfer_withdraw",
    "sub_account_create",
    "sub_account_transfer",
    "sub_account_spot_transfer",
    "account_set_abstraction",
    "builder_approve_fee",
    // DeFi & Raw (10)
    "vault_list",
    "vault_details",
    "vault_user_equities",
    "vault_transfer",
    "staking_summary",
    "staking_delegations",
    "staking_rewards",
    "staking_delegate",
    "leaderboard_get",
    "hyperliquid_raw_info",
];

#[test]
fn regression_catalog_contains_exact_64_tools_and_annotations() {
    let srv = TestServer::start(false);
    let client = srv.client();

    let discover = client.discover().expect("server/discover");
    assert_eq!(
        discover["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "hyperliquid"
    );

    let tools_res = client.list_tools().expect("tools/list");
    let tools = tools_res["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), EXPECTED_TOOL_COUNT);
    assert_eq!(EXPECTED_TOOLS.len(), EXPECTED_TOOL_COUNT);

    let actual_names: BTreeSet<&str> = tools
        .iter()
        .map(|t| t["name"].as_str().expect("tool name"))
        .collect();
    let expected_names: BTreeSet<&str> = EXPECTED_TOOLS.iter().copied().collect();
    assert_eq!(actual_names, expected_names, "tool catalog drifted!");

    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        assert!(
            !tool["description"].as_str().unwrap_or("").is_empty(),
            "tool {name} missing description"
        );
        assert_eq!(
            tool["inputSchema"]["type"], "object",
            "tool {name} inputSchema must be object"
        );
        assert!(
            tool.get("annotations").is_some(),
            "tool {name} missing annotations"
        );
    }
}

#[test]
fn regression_strict_zod_validation_rejects_bad_arguments() {
    let srv = TestServer::start(false);
    let client = srv.client();

    // 1. Invalid enum value
    let err = client
        .call_tool("wallet_set_network", json!({ "network": "devnet" }))
        .unwrap_err();
    assert!(
        format!("{err:?}").contains("-32602"),
        "expected -32602 for invalid enum, got {err:?}"
    );

    // 2. Unknown extra property on .strict() schema
    let err = client
        .call_tool("wallet_status", json!({ "unexpected_field": true }))
        .unwrap_err();
    assert!(
        format!("{err:?}").contains("-32602"),
        "expected -32602 for extra property, got {err:?}"
    );

    // 3. Missing required field
    let err = client
        .call_tool(
            "trade_limit_order",
            json!({ "coin": "BTC", "is_buy": true }),
        )
        .unwrap_err();
    assert!(
        format!("{err:?}").contains("-32602"),
        "expected -32602 for missing fields, got {err:?}"
    );

    // 4. Out-of-bounds integer (leverage > 100)
    let err = client
        .call_tool(
            "trade_update_leverage",
            json!({ "coin": "BTC", "leverage": 999 }),
        )
        .unwrap_err();
    assert!(
        format!("{err:?}").contains("-32602"),
        "expected -32602 for leverage out of bounds, got {err:?}"
    );
}

#[test]
fn regression_wallet_lifecycle_and_zero_secret_leak() {
    let srv = TestServer::start(false);
    let client = srv.client();

    // Initial state
    let payload = client.call_tool("wallet_status", json!({})).unwrap();
    assert_eq!(payload["network"], "mainnet");
    assert_eq!(payload["active_trading_signer"], "none");

    // Switch to testnet
    let payload = client
        .call_tool("wallet_set_network", json!({ "network": "testnet" }))
        .unwrap();
    assert_eq!(payload["network"], "testnet");

    // Connect read-only
    let payload = client
        .call_tool("wallet_connect_readonly", json!({ "address": TEST_ADDR_0 }))
        .unwrap();
    assert_eq!(payload["account_address"], TEST_ADDR_0);

    // Generate agent (default expose_private_key = false -> NO private_key field)
    let gen_payload = client
        .call_tool("wallet_generate_agent", json!({}))
        .unwrap();
    assert!(gen_payload.get("private_key").is_none());
    assert!(
        gen_payload["agent_address"]
            .as_str()
            .unwrap()
            .starts_with("0x")
    );

    // Connect explicit master key -> must NEVER leak in status or resource
    let r = client
        .call_tool(
            "wallet_connect_private_key",
            json!({ "private_key": TEST_KEY_0, "role": "master" }),
        )
        .unwrap();
    let serialized = serde_json::to_string(&r).unwrap();
    assert!(
        !serialized.contains(&TEST_KEY_0[2..]),
        "SECURITY REGRESSION: private key leaked in wallet_connect_private_key response!"
    );

    // Check wallet_status and MCP resource hyperliquid://status
    let status_r = client.call_tool("wallet_status", json!({})).unwrap();
    assert!(
        !serde_json::to_string(&status_r)
            .unwrap()
            .contains(&TEST_KEY_0[2..]),
        "SECURITY REGRESSION: private key leaked in wallet_status!"
    );

    let resources = client
        .call_raw("resources/list", None, json!({}))
        .expect("resources/list");
    assert_eq!(resources["resources"][0]["uri"], "hyperliquid://status");
    let read_res = client
        .call_raw(
            "resources/read",
            Some("hyperliquid://status"),
            json!({ "uri": "hyperliquid://status" }),
        )
        .expect("resources/read");
    let text = read_res["contents"][0]["text"].as_str().unwrap();
    assert!(
        !text.contains(&TEST_KEY_0[2..]),
        "SECURITY REGRESSION: private key leaked in hyperliquid://status resource!"
    );
    let parsed_res: Value = serde_json::from_str(text).unwrap();
    assert_eq!(parsed_res["has_master_key"], true);
    assert_eq!(parsed_res["has_agent_key"], true);

    // Set & clear vault
    let payload = client
        .call_tool("wallet_set_vault", json!({ "vault_address": TEST_ADDR_1 }))
        .unwrap();
    assert_eq!(payload["vault_address"], TEST_ADDR_1);

    // Disconnect wipes all state
    let disc = client.call_tool("wallet_disconnect", json!({})).unwrap();
    assert_eq!(disc["has_master_key"], false);
    assert_eq!(disc["has_agent_key"], false);
    assert!(disc["account_address"].is_null());
}

#[test]
fn regression_agent_wallet_cannot_execute_master_only_actions() {
    let srv = TestServer::start(false);
    let client = srv.client();

    // Load ONLY an Agent Wallet (no Master key)
    client
        .call_tool(
            "wallet_connect_private_key",
            json!({
                "private_key": TEST_KEY_1,
                "role": "agent",
                "account_address": TEST_ADDR_0
            }),
        )
        .unwrap();

    // Sensitive actions MUST fail with structured invalid_input ToolError
    let forbidden_calls: &[(&str, Value)] = &[
        (
            "transfer_withdraw",
            json!({ "destination": TEST_ADDR_1, "amount": "10" }),
        ),
        (
            "transfer_usd_class",
            json!({ "amount": "10", "to_perp": true }),
        ),
        (
            "staking_delegate",
            json!({ "validator": TEST_ADDR_1, "amount_hype": 1.0 }),
        ),
        (
            "wallet_approve_agent",
            json!({ "agent_address": TEST_ADDR_1 }),
        ),
    ];

    for (tool, args) in forbidden_calls {
        let err = client.call_tool(tool, args.clone()).unwrap_err();
        match err {
            ClientError::ToolError { payload, .. } => {
                assert_eq!(
                    payload["error"]["code"], "invalid_input",
                    "{tool} should return invalid_input structured error, got {payload}"
                );
            }
            other => panic!("SECURITY REGRESSION: {tool} expected ToolError, got {other:?}"),
        }
    }
}

#[test]
fn regression_audit_edge_cases_rejected_locally() {
    let srv = TestServer::start(false);
    let client = srv.client();

    // 1. Scientific notation in decimal inputs must fail locally as invalid_input (never HTTP 422)
    let err = client
        .call_tool(
            "trade_limit_order",
            json!({
                "coin": "BTC",
                "is_buy": true,
                "price": "1e5",
                "size": "0.01"
            }),
        )
        .unwrap_err();
    match err {
        ClientError::ToolError { payload, .. } => {
            assert_eq!(payload["error"]["code"], "invalid_input");
        }
        other => panic!("expected ToolError::invalid_input for 1e5, got {other:?}"),
    }

    // 2. Explicit invalid `user` address in vault_details must fail as invalid_input
    let err = client
        .call_tool(
            "vault_details",
            json!({
                "vault_address": TEST_ADDR_0,
                "user": "0xzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"
            }),
        )
        .unwrap_err();
    match err {
        ClientError::ToolError { payload, .. } => {
            assert_eq!(payload["error"]["code"], "invalid_input");
        }
        other => panic!("expected ToolError::invalid_input for bad user, got {other:?}"),
    }
}
