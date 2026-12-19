//! Outils MCP de gestion de wallet, réseau et Agent Wallets (API Wallets).

use crate::client::HyperliquidClient;
use crate::config::{AppState, Network};
use crate::signing::{
    USER_SIGNED_CHAIN_ID_HEX, address_from_key, format_address, generate_random_key,
    parse_address, sign_approve_agent,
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
    let s2 = state.clone();
    let s3 = state.clone();
    let s4 = state.clone();
    let s5 = state.clone();
    let s6 = state.clone();
    let c6 = client.clone();
    let s7 = state.clone();
    let c7 = client.clone();
    let s8 = state.clone();
    let s9 = state;

    builder
        .tool_typed(
            "wallet_status",
            "Affiche l'état courant du wallet connecté (réseau Mainnet/Testnet, adresse principale, présence des clés Master/Agent, vault actif). Ne révèle jamais les clés privées.",
            zod::object().strict(),
            move |_args| {
                let status = s1.status();
                serde_json::to_value(status).map_err(|e| ToolError::internal(e.to_string()))
            },
        )
        .annotate(
            "wallet_status",
            ToolAnnotations::new().title("Statut Wallet").read_only(true).idempotent(true),
        )
        .tool_typed(
            "wallet_set_network",
            "Bascule entre Hyperliquid Mainnet et Testnet.",
            zod::object()
                .field("network", zod::enumeration(&["mainnet", "testnet"]))
                .strict(),
            move |args| {
                let net_str = args["network"].as_str().unwrap_or("mainnet");
                let net = Network::parse(net_str).map_err(ToolError::invalid_input)?;
                let status = s2.set_network(net);
                serde_json::to_value(status).map_err(|e| ToolError::internal(e.to_string()))
            },
        )
        .annotate(
            "wallet_set_network",
            ToolAnnotations::new().title("Changer de réseau").idempotent(true),
        )
        .tool_typed(
            "wallet_connect_readonly",
            "Connecte une adresse Ethereum publique (0x...) en lecture seule pour consulter soldes, positions, ordres et historiques sans clé privée.",
            zod::object()
                .field("address", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let addr = args["address"].as_str().unwrap_or("");
                let status = s3
                    .connect_readonly(addr)
                    .map_err(ToolError::invalid_input)?;
                serde_json::to_value(status).map_err(|e| ToolError::internal(e.to_string()))
            },
        )
        .annotate(
            "wallet_connect_readonly",
            ToolAnnotations::new().title("Connecter Wallet (lecture seule)").idempotent(true),
        )
        .tool_typed(
            "wallet_connect_private_key",
            "Connecte une clé privée EVM en mémoire (Zeroizing) en tant que 'agent' (trading sécurisé sans retrait) ou 'master' (gestion complète). Optionnellement, précise account_address (obligatoire si tu connectes un agent seul).",
            zod::object()
                .field("private_key", zod::string().min(64).max(68))
                .opt("role", zod::enumeration(&["agent", "master"]))
                .opt("account_address", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let pk = args["private_key"].as_str().unwrap_or("");
                let role = args.get("role").and_then(Value::as_str).unwrap_or("agent");
                let acc = args.get("account_address").and_then(Value::as_str);
                let status = s4
                    .connect_private_key(pk, role, acc)
                    .map_err(ToolError::invalid_input)?;
                serde_json::to_value(status).map_err(|e| ToolError::internal(e.to_string()))
            },
        )
        .annotate(
            "wallet_connect_private_key",
            ToolAnnotations::new().title("Connecter Clé Privée"),
        )
        .tool_typed(
            "wallet_generate_agent",
            "Génère un nouvel Agent Wallet (paire de clés secp256k1 via CSPRNG OS) et le charge comme signer de trading actif. Retourne son adresse (et sa clé privée si expose_private_key=true pour sauvegarde). Pense ensuite à l'approuver avec wallet_approve_agent ou via app.hyperliquid.xyz/API.",
            zod::object()
                .opt("expose_private_key", zod::boolean())
                .strict(),
            move |args| {
                let expose = args
                    .get("expose_private_key")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let (key, hex_key) = generate_random_key().map_err(ToolError::internal)?;
                let agent_addr = address_from_key(&key);
                let status = s5
                    .connect_private_key(&hex_key, "agent", None)
                    .map_err(ToolError::internal)?;
                let mut out = json!({
                    "agent_address": agent_addr,
                    "status": status,
                    "next_step": "Call wallet_approve_agent (requires master key) or approve this address on https://app.hyperliquid.xyz/API to enable trading."
                });
                if expose {
                    out["private_key"] = Value::String(hex_key);
                }
                Ok(out)
            },
        )
        .annotate(
            "wallet_generate_agent",
            ToolAnnotations::new().title("Générer Agent Wallet"),
        )
        .tool_typed(
            "wallet_approve_agent",
            "Approuve on-chain un Agent Wallet (API Wallet) sur Hyperliquid via le Master Wallet connecté. Si agent_address est omis, utilise l'Agent Wallet actuellement chargé.",
            zod::object()
                .opt("agent_address", zod::string().min(40).max(44))
                .opt("agent_name", zod::string().max(64))
                .strict(),
            move |args| {
                let master = s6.master_signer().map_err(ToolError::invalid_input)?;
                let agent_str = match args.get("agent_address").and_then(Value::as_str) {
                    Some(a) => a.to_string(),
                    None => s6.status().agent_address.ok_or_else(|| {
                        ToolError::invalid_input(
                            "No agent_address provided and no agent wallet loaded. Call wallet_generate_agent first.",
                        )
                    })?,
                };
                let agent_bytes = parse_address(&agent_str).map_err(ToolError::invalid_input)?;
                let agent_formatted = format_address(&agent_bytes);
                let agent_name = args
                    .get("agent_name")
                    .and_then(Value::as_str)
                    .unwrap_or("hyperliquid-mcp");
                let network = s6.network();
                let nonce = s6.next_nonce();
                let sig = sign_approve_agent(
                    &master,
                    network.is_mainnet(),
                    &agent_bytes,
                    agent_name,
                    nonce,
                )
                .map_err(ToolError::internal)?;

                let mut action = json!({
                    "type": "approveAgent",
                    "hyperliquidChain": network.chain_name(),
                    "signatureChainId": USER_SIGNED_CHAIN_ID_HEX,
                    "agentAddress": agent_formatted,
                    "nonce": nonce,
                });
                if !agent_name.is_empty() {
                    action["agentName"] = Value::String(agent_name.to_string());
                }
                c6.send_user_signed(network, action, nonce, sig)
            },
        )
        .annotate(
            "wallet_approve_agent",
            ToolAnnotations::new().title("Approuver Agent Wallet"),
        )
        .tool_typed(
            "wallet_list_agents",
            "Liste tous les Agent Wallets (extraAgents) actuellement approuvés pour un compte Hyperliquid.",
            zod::object()
                .opt("user", zod::string().min(40).max(44))
                .strict(),
            move |args| {
                let user = s7
                    .resolve_user_address(args.get("user").and_then(Value::as_str))
                    .map_err(ToolError::invalid_input)?;
                c7.info(s7.network(), json!({ "type": "extraAgents", "user": user }))
            },
        )
        .annotate(
            "wallet_list_agents",
            ToolAnnotations::new().title("Lister Agent Wallets").read_only(true),
        )
        .tool_typed(
            "wallet_set_vault",
            "Définit ou efface le contexte vault / sous-compte (vaultAddress) utilisé par défaut pour les ordres L1. Passer une chaîne vide ou omettre pour revenir au compte principal.",
            zod::object()
                .opt("vault_address", zod::string().max(44))
                .strict(),
            move |args| {
                let vault = args.get("vault_address").and_then(Value::as_str);
                let status = s8
                    .set_vault_address(vault)
                    .map_err(ToolError::invalid_input)?;
                serde_json::to_value(status).map_err(|e| ToolError::internal(e.to_string()))
            },
        )
        .annotate(
            "wallet_set_vault",
            ToolAnnotations::new().title("Définir contexte Vault/Sous-compte").idempotent(true),
        )
        .tool_typed(
            "wallet_disconnect",
            "Déconnecte le wallet courant et efface toutes les clés privées de la mémoire (Zeroizing).",
            zod::object().strict(),
            move |_args| {
                let status = s9.disconnect();
                serde_json::to_value(status).map_err(|e| ToolError::internal(e.to_string()))
            },
        )
        .annotate(
            "wallet_disconnect",
            ToolAnnotations::new().title("Déconnecter Wallet").idempotent(true),
        )
}
