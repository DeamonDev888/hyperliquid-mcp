//! Outils MCP DeFi : Coffres (Vaults), Staking HYPE, Leaderboard et requête brute `/info`.

use crate::client::HyperliquidClient;
use crate::config::AppState;
use crate::signing::{
    USER_SIGNED_CHAIN_ID_HEX, format_address, parse_address, sign_token_delegate,
};
use crate::wire::VaultTransferAction;
use litemcp::prelude::*;
use serde_json::{Value, json};
use std::sync::Arc;

pub fn register(
    builder: ServerBuilder,
    state: Arc<AppState>,
    client: Arc<HyperliquidClient>,
) -> ServerBuilder {
    let s1 = state.clone();
    let c1 = client.clone();
    let s2 = state.clone();
    let c2 = client.clone();
    let s3 = state.clone();
    let c3 = client.clone();
    let s4 = state.clone();
    let c4 = client.clone();
    let s5 = state.clone();
    let c5 = client.clone();
    let s6 = state.clone();
    let c6 = client.clone();
    let s7 = state.clone();
    let c7 = client.clone();
    let s8 = state.clone();
    let c8 = client.clone();
    let s9 = state.clone();
    let c9 = client.clone();
    let s10 = state;
    let c10 = client;

    builder
        .tool_typed(
            "vault_list",
            "Liste les coffres (Vaults) Hyperliquid depuis stats-data (avec limite optionnelle pour éviter une réponse trop volumineuse).",
            zod::object()
                .opt("limit", zod::integer().min(1).max(200))
                .opt("search", zod::string().max(64))
                .strict(),
            move |args| {
                let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(25) as usize;
                let search = args
                    .get("search")
                    .and_then(Value::as_str)
                    .map(str::to_ascii_lowercase);
                let raw = c1.stats_get(s1.network(), "vaults")?;
                let Some(arr) = raw.as_array() else {
                    return Ok(raw);
                };
                let filtered: Vec<Value> = arr
                    .iter()
                    .filter(|v| {
                        let Some(ref q) = search else {
                            return true;
                        };
                        let name = v["summary"]["name"]
                            .as_str()
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        let addr = v["summary"]["vaultAddress"]
                            .as_str()
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        name.contains(q) || addr.contains(q)
                    })
                    .take(limit)
                    .cloned()
                    .collect();
                Ok(json!({
                    "total_vaults": arr.len(),
                    "returned": filtered.len(),
                    "vaults": filtered
                }))
            },
        )
        .annotate(
            "vault_list",
            ToolAnnotations::new().title("Lister les Vaults").read_only(true),
        )
        .tool_typed(
            "vault_details",
            "Récupère les détails complets d'un coffre (Vault) : APR, TVL, followers, leader et position utilisateur éventuelle.",
            zod::object()
                .field("vault_address", zod::string().min(40).max(44))
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let vault = format_address(
                    &parse_address(args["vault_address"].as_str().unwrap_or(""))
                        .map_err(ToolError::invalid_input)?,
                );
                let mut req = json!({ "type": "vaultDetails", "vaultAddress": vault });
                match args.get("user").and_then(Value::as_str) {
                    Some(explicit_user) => {
                        let user = s2
                            .resolve_user_address(Some(explicit_user))
                            .map_err(ToolError::invalid_input)?;
                        req["user"] = Value::String(user);
                    }
                    None => {
                        if let Ok(user) = s2.resolve_user_address(None) {
                            req["user"] = Value::String(user);
                        }
                    }
                }
                c2.info(s2.network(), req)
            },
        )
        .annotate(
            "vault_details",
            ToolAnnotations::new().title("Détails d'un Vault").read_only(true),
        )
        .tool_typed(
            "vault_user_equities",
            "Liste tous les dépôts et équités d'un utilisateur dans les Vaults Hyperliquid.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s3
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c3.info(
                    s3.network(),
                    json!({ "type": "userVaultEquities", "user": user }),
                )
            },
        )
        .annotate(
            "vault_user_equities",
            ToolAnnotations::new().title("Mes dépôts Vaults").read_only(true),
        )
        .tool_typed(
            "vault_transfer",
            "Dépose (is_deposit=true) ou retire (is_deposit=false) de l'USDC dans un Vault Hyperliquid. Exige le Master Wallet.",
            zod::object()
                .field("vault_address", zod::string().min(40).max(44))
                .field("is_deposit", zod::boolean())
                .field("amount_usd", zod::number().min(0.01))
                .strict(),
            move |args| {
                let vault_bytes = parse_address(args["vault_address"].as_str().unwrap_or(""))
                    .map_err(ToolError::invalid_input)?;
                let is_deposit = args["is_deposit"].as_bool().unwrap_or(true);
                let usd = (args["amount_usd"].as_f64().unwrap_or(0.0) * 1_000_000.0).round() as u64;
                let action = VaultTransferAction {
                    kind: "vaultTransfer",
                    vault_address: format_address(&vault_bytes),
                    is_deposit,
                    usd,
                };
                c4.send_l1_action_as_master(&s4, &action, None)
            },
        )
        .annotate(
            "vault_transfer",
            ToolAnnotations::new().title("Dépôt / Retrait Vault").destructive(true),
        )
        .tool_typed(
            "staking_summary",
            "Récupère le résumé de staking HYPE (delegatorSummary) : montant délégué, en cours de retrait, récompenses.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s5
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c5.info(
                    s5.network(),
                    json!({ "type": "delegatorSummary", "user": user }),
                )
            },
        )
        .annotate(
            "staking_summary",
            ToolAnnotations::new().title("Résumé Staking HYPE").read_only(true),
        )
        .tool_typed(
            "staking_delegations",
            "Liste les délégations HYPE actives par validateur pour un utilisateur.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s6
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c6.info(s6.network(), json!({ "type": "delegations", "user": user }))
            },
        )
        .annotate(
            "staking_delegations",
            ToolAnnotations::new().title("Délégations Staking").read_only(true),
        )
        .tool_typed(
            "staking_rewards",
            "Récupère l'historique des récompenses de staking HYPE (delegatorRewards).",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s7
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c7.info(
                    s7.network(),
                    json!({ "type": "delegatorRewards", "user": user }),
                )
            },
        )
        .annotate(
            "staking_rewards",
            ToolAnnotations::new().title("Récompenses Staking").read_only(true),
        )
        .tool_typed(
            "staking_delegate",
            "Délègue (is_undelegate=false) ou retire (is_undelegate=true) des tokens HYPE auprès d'un validateur (amount_hype converti en 1e8 wei). Exige Master Wallet.",
            zod::object()
                .field("validator", zod::string().min(40).max(44))
                .field("amount_hype", zod::number().min(0.0001))
                .opt("is_undelegate", zod::boolean())
                .strict(),
            move |args| {
                let validator_bytes = parse_address(args["validator"].as_str().unwrap_or(""))
                    .map_err(ToolError::invalid_input)?;
                let amount_hype = args["amount_hype"].as_f64().unwrap_or(0.0);
                // HYPE staking wei = 1e8 unités par HYPE.
                let wei = (amount_hype * 100_000_000.0).round() as u64;
                let is_undelegate = args
                    .get("is_undelegate")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let master = s8.master_signer().map_err(ToolError::invalid_input)?;
                let net = s8.network();
                let nonce = s8.next_nonce();
                let sig = sign_token_delegate(
                    &master,
                    net.is_mainnet(),
                    &validator_bytes,
                    wei,
                    is_undelegate,
                    nonce,
                )
                .map_err(ToolError::internal)?;
                let action = json!({
                    "type": "tokenDelegate",
                    "hyperliquidChain": net.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "validator": format_address(&validator_bytes),
                    "wei": wei,
                    "isUndelegate": is_undelegate,
                    "nonce": nonce
                });
                c8.send_user_signed(net, action, nonce, sig)
            },
        )
        .annotate(
            "staking_delegate",
            ToolAnnotations::new().title("Déléguer / Undéléguer HYPE").destructive(true),
        )
        .tool_typed(
            "leaderboard_get",
            "Récupère le classement des meilleurs traders Hyperliquid depuis stats-data (top N).",
            zod::object()
                .opt("limit", zod::integer().min(1).max(100))
                .strict(),
            move |args| {
                let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20) as usize;
                let raw = c9.stats_get(s9.network(), "leaderboard")?;
                if let Some(rows) = raw["leaderboardRows"].as_array() {
                    let top: Vec<Value> = rows.iter().take(limit).cloned().collect();
                    return Ok(json!({
                        "total_rows": rows.len(),
                        "returned": top.len(),
                        "leaderboardRows": top
                    }));
                }
                Ok(raw)
            },
        )
        .annotate(
            "leaderboard_get",
            ToolAnnotations::new().title("Leaderboard Hyperliquid").read_only(true),
        )
        .tool_typed(
            "hyperliquid_raw_info",
            "Exécute n'importe quelle requête brute sur POST /info (utile pour tout nouvel endpoint Hyperliquid non encore wrappé).",
            zod::object()
                .field("payload", zod::object())
                .strict(),
            move |args| {
                let payload = args["payload"].clone();
                c10.info(s10.network(), payload)
            },
        )
        .annotate(
            "hyperliquid_raw_info",
            ToolAnnotations::new().title("Requête brute /info").read_only(true),
        )
}
