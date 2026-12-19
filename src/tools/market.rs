//! Outils MCP de données de marché (Perps, Spot, HIP-3, Orderbook, Bougies, Funding).

use crate::client::HyperliquidClient;
use crate::config::AppState;
use litemcp::prelude::*;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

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
            "market_meta",
            "Récupère les métadonnées des perpétuels Hyperliquid (liste des coins, maxLeverage, szDecimals) et optionnellement les contextes de marché en direct (prix mark, oracle, open interest, funding, volume 24h).",
            zod::object()
                .opt("include_asset_ctxs", zod::boolean())
                .opt("dex", zod::string().max(32))
                .strict(),
            move |args| {
                let with_ctxs = args
                    .get("include_asset_ctxs")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let mut payload = json!({
                    "type": if with_ctxs { "metaAndAssetCtxs" } else { "meta" }
                });
                if let Some(dex) = args.get("dex").and_then(Value::as_str) {
                    if !dex.is_empty() {
                        payload["dex"] = Value::String(dex.to_string());
                    }
                }
                c1.info(s1.network(), payload)
            },
        )
        .annotate(
            "market_meta",
            ToolAnnotations::new().title("Métadonnées Perps").read_only(true),
        )
        .tool_typed(
            "market_spot_meta",
            "Récupère les métadonnées Spot Hyperliquid (tokens, paires, index) et optionnellement les contextes de marché Spot.",
            zod::object()
                .opt("include_asset_ctxs", zod::boolean())
                .strict(),
            move |args| {
                let with_ctxs = args
                    .get("include_asset_ctxs")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let kind = if with_ctxs {
                    "spotMetaAndAssetCtxs"
                } else {
                    "spotMeta"
                };
                c2.info(s2.network(), json!({ "type": kind }))
            },
        )
        .annotate(
            "market_spot_meta",
            ToolAnnotations::new().title("Métadonnées Spot").read_only(true),
        )
        .tool_typed(
            "market_all_mids",
            "Récupère les prix mid en temps réel de tous les actifs Hyperliquid (ou filtrés sur une liste de coins).",
            zod::object()
                .opt("coins", zod::array(zod::string().min(1).max(32)))
                .opt("dex", zod::string().max(32))
                .strict(),
            move |args| {
                let mut payload = json!({ "type": "allMids" });
                if let Some(dex) = args.get("dex").and_then(Value::as_str) {
                    if !dex.is_empty() {
                        payload["dex"] = Value::String(dex.to_string());
                    }
                }
                let mids = c3.info(s3.network(), payload)?;
                if let Some(filter) = args.get("coins").and_then(Value::as_array) {
                    let mut filtered = serde_json::Map::new();
                    for item in filter {
                        if let Some(coin) = item.as_str() {
                            if let Some(v) = mids.get(coin) {
                                filtered.insert(coin.to_string(), v.clone());
                            }
                        }
                    }
                    return Ok(Value::Object(filtered));
                }
                Ok(mids)
            },
        )
        .annotate(
            "market_all_mids",
            ToolAnnotations::new().title("Prix Mid (allMids)").read_only(true),
        )
        .tool_typed(
            "market_l2_book",
            "Récupère le carnet d'ordres L2 (bids/asks) pour un actif (ex: 'BTC', 'ETH', 'HYPE', 'PURR/USDC', '@107').",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .opt("n_sig_figs", zod::integer().min(2).max(5))
                .opt("mantissa", zod::integer().min(1).max(5))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("BTC");
                let mut payload = json!({ "type": "l2Book", "coin": coin });
                if let Some(n) = args.get("n_sig_figs").and_then(Value::as_u64) {
                    payload["nSigFigs"] = json!(n);
                }
                if let Some(m) = args.get("mantissa").and_then(Value::as_u64) {
                    payload["mantissa"] = json!(m);
                }
                c4.info(s4.network(), payload)
            },
        )
        .annotate(
            "market_l2_book",
            ToolAnnotations::new().title("Carnet d'ordres L2").read_only(true),
        )
        .tool_typed(
            "market_candles",
            "Récupère les bougies OHLCV (candleSnapshot) pour un actif. Intervalles supportés : 1m, 3m, 5m, 15m, 30m, 1h, 2h, 4h, 8h, 12h, 1d, 3d, 1w, 1M.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field(
                    "interval",
                    zod::enumeration(&[
                        "1m", "3m", "5m", "15m", "30m", "1h", "2h", "4h", "8h", "12h", "1d", "3d",
                        "1w", "1M",
                    ]),
                )
                .opt("start_time", zod::integer().min(0))
                .opt("end_time", zod::integer().min(0))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("BTC");
                let interval = args["interval"].as_str().unwrap_or("1h");
                let end = args
                    .get("end_time")
                    .and_then(Value::as_u64)
                    .unwrap_or_else(now_ms);
                let start = args
                    .get("start_time")
                    .and_then(Value::as_u64)
                    .unwrap_or_else(|| end.saturating_sub(24 * 60 * 60 * 1000));
                c5.info(
                    s5.network(),
                    json!({
                        "type": "candleSnapshot",
                        "req": {
                            "coin": coin,
                            "interval": interval,
                            "startTime": start,
                            "endTime": end
                        }
                    }),
                )
            },
        )
        .annotate(
            "market_candles",
            ToolAnnotations::new().title("Bougies OHLCV").read_only(true),
        )
        .tool_typed(
            "market_recent_trades",
            "Récupère les trades récents d'un actif.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("BTC");
                c6.info(s6.network(), json!({ "type": "recentTrades", "coin": coin }))
            },
        )
        .annotate(
            "market_recent_trades",
            ToolAnnotations::new().title("Trades récents").read_only(true),
        )
        .tool_typed(
            "market_funding_history",
            "Récupère l'historique des taux de financement (funding rates) d'un perpétuel.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .opt("start_time", zod::integer().min(0))
                .opt("end_time", zod::integer().min(0))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("BTC");
                let end = args
                    .get("end_time")
                    .and_then(Value::as_u64)
                    .unwrap_or_else(now_ms);
                let start = args
                    .get("start_time")
                    .and_then(Value::as_u64)
                    .unwrap_or_else(|| end.saturating_sub(7 * 24 * 60 * 60 * 1000));
                c7.info(
                    s7.network(),
                    json!({
                        "type": "fundingHistory",
                        "coin": coin,
                        "startTime": start,
                        "endTime": end
                    }),
                )
            },
        )
        .annotate(
            "market_funding_history",
            ToolAnnotations::new().title("Historique Funding").read_only(true),
        )
        .tool_typed(
            "market_predicted_fundings",
            "Récupère les taux de funding prédits et la comparaison avec Binance/Bybit (comme l'onglet Funding Comparison).",
            zod::object().strict(),
            move |_args| c8.info(s8.network(), json!({ "type": "predictedFundings" })),
        )
        .annotate(
            "market_predicted_fundings",
            ToolAnnotations::new().title("Funding prédit & comparatif").read_only(true),
        )
        .tool_typed(
            "market_perp_dexs",
            "Liste les DEX perpétuels déployés (HIP-3 / builder-deployed DEXs).",
            zod::object().strict(),
            move |_args| c9.info(s9.network(), json!({ "type": "perpDexs" })),
        )
        .annotate(
            "market_perp_dexs",
            ToolAnnotations::new().title("Perp DEXs (HIP-3)").read_only(true),
        )
        .tool_typed(
            "market_resolve_asset",
            "Résout un symbole ('BTC', 'BTC-USDC', 'PURR/USDC', '@107', '0') vers son asset_id wire, szDecimals, type Perp/Spot et prix mid courant.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("BTC");
                let net = s10.network();
                let info = c10.resolve_asset(net, coin)?;
                let mid = c10.get_mid_price(net, &info.coin).ok();
                Ok(json!({
                    "asset_id": info.asset_id,
                    "coin": info.coin,
                    "sz_decimals": info.sz_decimals,
                    "is_spot": info.is_spot,
                    "mid_price": mid
                }))
            },
        )
        .annotate(
            "market_resolve_asset",
            ToolAnnotations::new().title("Résoudre actif").read_only(true),
        )
}
