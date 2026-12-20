# hyperliquid-mcp — Agent Execution Guide (Windows, macOS, Linux)

> Machine-readable quickstart for AI agents, trading bots, and automation scripts.
> Version: v0.2.3
> Repository: https://github.com/DeamonDev888/hyperliquid-mcp
> Full README (rendered): https://github.com/DeamonDev888/hyperliquid-mcp#readme
> Full README (raw Markdown for agents): https://raw.githubusercontent.com/DeamonDev888/hyperliquid-mcp/main/README.md
> Web Docs (GitHub Pages): https://deamondev888.github.io/hyperliquid-mcp/
> Crates.io: https://crates.io/crates/litemcp-hyperliquid
> Releases: https://github.com/DeamonDev888/hyperliquid-mcp/releases/latest
> Transport: Streamable HTTP stateless JSON-RPC (`POST http://127.0.0.1:<port>/mcp`)
> Default port range: 23080..=23099 (auto-announced to MCP Control in `%TEMP%/litemcp-registry/hyperliquid.json`)
> Protocol: MCP 2026-07-28 (strict by default) or MCP 2025-11-25 (`--legacy`)

## 1. Install on Any OS

### Windows (PowerShell)
```powershell
# Option A: Prebuilt binary (no Rust required)
Invoke-WebRequest -Uri "https://github.com/DeamonDev888/hyperliquid-mcp/releases/latest/download/hyperliquid-mcp-windows-x86_64.exe" -OutFile "hyperliquid-mcp.exe"
.\hyperliquid-mcp.exe

# Option B: Cargo
cargo install litemcp-hyperliquid
hyperliquid-mcp
```

### macOS (Apple Silicon / Intel)
```bash
# Option A: Prebuilt binary (Apple Silicon arm64)
curl -fsSL -o hyperliquid-mcp "https://github.com/DeamonDev888/hyperliquid-mcp/releases/latest/download/hyperliquid-mcp-macos-aarch64"
chmod +x hyperliquid-mcp
./hyperliquid-mcp

# For Intel macOS, use hyperliquid-mcp-macos-x86_64 instead.

# Option B: Cargo
cargo install litemcp-hyperliquid
hyperliquid-mcp
```

### Linux (x86_64)
```bash
# Option A: Prebuilt binary
curl -fsSL -o hyperliquid-mcp "https://github.com/DeamonDev888/hyperliquid-mcp/releases/latest/download/hyperliquid-mcp-linux-x86_64"
chmod +x hyperliquid-mcp
./hyperliquid-mcp

# Option B: Cargo
cargo install litemcp-hyperliquid
hyperliquid-mcp
```

## 2. CLI Flags & Environment Variables

Flags:
- `--port <PORT>` : bind `127.0.0.1:<PORT>` (default: first free port in `23080..=23099`)
- `--bind <HOST:PORT>` : explicit bind address
- `--testnet` : start on Hyperliquid Testnet (`https://api.hyperliquid-testnet.xyz`)
- `--legacy` : enable MCP 2025-11-25 compatibility (`initialize`/`ping`, optional headers)
- `--no-announce` : disable MCP Control registry announcement

Environment variables (all optional; wallets can also be connected dynamically via `wallet_*` tools):
- `HYPERLIQUID_NETWORK=mainnet|testnet`
- `HYPERLIQUID_ACCOUNT_ADDRESS=0x...` (master public address for `/info`)
- `HYPERLIQUID_AGENT_PRIVATE_KEY=0x...` (API/Agent wallet key — trading only, cannot withdraw)
- `HYPERLIQUID_PRIVATE_KEY=0x...` (Master wallet key — full control including withdrawals/transfers/staking)
- `HYPERLIQUID_VAULT_ADDRESS=0x...` (optional default sub-account or vault context)

## 3. Calling Tools Over HTTP (100% Universal — Python / TS / Rust / cURL)

Endpoint: `POST http://127.0.0.1:23080/mcp`
Required headers (strict mode):
- `Content-Type: application/json`
- `Accept: application/json`
- `MCP-Protocol-Version: 2026-07-28`
- `Mcp-Method: tools/call` (or `tools/list`, `server/discover`)
- `Mcp-Name: <tool_name>` (required when `Mcp-Method` is `tools/call`)

