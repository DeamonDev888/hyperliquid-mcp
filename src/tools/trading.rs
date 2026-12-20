//! Outils MCP de trading complet : Market, Limit, Trigger (TP/SL), Scale, TWAP,
//! Modify, Cancel, Cancel All, Schedule Cancel (Dead Man's Switch), Levier, Marge isolée et Close Position.

use crate::client::HyperliquidClient;
use crate::config::AppState;
use crate::format::{format_price, format_size, normalize_decimal};
use crate::signing::format_address;
use crate::wire::{
    CancelAction, CancelByCloidAction, CancelByCloidWire, CancelWire, LimitOrderType, ModifyAction,
    OidOrCloid, OrderAction, OrderTypeWire, OrderWire, ScheduleCancelAction, TriggerOrderType,
    TwapCancelAction, TwapOrderAction, TwapWire, UpdateIsolatedMarginAction, UpdateLeverageAction,
};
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
    let s12 = state.clone();
    let c12 = client.clone();
    let s13 = state.clone();
    let c13 = client.clone();
    let s14 = state;
    let c14 = client;

    builder
        .tool_typed(
            "trade_market_order",
            "Place un ordre au marché (IOC avec slippage contrôlé, défaut 1%) sur un perpétuel ou une paire Spot.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("is_buy", zod::boolean())
                .field("size", zod::string().min(1).max(32))
                .opt("slippage_pct", zod::number().min(0.05).max(25.0))
                .opt("reduce_only", zod::boolean())
                .opt("cloid", zod::string().min(34).max(34))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let is_buy = args["is_buy"].as_bool().unwrap_or(true);
                let size_str = normalize_decimal(args["size"].as_str().unwrap_or(""))?;
                let slippage = args
                    .get("slippage_pct")
                    .and_then(Value::as_f64)
                    .unwrap_or(1.0)
                    / 100.0;
                let reduce_only = args
                    .get("reduce_only")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let cloid = args.get("cloid").and_then(Value::as_str).map(String::from);
                let vault = args.get("vault_address").and_then(Value::as_str);

                let net = s1.network();
                let asset = c1.resolve_asset(net, coin)?;
                let mid = c1.get_mid_price(net, &asset.coin)?;
                let limit_px = if is_buy {
                    mid * (1.0 + slippage)
                } else {
                    mid * (1.0 - slippage)
                };
                let px_str = format_price(limit_px, asset.sz_decimals, asset.is_spot);

                let action = OrderAction {
                    kind: "order",
                    orders: vec![OrderWire {
                        a: asset.asset_id,
                        b: is_buy,
                        p: px_str.clone(),
                        s: size_str,
                        r: reduce_only,
                        t: OrderTypeWire::Limit {
                            limit: LimitOrderType {
                                tif: "Ioc".to_string(),
                            },
                        },
                        c: cloid,
                    }],
                    grouping: "na".to_string(),
                    builder: None,
                };
                let resp = c1.send_l1_action(&s1, &action, vault, None)?;
                Ok(json!({
                    "coin": asset.coin,
                    "asset_id": asset.asset_id,
                    "mid_price": mid,
                    "effective_ioc_price": px_str,
                    "response": resp
                }))
            },
        )
        .annotate(
            "trade_market_order",
            ToolAnnotations::new().title("Ordre Marché").destructive(true),
        )
        .tool_typed(
            "trade_limit_order",
            "Place un ordre limite (Gtc, Ioc ou Alo/Post-Only) sur un perpétuel ou Spot, avec support optionnel TP/SL.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("is_buy", zod::boolean())
                .field("price", zod::string().min(1).max(32))
                .field("size", zod::string().min(1).max(32))
                .opt("tif", zod::enumeration(&["Gtc", "Ioc", "Alo"]))
                .opt("reduce_only", zod::boolean())
                .opt("cloid", zod::string().min(34).max(34))
                .opt("take_profit_px", zod::string().min(1).max(32))
                .opt("stop_loss_px", zod::string().min(1).max(32))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let is_buy = args["is_buy"].as_bool().unwrap_or(true);
                let px = normalize_decimal(args["price"].as_str().unwrap_or(""))?;
                let sz = normalize_decimal(args["size"].as_str().unwrap_or(""))?;
                let tif = args
                    .get("tif")
                    .and_then(Value::as_str)
                    .unwrap_or("Gtc")
                    .to_string();
                let reduce_only = args
                    .get("reduce_only")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let cloid = args.get("cloid").and_then(Value::as_str).map(String::from);
                let tp = args.get("take_profit_px").and_then(Value::as_str);
                let sl = args.get("stop_loss_px").and_then(Value::as_str);
                let vault = args.get("vault_address").and_then(Value::as_str);

                let asset = c2.resolve_asset(s2.network(), coin)?;
                let mut orders = vec![OrderWire {
                    a: asset.asset_id,
                    b: is_buy,
                    p: px,
                    s: sz.clone(),
                    r: reduce_only,
                    t: OrderTypeWire::Limit {
                        limit: LimitOrderType { tif },
                    },
                    c: cloid,
                }];

                let has_tpsl = tp.is_some() || sl.is_some();
                if let Some(tp_raw) = tp {
                    let tp_px = normalize_decimal(tp_raw)?;
                    orders.push(OrderWire {
                        a: asset.asset_id,
                        b: !is_buy,
                        p: tp_px.clone(),
                        s: sz.clone(),
                        r: true,
                        t: OrderTypeWire::Trigger {
                            trigger: TriggerOrderType {
                                is_market: true,
                                trigger_px: tp_px,
                                tpsl: "tp".to_string(),
                            },
                        },
                        c: None,
                    });
                }
                if let Some(sl_raw) = sl {
                    let sl_px = normalize_decimal(sl_raw)?;
                    orders.push(OrderWire {
                        a: asset.asset_id,
                        b: !is_buy,
                        p: sl_px.clone(),
                        s: sz,
                        r: true,
                        t: OrderTypeWire::Trigger {
                            trigger: TriggerOrderType {
                                is_market: true,
                                trigger_px: sl_px,
                                tpsl: "sl".to_string(),
                            },
                        },
                        c: None,
                    });
                }

                let action = OrderAction {
                    kind: "order",
                    orders,
                    grouping: if has_tpsl {
                        "normalTpsl".to_string()
                    } else {
                        "na".to_string()
                    },
                    builder: None,
                };
                c2.send_l1_action(&s2, &action, vault, None)
            },
        )
        .annotate(
            "trade_limit_order",
            ToolAnnotations::new().title("Ordre Limite").destructive(true),
        )
        .tool_typed(
            "trade_trigger_order",
            "Place un ordre conditionnel (Stop Market, Stop Limit, Take Profit Market ou Take Profit Limit).",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("is_buy", zod::boolean())
                .field("size", zod::string().min(1).max(32))
                .field("trigger_price", zod::string().min(1).max(32))
                .field("tpsl", zod::enumeration(&["tp", "sl"]))
                .opt("is_market", zod::boolean())
                .opt("limit_price", zod::string().min(1).max(32))
                .opt("reduce_only", zod::boolean())
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let is_buy = args["is_buy"].as_bool().unwrap_or(false);
                let sz = normalize_decimal(args["size"].as_str().unwrap_or(""))?;
                let trigger_px = normalize_decimal(args["trigger_price"].as_str().unwrap_or(""))?;
                let tpsl = args["tpsl"].as_str().unwrap_or("sl").to_string();
                let is_market = args
                    .get("is_market")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let limit_px = match args.get("limit_price").and_then(Value::as_str) {
                    Some(p) => normalize_decimal(p)?,
                    None => trigger_px.clone(),
                };
                let reduce_only = args
                    .get("reduce_only")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let vault = args.get("vault_address").and_then(Value::as_str);

                let asset = c3.resolve_asset(s3.network(), coin)?;
                let action = OrderAction {
                    kind: "order",
                    orders: vec![OrderWire {
                        a: asset.asset_id,
                        b: is_buy,
                        p: limit_px,
                        s: sz,
                        r: reduce_only,
                        t: OrderTypeWire::Trigger {
                            trigger: TriggerOrderType {
                                is_market,
                                trigger_px,
                                tpsl,
                            },
                        },
                        c: None,
                    }],
                    grouping: "na".to_string(),
                    builder: None,
                };
                c3.send_l1_action(&s3, &action, vault, None)
            },
        )
        .annotate(
            "trade_trigger_order",
            ToolAnnotations::new().title("Ordre Trigger (TP/SL)").destructive(true),
        )
        .tool_typed(
            "trade_scale_orders",
            "Place une grille d'ordres limites (Pro Scale) répartis entre start_price et end_price avec un size_skew optionnel (1.0 = uniforme, >1.0 = plus lourd vers end_price).",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("is_buy", zod::boolean())
                .field("total_size", zod::number().min(0.000001))
                .field("start_price", zod::number().min(0.000001))
                .field("end_price", zod::number().min(0.000001))
                .field("num_orders", zod::integer().min(2).max(50))
                .opt("size_skew", zod::number().min(0.1).max(10.0))
                .opt("tif", zod::enumeration(&["Gtc", "Alo"]))
                .opt("reduce_only", zod::boolean())
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let is_buy = args["is_buy"].as_bool().unwrap_or(true);
                let total_size = args["total_size"].as_f64().unwrap_or(0.0);
                let start_px = args["start_price"].as_f64().unwrap_or(0.0);
                let end_px = args["end_price"].as_f64().unwrap_or(0.0);
                let n = args["num_orders"].as_u64().unwrap_or(2) as usize;
                let skew = args.get("size_skew").and_then(Value::as_f64).unwrap_or(1.0);
                let tif = args
                    .get("tif")
                    .and_then(Value::as_str)
                    .unwrap_or("Gtc")
                    .to_string();
                let reduce_only = args
                    .get("reduce_only")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let vault = args.get("vault_address").and_then(Value::as_str);

                let asset = c4.resolve_asset(s4.network(), coin)?;
                let mut weights = Vec::with_capacity(n);
                for i in 0..n {
                    let frac = i as f64 / (n - 1) as f64;
                    weights.push(1.0 + (skew - 1.0) * frac);
                }
                let weight_sum: f64 = weights.iter().sum();

                let mut orders = Vec::with_capacity(n);
                let mut preview = Vec::with_capacity(n);
                for (i, w) in weights.iter().enumerate() {
                    let frac = i as f64 / (n - 1) as f64;
                    let px = start_px + (end_px - start_px) * frac;
                    let sz = total_size * (*w / weight_sum);
                    let px_str = format_price(px, asset.sz_decimals, asset.is_spot);
                    let sz_str = format_size(sz, asset.sz_decimals);
                    if sz_str == "0" {
                        return Err(ToolError::invalid_input(format!(
                            "Order #{} size rounded to 0 for {} (sz_decimals={}): increase total_size or reduce num_orders",
                            i + 1,
                            asset.coin,
                            asset.sz_decimals
                        )));
                    }
                    preview.push(json!({ "price": px_str, "size": sz_str }));
                    orders.push(OrderWire {
                        a: asset.asset_id,
                        b: is_buy,
                        p: px_str,
                        s: sz_str,
                        r: reduce_only,
                        t: OrderTypeWire::Limit {
                            limit: LimitOrderType { tif: tif.clone() },
                        },
                        c: None,
                    });
                }

                let action = OrderAction {
                    kind: "order",
                    orders,
                    grouping: "na".to_string(),
                    builder: None,
                };
                let resp = c4.send_l1_action(&s4, &action, vault, None)?;
                Ok(json!({
                    "coin": asset.coin,
                    "orders_submitted": preview,
                    "response": resp
                }))
            },
        )
        .annotate(
            "trade_scale_orders",
            ToolAnnotations::new().title("Grille d'ordres (Scale)").destructive(true),
        )
        .tool_typed(
            "trade_modify_order",
            "Modifie un ordre ouvert existant (prix, taille, tif ou reduce_only) sans perdre la priorité de file si possible.",
            zod::object()
                .field("oid", zod::string().min(1).max(66))
                .field("coin", zod::string().min(1).max(32))
                .field("is_buy", zod::boolean())
                .field("price", zod::string().min(1).max(32))
                .field("size", zod::string().min(1).max(32))
                .opt("tif", zod::enumeration(&["Gtc", "Ioc", "Alo"]))
                .opt("reduce_only", zod::boolean())
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let oid_raw = args["oid"].as_str().unwrap_or("");
                let oid = if let Ok(n) = oid_raw.parse::<u64>() {
                    OidOrCloid::Oid(n)
                } else {
                    OidOrCloid::Cloid(oid_raw.to_string())
                };
                let coin = args["coin"].as_str().unwrap_or("");
                let is_buy = args["is_buy"].as_bool().unwrap_or(true);
                let px = normalize_decimal(args["price"].as_str().unwrap_or(""))?;
                let sz = normalize_decimal(args["size"].as_str().unwrap_or(""))?;
                let tif = args
                    .get("tif")
                    .and_then(Value::as_str)
                    .unwrap_or("Gtc")
                    .to_string();
                let reduce_only = args
                    .get("reduce_only")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let vault = args.get("vault_address").and_then(Value::as_str);

                let asset = c5.resolve_asset(s5.network(), coin)?;
                let action = ModifyAction {
                    kind: "modify",
                    oid,
                    order: OrderWire {
                        a: asset.asset_id,
                        b: is_buy,
                        p: px,
                        s: sz,
                        r: reduce_only,
                        t: OrderTypeWire::Limit {
                            limit: LimitOrderType { tif },
                        },
                        c: None,
                    },
                };
                c5.send_l1_action(&s5, &action, vault, None)
            },
        )
        .annotate(
            "trade_modify_order",
            ToolAnnotations::new().title("Modifier un ordre").destructive(true),
        )
        .tool_typed(
            "trade_cancel_order",
            "Annule un ordre ouvert par son coin et son oid numérique.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("oid", zod::integer().min(1))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let oid = args["oid"].as_u64().unwrap_or(0);
                let vault = args.get("vault_address").and_then(Value::as_str);
                let asset = c6.resolve_asset(s6.network(), coin)?;
                let action = CancelAction {
                    kind: "cancel",
                    cancels: vec![CancelWire {
                        a: asset.asset_id,
                        o: oid,
                    }],
                };
                c6.send_l1_action(&s6, &action, vault, None)
            },
        )
        .annotate(
            "trade_cancel_order",
            ToolAnnotations::new().title("Annuler un ordre").destructive(true).idempotent(true),
        )
        .tool_typed(
            "trade_cancel_by_cloid",
            "Annule un ordre ouvert par son coin et son cloid (client order ID 0x...).",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("cloid", zod::string().min(34).max(34))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let cloid = args["cloid"].as_str().unwrap_or("").to_string();
                let vault = args.get("vault_address").and_then(Value::as_str);
                let asset = c7.resolve_asset(s7.network(), coin)?;
                let action = CancelByCloidAction {
                    kind: "cancelByCloid",
                    cancels: vec![CancelByCloidWire {
                        asset: asset.asset_id,
                        cloid,
                    }],
                };
                c7.send_l1_action(&s7, &action, vault, None)
            },
        )
        .annotate(
            "trade_cancel_by_cloid",
            ToolAnnotations::new().title("Annuler par CLOID").destructive(true).idempotent(true),
        )
        .tool_typed(
            "trade_cancel_all_orders",
            "Annule tous les ordres ouverts du compte connecté (ou filtrés sur un seul coin).",
            zod::object()
                .opt("coin", zod::string().min(1).max(32))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin_filter = args.get("coin").and_then(Value::as_str);
                let vault = args.get("vault_address").and_then(Value::as_str);
                let vault_bytes = s8
                    .resolve_vault_bytes(vault)
                    .map_err(ToolError::invalid_input)?;
                let user = match vault_bytes {
                    Some(vb) => format_address(&vb),
                    None => s8.resolve_user_address(None).map_err(ToolError::invalid_input)?,
                };
                let net = s8.network();
                let resolved_filter = match coin_filter {
                    Some(f) => Some(c8.resolve_asset(net, f)?.coin),
                    None => None,
                };
                let open = c8.info(net, json!({ "type": "openOrders", "user": user }))?;
                let arr = open.as_array().cloned().unwrap_or_default();

                let mut cancels = Vec::new();
                for ord in arr {
                    let c_name = ord["coin"].as_str().unwrap_or("");
                    if let Some(ref f) = resolved_filter {
                        if !c_name.eq_ignore_ascii_case(f) {
                            continue;
                        }
                    }
                    let oid = ord["oid"].as_u64().unwrap_or(0);
                    if oid == 0 {
                        continue;
                    }
                    if let Ok(asset) = c8.resolve_asset(net, c_name) {
                        cancels.push(CancelWire {
                            a: asset.asset_id,
                            o: oid,
                        });
                    }
                }
                if cancels.is_empty() {
                    return Ok(json!({ "cancelled": 0, "message": "No matching open orders to cancel." }));
                }
                let count = cancels.len();
                let action = CancelAction {
                    kind: "cancel",
                    cancels,
                };
                let resp = c8.send_l1_action(&s8, &action, vault, None)?;
                Ok(json!({ "cancelled": count, "response": resp }))
            },
        )
        .annotate(
            "trade_cancel_all_orders",
            ToolAnnotations::new().title("Annuler tous les ordres").destructive(true),
        )
        .tool_typed(
            "trade_schedule_cancel",
            "Configure ou désactive le Dead Man's Switch (scheduleCancel) : annule automatiquement tous les ordres à timestamp_ms (omettre timestamp_ms pour désactiver).",
            zod::object()
                .opt("timestamp_ms", zod::integer().min(1))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let time = args.get("timestamp_ms").and_then(Value::as_u64);
                let vault = args.get("vault_address").and_then(Value::as_str);
                let action = ScheduleCancelAction {
                    kind: "scheduleCancel",
                    time,
                };
                c9.send_l1_action(&s9, &action, vault, None)
            },
        )
        .annotate(
            "trade_schedule_cancel",
            ToolAnnotations::new().title("Dead Man's Switch (Schedule Cancel)"),
        )
        .tool_typed(
            "trade_update_leverage",
            "Modifie le levier et le mode de marge (Cross ou Isolated) pour un perpétuel.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("leverage", zod::integer().min(1).max(100))
                .opt("is_cross", zod::boolean())
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let leverage = args["leverage"].as_u64().unwrap_or(1) as u32;
                let is_cross = args.get("is_cross").and_then(Value::as_bool).unwrap_or(true);
                let vault = args.get("vault_address").and_then(Value::as_str);
                let asset = c10.resolve_asset(s10.network(), coin)?;
                let action = UpdateLeverageAction {
                    kind: "updateLeverage",
                    asset: asset.asset_id,
                    is_cross,
                    leverage,
                };
                c10.send_l1_action(&s10, &action, vault, None)
            },
        )
        .annotate(
            "trade_update_leverage",
            ToolAnnotations::new().title("Modifier le levier").idempotent(true),
        )
        .tool_typed(
            "trade_update_isolated_margin",
            "Ajoute (delta_usd > 0) ou retire (delta_usd < 0) de la marge isolée sur une position perpétuelle.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("delta_usd", zod::number())
                .opt("is_buy", zod::boolean())
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let delta_usd = args["delta_usd"].as_f64().unwrap_or(0.0);
                let is_buy = args.get("is_buy").and_then(Value::as_bool).unwrap_or(true);
                let vault = args.get("vault_address").and_then(Value::as_str);
                let asset = c11.resolve_asset(s11.network(), coin)?;
                // Hyperliquid attend ntli en micro-USD (1e6).
                let ntli = (delta_usd * 1_000_000.0).round() as i64;
                let action = UpdateIsolatedMarginAction {
                    kind: "updateIsolatedMargin",
                    asset: asset.asset_id,
                    is_buy,
                    ntli,
                };
                c11.send_l1_action(&s11, &action, vault, None)
            },
        )
        .annotate(
            "trade_update_isolated_margin",
            ToolAnnotations::new().title("Ajuster marge isolée"),
        )
        .tool_typed(
            "trade_twap_order",
            "Lance un ordre TWAP natif Hyperliquid sur une durée de 5 à 10080 minutes (5 min à 7 jours).",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("is_buy", zod::boolean())
                .field("size", zod::string().min(1).max(32))
                .field("minutes", zod::integer().min(5).max(10080))
                .opt("randomize", zod::boolean())
                .opt("reduce_only", zod::boolean())
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let is_buy = args["is_buy"].as_bool().unwrap_or(true);
                let sz = normalize_decimal(args["size"].as_str().unwrap_or(""))?;
                let minutes = args["minutes"].as_u64().unwrap_or(30);
                let randomize = args
                    .get("randomize")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let reduce_only = args
                    .get("reduce_only")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let vault = args.get("vault_address").and_then(Value::as_str);

                let asset = c12.resolve_asset(s12.network(), coin)?;
                let action = TwapOrderAction {
                    kind: "twapOrder",
                    twap: TwapWire {
                        a: asset.asset_id,
                        b: is_buy,
                        s: sz,
                        r: reduce_only,
                        m: minutes,
                        t: randomize,
                    },
                };
                c12.send_l1_action(&s12, &action, vault, None)
            },
        )
        .annotate(
            "trade_twap_order",
            ToolAnnotations::new().title("Ordre TWAP").destructive(true),
        )
        .tool_typed(
            "trade_twap_cancel",
            "Annule un ordre TWAP actif par son coin et son twap_id.",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .field("twap_id", zod::integer().min(1))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let twap_id = args["twap_id"].as_u64().unwrap_or(0);
                let vault = args.get("vault_address").and_then(Value::as_str);
                let asset = c13.resolve_asset(s13.network(), coin)?;
                let action = TwapCancelAction {
                    kind: "twapCancel",
                    a: asset.asset_id,
                    t: twap_id,
                };
                c13.send_l1_action(&s13, &action, vault, None)
            },
        )
        .annotate(
            "trade_twap_cancel",
            ToolAnnotations::new().title("Annuler TWAP").destructive(true).idempotent(true),
        )
        .tool_typed(
            "trade_close_position",
            "Ferme une position perpétuelle ouverte au marché (reduce-only IOC). Optionnellement close_pct (1..100, défaut 100%) et slippage_pct (défaut 1.5%).",
            zod::object()
                .field("coin", zod::string().min(1).max(32))
                .opt("close_pct", zod::number().min(1.0).max(100.0))
                .opt("slippage_pct", zod::number().min(0.1).max(25.0))
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let coin = args["coin"].as_str().unwrap_or("");
                let close_pct = args.get("close_pct").and_then(Value::as_f64).unwrap_or(100.0) / 100.0;
                let slippage = args
                    .get("slippage_pct")
                    .and_then(Value::as_f64)
                    .unwrap_or(1.5)
                    / 100.0;
                let vault = args.get("vault_address").and_then(Value::as_str);

                let net = s14.network();
                let asset = c14.resolve_asset(net, coin)?;
                if asset.is_spot {
                    return Err(ToolError::invalid_input(format!(
                        "trade_close_position only supports perpetual positions, got spot asset '{}'",
                        asset.coin
                    )));
                }
                let vault_bytes = s14
                    .resolve_vault_bytes(vault)
                    .map_err(ToolError::invalid_input)?;
                let user = match vault_bytes {
                    Some(vb) => format_address(&vb),
                    None => s14.resolve_user_address(None).map_err(ToolError::invalid_input)?,
                };
                let state_val = c14.info(net, json!({ "type": "clearinghouseState", "user": user }))?;
                let szi = state_val["assetPositions"]
                    .as_array()
                    .and_then(|arr| {
                        arr.iter().find_map(|p| {
                            if p["position"]["coin"]
                                .as_str()
                                .is_some_and(|c| c.eq_ignore_ascii_case(&asset.coin))
                            {
                                p["position"]["szi"].as_str()?.parse::<f64>().ok()
                            } else {
                                None
                            }
                        })
                    })
                    .unwrap_or(0.0);

                if szi.abs() == 0.0 {
                    return Err(ToolError::invalid_input(format!(
                        "No open position found for {}",
                        asset.coin
                    )));
                }

                let is_buy = szi < 0.0; // short -> buy to close; long -> sell to close
                let close_sz = format_size(szi.abs() * close_pct, asset.sz_decimals);
                if close_sz == "0" {
                    return Err(ToolError::invalid_input(format!(
                        "Calculated close size rounded to 0 for {} (szi={szi}, sz_decimals={})",
                        asset.coin, asset.sz_decimals
                    )));
                }
                let mid = c14.get_mid_price(net, &asset.coin)?;
                let limit_px = if is_buy {
                    mid * (1.0 + slippage)
                } else {
                    mid * (1.0 - slippage)
                };
                let px_str = format_price(limit_px, asset.sz_decimals, false);

                let action = OrderAction {
                    kind: "order",
                    orders: vec![OrderWire {
                        a: asset.asset_id,
                        b: is_buy,
                        p: px_str.clone(),
                        s: close_sz.clone(),
                        r: true,
                        t: OrderTypeWire::Limit {
                            limit: LimitOrderType {
                                tif: "Ioc".to_string(),
                            },
                        },
                        c: None,
                    }],
                    grouping: "na".to_string(),
                    builder: None,
                };
                let resp = c14.send_l1_action(&s14, &action, vault, None)?;
                Ok(json!({
                    "coin": asset.coin,
                    "previous_szi": szi,
                    "closed_size": close_sz,
                    "side": if is_buy { "buy" } else { "sell" },
                    "effective_ioc_price": px_str,
                    "response": resp
                }))
            },
        )
        .annotate(
            "trade_close_position",
            ToolAnnotations::new().title("Fermer position").destructive(true),
        )
}
