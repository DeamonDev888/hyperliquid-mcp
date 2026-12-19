//! Enregistrement centralisé de tous les outils et ressources MCP Hyperliquid.

pub mod account;
pub mod defi;
pub mod market;
pub mod trading;
pub mod transfers;
pub mod wallet;

use crate::client::HyperliquidClient;
use crate::config::AppState;
use litemcp::prelude::*;
use std::sync::Arc;

/// Enregistre l'ensemble des 64 outils Hyperliquid et la ressource `hyperliquid://status`.
pub fn register_all(
    builder: ServerBuilder,
    state: Arc<AppState>,
    client: Arc<HyperliquidClient>,
) -> ServerBuilder {
    let status_state = state.clone();
    let b = builder.resource(
        "hyperliquid://status",
        "hyperliquid-status",
        "État courant du serveur MCP Hyperliquid (réseau, wallet connecté, signer actif)",
        move || {
            let status = status_state.status();
            let text = serde_json::to_string_pretty(&status).map_err(|e| e.to_string())?;
            Ok(litemcp::protocol::ResourceContents {
                uri: "hyperliquid://status".to_string(),
                mime_type: Some("application/json".to_string()),
                text,
            })
        },
    );
    let b = wallet::register(b, state.clone(), client.clone());
    let b = market::register(b, state.clone(), client.clone());
    let b = account::register(b, state.clone(), client.clone());
    let b = trading::register(b, state.clone(), client.clone());
    let b = transfers::register(b, state.clone(), client.clone());
    defi::register(b, state, client)
}