Example cURL (discover tools):
```bash
curl -sS -X POST http://127.0.0.1:23080/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json" \
  -H "MCP-Protocol-Version: 2026-07-28" \
  -H "Mcp-Method: tools/list" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}'
```

Example cURL (call `market_all_mids`):
```bash
curl -sS -X POST http://127.0.0.1:23080/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json" \
  -H "MCP-Protocol-Version: 2026-07-28" \
  -H "Mcp-Method: tools/call" \
  -H "Mcp-Name: market_all_mids" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"market_all_mids","arguments":{"coins":["BTC","ETH","HYPE"]},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}'
```

## 4. Recommended Agent Workflow

1. Call `wallet_status` to check active network and wallet state.
2. For read-only monitoring: call `wallet_connect_readonly` with `{"address":"0x..."}`.
3. For safe trading: call `wallet_connect_private_key` with `{"private_key":"0x...","role":"agent","account_address":"0x..."}` or generate a new agent via `wallet_generate_agent` + `wallet_approve_agent`.
4. Read unified/perps/spot balances via `account_summary` (automatically handles Unified Account via `userAbstraction` + `spotClearinghouseState`).
5. Trade via `trade_market_order`, `trade_limit_order`, `trade_trigger_order`, `trade_scale_orders`, `trade_twap_order`, `trade_update_leverage`, `trade_close_position`, `trade_cancel_all_orders`.
   - Prices/sizes must be plain non-negative decimals (e.g. `"50000"`, `"0.01"`; scientific notation like `"1e5"` is rejected locally).
   - `market_resolve_asset` accepts case-insensitive perp symbols/suffixes (`BTC`, `btc-usdc`, `ETH-PERP`), spot pairs (`PURR/USDC`, `@107`), and numeric asset IDs (`0`, `10000+spot_index`).
   - Setting a vault/sub-account via `wallet_set_vault` automatically applies to both reads and L1 actions in `trade_cancel_all_orders` and `trade_close_position`.
   - Inspect Level 2 order book depth via `market_l2_book` (`{"coin":"BTC","n_sig_figs":5}`): returns `levels[0]` (Bids) and `levels[1]` (Asks), each entry with `{px, sz, n}`.

## 5. Complete Tool List (64 Tools)

Wallet (9): wallet_status, wallet_set_network, wallet_connect_readonly, wallet_connect_private_key, wallet_generate_agent, wallet_approve_agent, wallet_list_agents, wallet_set_vault, wallet_disconnect
Market (10): market_meta, market_spot_meta, market_all_mids, market_l2_book, market_candles, market_recent_trades, market_funding_history, market_predicted_fundings, market_perp_dexs, market_resolve_asset
Account (12): account_summary, account_positions, account_open_orders, account_order_status, account_fills, account_funding_payments, account_portfolio_history, account_fees, account_rate_limit, account_ledger_updates, account_twap_history, account_sub_accounts
Trading (14): trade_market_order, trade_limit_order, trade_trigger_order, trade_scale_orders, trade_modify_order, trade_cancel_order, trade_cancel_by_cloid, trade_cancel_all_orders, trade_schedule_cancel, trade_update_leverage, trade_update_isolated_margin, trade_twap_order, trade_twap_cancel, trade_close_position
Transfers & Sub-Accounts (9): transfer_usd_class, transfer_usd_send, transfer_spot_send, transfer_withdraw, sub_account_create, sub_account_transfer, sub_account_spot_transfer, account_set_abstraction, builder_approve_fee
DeFi & Raw (10): vault_list, vault_details, vault_user_equities, vault_transfer, staking_summary, staking_delegations, staking_rewards, staking_delegate, leaderboard_get, hyperliquid_raw_info
Resource (1): hyperliquid://status

## 6. Where to Read the Full README & Documentation

When you need full client snippets (Python, TypeScript/Node.js, Rust), leverage/margin tier tables, security model details, MCP Control integration screenshots, or changelog notes, consult the README:

- **GitHub README (rendered):** https://github.com/DeamonDev888/hyperliquid-mcp#readme
- **GitHub README (raw Markdown — best for `curl`/fetch by agents):** https://raw.githubusercontent.com/DeamonDev888/hyperliquid-mcp/main/README.md
- **Local repository path (if cloned):** `README.md` at the repository root (screenshots in `docs/assets/`)
- **Interactive Web Guide (GitHub Pages):** https://deamondev888.github.io/hyperliquid-mcp/
