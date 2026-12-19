//! Outils MCP de transferts, retraits bridge Arbitrum, sous-comptes, mode Compte Unifié et Builder Codes.
//! Toutes ces actions exigent le Master Wallet (un Agent Wallet ne peut jamais déplacer de fonds).

use crate::client::HyperliquidClient;
use crate::config::AppState;
use crate::format::normalize_decimal;
use crate::signing::{
    USER_SIGNED_CHAIN_ID_HEX, address_bytes_from_key, format_address, parse_address,
    sign_approve_builder_fee, sign_spot_send, sign_usd_class_transfer, sign_usd_send,
    sign_user_set_abstraction, sign_withdraw3,
};
use crate::wire::{CreateSubAccountAction, SubAccountSpotTransferAction, SubAccountTransferAction};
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
    let s9 = state;
    let c9 = client;

    builder
        .tool_typed(
            "transfer_usd_class",
            "Transfère de l'USDC entre le compte Spot et le compte Perps (bouton Perps <-> Spot). Exige le Master Wallet.",
            zod::object()
                .field("amount", zod::string().min(1).max(32))
                .field("to_perp", zod::boolean())
                .strict(),
            move |args| {
                let amount = normalize_decimal(args["amount"].as_str().unwrap_or(""))?;
                let to_perp = args["to_perp"].as_bool().unwrap_or(true);
                let master = s1.master_signer().map_err(ToolError::invalid_input)?;
                let net = s1.network();
                let nonce = s1.next_nonce();
                let sig =
                    sign_usd_class_transfer(&master, net.is_mainnet(), &amount, to_perp, nonce)
                        .map_err(ToolError::internal)?;
                let action = json!({
                    "type": "usdClassTransfer",
                    "hyperliquidChain": net.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "amount": amount,
                    "toPerp": to_perp,
                    "nonce": nonce
                });
                c1.send_user_signed(net, action, nonce, sig)
            },
        )
        .annotate(
            "transfer_usd_class",
            ToolAnnotations::new().title("Transfert Spot <-> Perps").destructive(true),
        )
        .tool_typed(
            "transfer_usd_send",
            "Envoie de l'USDC en interne sur Hyperliquid L1 vers une autre adresse 0x.... Exige le Master Wallet.",
            zod::object()
                .field("destination", zod::string().min(40).max(44))
                .field("amount", zod::string().min(1).max(32))
                .strict(),
            move |args| {
                let dest_bytes =
                    parse_address(args["destination"].as_str().unwrap_or("")).map_err(ToolError::invalid_input)?;
                let dest = format_address(&dest_bytes);
                let amount = normalize_decimal(args["amount"].as_str().unwrap_or(""))?;
                let master = s2.master_signer().map_err(ToolError::invalid_input)?;
                let net = s2.network();
                let time = s2.next_nonce();
                let sig = sign_usd_send(&master, net.is_mainnet(), &dest, &amount, time)
                    .map_err(ToolError::internal)?;
                let action = json!({
                    "type": "usdSend",
                    "hyperliquidChain": net.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "destination": dest,
                    "amount": amount,
                    "time": time
                });
                c2.send_user_signed(net, action, time, sig)
            },
        )
        .annotate(
            "transfer_usd_send",
            ToolAnnotations::new().title("Envoyer USDC (L1)").destructive(true),
        )
        .tool_typed(
            "transfer_spot_send",
            "Envoie un token Spot (ex: 'HYPE:0x...' ou 'USDC:0x...') vers une autre adresse sur Hyperliquid L1. Exige le Master Wallet.",
            zod::object()
                .field("destination", zod::string().min(40).max(44))
                .field("token", zod::string().min(1).max(80))
                .field("amount", zod::string().min(1).max(32))
                .strict(),
            move |args| {
                let dest_bytes =
                    parse_address(args["destination"].as_str().unwrap_or("")).map_err(ToolError::invalid_input)?;
                let dest = format_address(&dest_bytes);
                let token = args["token"].as_str().unwrap_or("").trim().to_string();
                let amount = normalize_decimal(args["amount"].as_str().unwrap_or(""))?;
                let master = s3.master_signer().map_err(ToolError::invalid_input)?;
                let net = s3.network();
                let time = s3.next_nonce();
                let sig = sign_spot_send(&master, net.is_mainnet(), &dest, &token, &amount, time)
                    .map_err(ToolError::internal)?;
                let action = json!({
                    "type": "spotSend",
                    "hyperliquidChain": net.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "destination": dest,
                    "token": token,
                    "amount": amount,
                    "time": time
                });
                c3.send_user_signed(net, action, time, sig)
            },
        )
        .annotate(
            "transfer_spot_send",
            ToolAnnotations::new().title("Envoyer token Spot").destructive(true),
        )
        .tool_typed(
            "transfer_withdraw",
            "Retire de l'USDC depuis Hyperliquid vers Arbitrum via le bridge officiel (withdraw3). Frais bridge ~$1. Exige le Master Wallet.",
            zod::object()
                .field("destination", zod::string().min(40).max(44))
                .field("amount", zod::string().min(1).max(32))
                .strict(),
            move |args| {
                let dest_bytes =
                    parse_address(args["destination"].as_str().unwrap_or("")).map_err(ToolError::invalid_input)?;
                let dest = format_address(&dest_bytes);
                let amount = normalize_decimal(args["amount"].as_str().unwrap_or(""))?;
                let master = s4.master_signer().map_err(ToolError::invalid_input)?;
                let net = s4.network();
                let time = s4.next_nonce();
                let sig = sign_withdraw3(&master, net.is_mainnet(), &dest, &amount, time)
                    .map_err(ToolError::internal)?;
                let action = json!({
                    "type": "withdraw3",
                    "hyperliquidChain": net.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "destination": dest,
                    "amount": amount,
                    "time": time
                });
                c4.send_user_signed(net, action, time, sig)
            },
        )
        .annotate(
            "transfer_withdraw",
            ToolAnnotations::new().title("Retrait vers Arbitrum").destructive(true),
        )
        .tool_typed(
            "sub_account_create",
            "Crée un nouveau sous-compte Hyperliquid (exige Master Wallet et volume minimal requis par Hyperliquid).",
            zod::object()
                .field("name", zod::string().min(1).max(32))
                .strict(),
            move |args| {
                let name = args["name"].as_str().unwrap_or("").trim().to_string();
                let action = CreateSubAccountAction {
                    kind: "createSubAccount",
                    name,
                };
                c5.send_l1_action_as_master(&s5, &action, None)
            },
        )
        .annotate(
            "sub_account_create",
            ToolAnnotations::new().title("Créer sous-compte"),
        )
        .tool_typed(
            "sub_account_transfer",
            "Transfère de l'USDC entre le compte principal et un sous-compte (is_deposit=true dépose vers le sous-compte, false retire). Exige Master Wallet.",
            zod::object()
                .field("sub_account_user", zod::string().min(40).max(44))
                .field("is_deposit", zod::boolean())
                .field("amount_usd", zod::number().min(0.01))
                .strict(),
            move |args| {
                let sub_bytes = parse_address(args["sub_account_user"].as_str().unwrap_or(""))
                    .map_err(ToolError::invalid_input)?;
                let is_deposit = args["is_deposit"].as_bool().unwrap_or(true);
                let usd = (args["amount_usd"].as_f64().unwrap_or(0.0) * 1_000_000.0).round() as u64;
                let action = SubAccountTransferAction {
                    kind: "subAccountTransfer",
                    sub_account_user: format_address(&sub_bytes),
                    is_deposit,
                    usd,
                };
                c6.send_l1_action_as_master(&s6, &action, None)
            },
        )
        .annotate(
            "sub_account_transfer",
            ToolAnnotations::new().title("Transfert USDC sous-compte").destructive(true),
        )
        .tool_typed(
            "sub_account_spot_transfer",
            "Transfère un token Spot entre le compte principal et un sous-compte. Exige Master Wallet.",
            zod::object()
                .field("sub_account_user", zod::string().min(40).max(44))
                .field("is_deposit", zod::boolean())
                .field("token", zod::string().min(1).max(80))
                .field("amount", zod::string().min(1).max(32))
                .strict(),
            move |args| {
                let sub_bytes = parse_address(args["sub_account_user"].as_str().unwrap_or(""))
                    .map_err(ToolError::invalid_input)?;
                let is_deposit = args["is_deposit"].as_bool().unwrap_or(true);
                let token = args["token"].as_str().unwrap_or("").trim().to_string();
                let amount = normalize_decimal(args["amount"].as_str().unwrap_or(""))?;
                let action = SubAccountSpotTransferAction {
                    kind: "subAccountSpotTransfer",
                    sub_account_user: format_address(&sub_bytes),
                    is_deposit,
                    token,
                    amount,
                };
                c7.send_l1_action_as_master(&s7, &action, None)
            },
        )
        .annotate(
            "sub_account_spot_transfer",
            ToolAnnotations::new().title("Transfert Spot sous-compte").destructive(true),
        )
        .tool_typed(
            "account_set_abstraction",
            "Change le mode de compte Hyperliquid ('unifiedAccount', 'portfolioMargin' ou 'disabled' pour Manual). Exige Master Wallet.",
            zod::object()
                .field(
                    "abstraction",
                    zod::enumeration(&["unifiedAccount", "portfolioMargin", "disabled"]),
                )
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let abstraction = args["abstraction"].as_str().unwrap_or("unifiedAccount");
                let master = s8.master_signer().map_err(ToolError::invalid_input)?;
                let user_bytes = match args.get("user").and_then(Value::as_str) {
                    Some(u) => parse_address(u).map_err(ToolError::invalid_input)?,
                    None => address_bytes_from_key(&master),
                };
                let net = s8.network();
                let nonce = s8.next_nonce();
                let sig = sign_user_set_abstraction(
                    &master,
                    net.is_mainnet(),
                    &user_bytes,
                    abstraction,
                    nonce,
                )
                .map_err(ToolError::internal)?;
                let action = json!({
                    "type": "userSetAbstraction",
                    "hyperliquidChain": net.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "user": format_address(&user_bytes),
                    "abstraction": abstraction,
                    "nonce": nonce
                });
                c8.send_user_signed(net, action, nonce, sig)
            },
        )
        .annotate(
            "account_set_abstraction",
            ToolAnnotations::new().title("Changer mode de compte (Unifié/Manuel)"),
        )
        .tool_typed(
            "builder_approve_fee",
            "Approuve un Builder Code et son taux de frais maximum (ex: '0.01%'). Exige Master Wallet.",
            zod::object()
                .field("builder", zod::string().min(40).max(44))
                .field("max_fee_rate", zod::string().min(1).max(16))
                .strict(),
            move |args| {
                let builder_bytes = parse_address(args["builder"].as_str().unwrap_or(""))
                    .map_err(ToolError::invalid_input)?;
                let max_fee_rate = args["max_fee_rate"].as_str().unwrap_or("0.01%").trim();
                let master = s9.master_signer().map_err(ToolError::invalid_input)?;
                let net = s9.network();
                let nonce = s9.next_nonce();
                let sig = sign_approve_builder_fee(
                    &master,
                    net.is_mainnet(),
                    max_fee_rate,
                    &builder_bytes,
                    nonce,
                )
                .map_err(ToolError::internal)?;
                let action = json!({
                    "type": "approveBuilderFee",
                    "hyperliquidChain": net.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "maxFeeRate": max_fee_rate,
                    "builder": format_address(&builder_bytes),
                    "nonce": nonce
                });
                c9.send_user_signed(net, action, nonce, sig)
            },
        )
        .annotate(
            "builder_approve_fee",
            ToolAnnotations::new().title("Approuver Builder Fee"),
        )
}
