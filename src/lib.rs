#![forbid(unsafe_code)]
//! # litemcp-hyperliquid
//!
//! Bibliothèque et serveur MCP Rust complet pour **Hyperliquid** basé sur
//! [`litemcp`], avec intégration native **MCP Control** (`.announce()`,
//! `.anti_zombie()`, plage de ports `23080..=23099`).
//!
//! ## Organisation des modules
//! - [`config`] : réseau (`Mainnet`/`Testnet`), état des wallets (`Zeroizing`), nonces monotones ;
//! - [`signing`] : signature cryptographique EIP-712 + MessagePack (L1 & User-Signed) ;
//! - [`format`] : normalisation des prix/tailles selon les règles de tick Hyperliquid ;
//! - [`wire`] : structures wire L1 canoniques (ordre MessagePack garanti) ;
//! - [`client`] : client HTTP synchrone `/info`, `/exchange`, `stats-data` et résolution d'actifs ;
//! - [`tools`] : enregistrement des 64 outils MCP et de la ressource `hyperliquid://status`.

pub mod client;
pub mod config;
pub mod format;
pub mod signing;
pub mod tools;
pub mod wire;

use crate::client::HyperliquidClient;
use crate::config::AppState;
use litemcp::prelude::*;
use std::sync::Arc;
use std::time::Duration;

/// Nombre exact d'outils MCP exposés (utilisé par les tests d'anti-régression).
pub const EXPECTED_TOOL_COUNT: usize = 64;

/// Construit un [`ServerBuilder`] configuré avec les 64 outils Hyperliquid et la ressource de statut.
#[must_use]
pub fn build_server(
    state: Arc<AppState>,
    client: Arc<HyperliquidClient>,
    legacy: bool,
    announce: bool,
) -> ServerBuilder {
    let mut builder = ServerBuilder::new("hyperliquid", env!("CARGO_PKG_VERSION"))
        .anti_zombie()
        .tool_timeout(Duration::from_secs(30))
        .legacy(legacy)
        .on_call(|event| {
            eprintln!(
                "[hyperliquid-mcp] {} {} -> {:?} ({:?})",
                event.method,
                event.name.unwrap_or("-"),
                event.status,
                event.duration
            );
        });

    if announce {
        builder = builder.announce();
    }

    tools::register_all(builder, state, client)
}
