//! Outils MCP de consultation du compte, portefeuille, Compte Unifié, positions et historiques.

use crate::client::HyperliquidClient;
use crate::config::AppState;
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
    let s10 = state.clone();
    let c10 = client.clone();
    let s11 = state.clone();
    let c11 = client.clone();
    let s12 = state;
    let c12 = client;

    builder
        .tool_typed(
            "account_summary",
            "Vue complète du compte : détecte automatiquement le mode (Unified Account / Portfolio Margin / Manual via userAbstraction), retourne l'état Perps (clearinghouseState) ET l'état Spot (spotClearinghouseState) indispensable en mode Compte Unifié.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .opt("dex", zod::string().max(32))
                .strict(),
            move |args| {
                let user = s1
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                let net = s1.network();
                let mut perp_req = json!({ "type": "clearinghouseState", "user": user });
                if let Some(dex) = args.get("dex").and_then(Value::as_str) {
                    if !dex.is_empty() {
                        perp_req["dex"] = Value::String(dex.to_string());
                    }
                }
                let abstraction = c1
                    .info(net, json!({ "type": "userAbstraction", "user": user }))
                    .unwrap_or(Value::Null);
                let perps = c1.info(net, perp_req)?;
                let spot = c1.info(
                    net,
                    json!({ "type": "spotClearinghouseState", "user": user }),
                )?;
                Ok(json!({
                    "user": user,
                    "network": net,
                    "account_mode": abstraction,
                    "perps": perps,
                    "spot": spot
                }))
            },
        )
        .annotate(
            "account_summary",
            ToolAnnotations::new().title("Résumé compte (Unifié + Perps + Spot)").read_only(true),
        )
        .tool_typed(
            "account_positions",
            "Liste les positions perpétuelles ouvertes du compte (filtre les positions à taille nulle).",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .opt("dex", zod::string().max(32))
                .strict(),
            move |args| {
                let user = s2
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                let mut req = json!({ "type": "clearinghouseState", "user": user });
                if let Some(dex) = args.get("dex").and_then(Value::as_str) {
                    if !dex.is_empty() {
                        req["dex"] = Value::String(dex.to_string());
                    }
                }
                let state_val = c2.info(s2.network(), req)?;
                let positions: Vec<Value> = state_val["assetPositions"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|p| {
                        p["position"]["szi"]
                            .as_str()
                            .and_then(|s| s.parse::<f64>().ok())
                            .is_some_and(|v| v.abs() > 0.0)
                    })
                    .collect();
                Ok(json!({
                    "user": user,
                    "marginSummary": state_val["marginSummary"],
                    "withdrawable": state_val["withdrawable"],
                    "open_positions_count": positions.len(),
                    "positions": positions
                }))
            },
        )
        .annotate(
            "account_positions",
            ToolAnnotations::new().title("Positions ouvertes").read_only(true),
        )
        .tool_typed(
            "account_open_orders",
            "Liste les ordres ouverts enrichis (frontendOpenOrders : inclut TP/SL, triggerPx, reduceOnly, origSz, orderType).",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .opt("dex", zod::string().max(32))
                .strict(),
            move |args| {
                let user = s3
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                let mut req = json!({ "type": "frontendOpenOrders", "user": user });
                if let Some(dex) = args.get("dex").and_then(Value::as_str) {
                    if !dex.is_empty() {
                        req["dex"] = Value::String(dex.to_string());
                    }
                }
                c3.info(s3.network(), req)
            },
        )
        .annotate(
            "account_open_orders",
            ToolAnnotations::new().title("Ordres ouverts").read_only(true),
        )
        .tool_typed(
            "account_order_status",
            "Consulte le statut d'un ordre spécifique par son oid numérique ou son cloid hexadécimal.",
            zod::object()
                .field("oid", zod::string().min(1).max(66))
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s4
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                let oid_raw = args["oid"].as_str().unwrap_or("");
                let oid_val = if let Ok(n) = oid_raw.parse::<u64>() {
                    json!(n)
                } else {
                    Value::String(oid_raw.to_string())
                };
                c4.info(
                    s4.network(),
                    json!({ "type": "orderStatus", "user": user, "oid": oid_val }),
                )
            },
        )
        .annotate(
            "account_order_status",
            ToolAnnotations::new().title("Statut d'un ordre").read_only(true),
        )
        .tool_typed(
            "account_fills",
            "Récupère l'historique des exécutions (trades / fills) d'un utilisateur, optionnellement borné par start_time/end_time (ms).",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .opt("start_time", zod::integer().min(0))
                .opt("end_time", zod::integer().min(0))
                .opt("aggregate_by_time", zod::boolean())
                .strict(),
            move |args| {
                let user = s5
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                let agg = args
                    .get("aggregate_by_time")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if let Some(start) = args.get("start_time").and_then(Value::as_u64) {
                    let mut req = json!({
                        "type": "userFillsByTime",
                        "user": user,
                        "startTime": start,
                        "aggregateByTime": agg
                    });
                    if let Some(end) = args.get("end_time").and_then(Value::as_u64) {
                        req["endTime"] = json!(end);
                    }
                    c5.info(s5.network(), req)
                } else {
                    c5.info(
                        s5.network(),
                        json!({
                            "type": "userFills",
                            "user": user,
                            "aggregateByTime": agg
                        }),
                    )
                }
            },
        )
        .annotate(
            "account_fills",
            ToolAnnotations::new().title("Historique des trades").read_only(true),
        )
        .tool_typed(
            "account_funding_payments",
            "Récupère l'historique des paiements de funding reçus/payés par le compte.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .opt("start_time", zod::integer().min(0))
                .opt("end_time", zod::integer().min(0))
                .strict(),
            move |args| {
                let user = s6
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                let start = args.get("start_time").and_then(Value::as_u64).unwrap_or(0);
                let mut req = json!({
                    "type": "userFunding",
                    "user": user,
                    "startTime": start
                });
                if let Some(end) = args.get("end_time").and_then(Value::as_u64) {
                    req["endTime"] = json!(end);
                }
                c6.info(s6.network(), req)
            },
        )
        .annotate(
            "account_funding_payments",
            ToolAnnotations::new().title("Paiements de Funding").read_only(true),
        )
        .tool_typed(
            "account_portfolio_history",
            "Récupère l'évolution du portefeuille (PnL et valeur du compte sur 24h, 7j, 30j, all-time).",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s7
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c7.info(s7.network(), json!({ "type": "portfolio", "user": user }))
            },
        )
        .annotate(
            "account_portfolio_history",
            ToolAnnotations::new().title("Historique Portfolio").read_only(true),
        )
        .tool_typed(
            "account_fees",
            "Récupère les frais maker/taker, volumes quotidiens et remises de parrainage du compte.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s8
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c8.info(s8.network(), json!({ "type": "userFees", "user": user }))
            },
        )
        .annotate(
            "account_fees",
            ToolAnnotations::new().title("Frais du compte").read_only(true),
        )
        .tool_typed(
            "account_rate_limit",
            "Récupère les quotas et limites de requêtes API consommés par l'utilisateur.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s9
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c9.info(
                    s9.network(),
                    json!({ "type": "userRateLimit", "user": user }),
                )
            },
        )
        .annotate(
            "account_rate_limit",
            ToolAnnotations::new().title("Limites API utilisateur").read_only(true),
        )
        .tool_typed(
            "account_ledger_updates",
            "Récupère l'historique des dépôts, retraits, transferts internes et mouvements non-funding (userNonFundingLedgerUpdates).",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .opt("start_time", zod::integer().min(0))
                .opt("end_time", zod::integer().min(0))
                .strict(),
            move |args| {
                let user = s10
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                let start = args.get("start_time").and_then(Value::as_u64).unwrap_or(0);
                let mut req = json!({
                    "type": "userNonFundingLedgerUpdates",
                    "user": user,
                    "startTime": start
                });
                if let Some(end) = args.get("end_time").and_then(Value::as_u64) {
                    req["endTime"] = json!(end);
                }
                c10.info(s10.network(), req)
            },
        )
        .annotate(
            "account_ledger_updates",
            ToolAnnotations::new().title("Dépôts, Retraits & Transferts").read_only(true),
        )
        .tool_typed(
            "account_twap_history",
            "Récupère l'historique des exécutions TWAP (tranches exécutées).",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s11
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c11.info(
                    s11.network(),
                    json!({ "type": "userTwapSliceFills", "user": user }),
                )
            },
        )
        .annotate(
            "account_twap_history",
            ToolAnnotations::new().title("Historique TWAP").read_only(true),
        )
        .tool_typed(
            "account_sub_accounts",
            "Liste tous les sous-comptes (subAccounts) associés au compte principal avec leurs soldes et positions.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s12
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c12.info(s12.network(), json!({ "type": "subAccounts", "user": user }))
            },
        )
        .annotate(
            "account_sub_accounts",
            ToolAnnotations::new().title("Sous-comptes").read_only(true),
        )
}
