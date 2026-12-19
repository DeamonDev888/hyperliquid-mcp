#![forbid(unsafe_code)]
//! Point d'entrée CLI du binaire `hyperliquid-mcp`.

use litemcp::prelude::VERSION;
use litemcp_hyperliquid::build_server;
use litemcp_hyperliquid::client::HyperliquidClient;
use litemcp_hyperliquid::config::AppState;
use std::sync::Arc;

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

    let builder = build_server(state.clone(), client, opts.legacy, opts.announce);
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
