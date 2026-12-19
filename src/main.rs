#![forbid(unsafe_code)]
//! Serveur MCP Rust complet pour Hyperliquid basé sur `litemcp`.
//!
//! Annoncé nativement dans MCP Control (`.announce()` + `.anti_zombie()`),
//! port automatique dans la tranche LiteMCP `23080..=23099` (ou `--port` / `--bind`).

mod client;
mod config;
mod signing;
mod tools;

use crate::client::HyperliquidClient;
use crate::config::AppState;
use litemcp::prelude::*;
use std::sync::Arc;
use std::time::Duration;

struct CliOptions {
    bind: Option<String>,
    testnet: bool,
    legacy: bool,
    announce: bool,
}

fn parse_cli() -> CliOptions {
    let mut opts = CliOptions {
        bind: None,
        testnet: false,
        legacy: false,
        announce: true,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bind" => {
                if let Some(val) = args.next() {
                    opts.bind = Some(val);
                }
            }
            "--port" => {
                if let Some(val) = args.next() {
                    opts.bind = Some(format!("127.0.0.1:{val}"));
                }
            }
            "--testnet" => opts.testnet = true,
            "--legacy" => opts.legacy = true,
            "--no-announce" => opts.announce = false,
            "-h" | "--help" => {
                println!(
                    "hyperliquid-mcp {} (LiteMCP {VERSION})\n\n\
                     USAGE:\n  hyperliquid-mcp [OPTIONS]\n\n\
                     OPTIONS:\n  \
                       --port <PORT>    Bind on 127.0.0.1:<PORT> (default: LiteMCP range 23080-23099)\n  \
                       --bind <ADDR>    Explicit bind address (e.g. 127.0.0.1:23085)\n  \
                       --testnet        Start on Hyperliquid Testnet instead of Mainnet\n  \
                       --legacy         Enable MCP legacy 2025-11-25 profile\n  \
                       --no-announce    Disable MCP Control registry announcement\n\n\
                     ENV VARS (optional — wallets can also be connected dynamically via MCP tools):\n  \
                       HYPERLIQUID_NETWORK            mainnet | testnet\n  \
                       HYPERLIQUID_ACCOUNT_ADDRESS    0x... master public address\n  \
                       HYPERLIQUID_PRIVATE_KEY        0x... master private key\n  \
                       HYPERLIQUID_AGENT_PRIVATE_KEY  0x... agent/API wallet private key\n  \
                       HYPERLIQUID_VAULT_ADDRESS      0x... default vault/sub-account context",
                    env!("CARGO_PKG_VERSION")
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    opts
}

fn main() -> std::io::Result<()> {
    let opts = parse_cli();
    let state = Arc::new(AppState::from_env(opts.testnet));
    let client = Arc::new(HyperliquidClient::new());

    let mut builder = ServerBuilder::new("hyperliquid", env!("CARGO_PKG_VERSION"))
        .anti_zombie()
        .tool_timeout(Duration::from_secs(30))
        .legacy(opts.legacy)
        .on_call(|event| {
            eprintln!(
                "[hyperliquid-mcp] {} {} -> {:?} ({:?})",
                event.method,
                event.name.unwrap_or("-"),
                event.status,
                event.duration
            );
        });

    if opts.announce {
        builder = builder.announce();
    }

    builder = tools::register_all(builder, state.clone(), client);

    let bound = match opts.bind {
        Some(ref addr) => builder.bind(addr)?,
        None => builder.bind_default()?,
    };

    let status = state.status();
    eprintln!(
        "hyperliquid-mcp v{} (LiteMCP {VERSION}) listening on http://{}/mcp | network={:?} | wallet={} | signer={} | announce={}",
        env!("CARGO_PKG_VERSION"),
        bound.local_addr()?,
        status.network,
        status.account_address.as_deref().unwrap_or("none"),
        status.active_trading_signer,
        opts.announce
    );

    bound.serve()
}
