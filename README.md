<p align="center">
  <a href="https://deamondev888.github.io/hyperliquid-mcp/">
    <img src="https://raw.githubusercontent.com/DeamonDev888/hyperliquid-mcp/main/docs/assets/banner.svg" alt="hyperliquid-mcp — Serveur MCP Rust pour Hyperliquid" width="100%" />
  </a>
</p>

<p align="center">
  <a href="https://crates.io/crates/litemcp-hyperliquid"><img src="https://img.shields.io/crates/v/litemcp-hyperliquid.svg?style=flat-square&color=50e3c2" alt="Crates.io" /></a>
  <a href="#licence"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-38bdf8?style=flat-square" alt="License" /></a>
  <a href="https://deamondev888.github.io/hyperliquid-mcp/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-00d4aa?style=flat-square" alt="GitHub Pages" /></a>
  <a href="https://deamondev888.github.io/hyperliquid-mcp/skill.md"><img src="https://img.shields.io/badge/agent-skill.md-50e3c2?style=flat-square" alt="Agent Skill" /></a>
  <a href="https://github.com/DeamonDev888/mcp-control"><img src="https://img.shields.io/badge/MCP%20Control-Ready-f5b942?style=flat-square" alt="MCP Control" /></a>
</p>

**Serveur MCP Rust complet, ultra-léger et universel pour [Hyperliquid](https://app.hyperliquid.xyz/)** — propulsé par **[LiteMCP](https://github.com/DeamonDev888/litemcp)** et nativement visible dans **[MCP Control](https://github.com/DeamonDev888/mcp-control)**.

- **64 outils MCP** couvrant 100 % de Hyperliquid : Wallet & Agent Wallets, Market Data (Perps, Spot, HIP-3), Compte Unifié (`Unified Account`), Trading (Market, Limit, TP/SL, Scale, TWAP, Levier, Marge isolée, Dead Man's Switch), Transferts, Retraits Bridge Arbitrum, Sous-comptes, Vaults, Staking HYPE et Leaderboard.
- **Zéro runtime async, zéro `unsafe`** : transport HTTP Streamable stateless (`POST /mcp`), signature **EIP-712 + MessagePack** native en Rust (`k256` + `tiny-keccak` + `rmp-serde`), effacement mémoire des clés (`zeroize`).
- **100 % compatible avec tous vos scripts, bots et agents de trading existants** en **Python**, **TypeScript/Node.js**, **Rust**, Go, C#, cURL ou tout assistant IA (Claude, Cursor, Hermes, Swarm Control).

🌐 **Guide Web Multi-OS** : **<https://deamondev888.github.io/hyperliquid-mcp/>**  
🤖 **Skill direct pour agents IA (`skill.md`)** : **<https://deamondev888.github.io/hyperliquid-mcp/skill.md>** (prêt à charger dans un agent ou un essaim Swarm Control pour installer et exécuter le serveur sur Windows, macOS ou Linux)

---

## Aperçu dans MCP Control

<p align="center">
  <a href="https://github.com/DeamonDev888/mcp-control">
    <img src="https://img.shields.io/badge/Ouvrir%20MCP%20Control-Installation%20en%201%20clic-50e3c2?style=for-the-badge" alt="Ouvrir MCP Control" />
  </a>
</p>

<p align="center">
  <strong>Installation en 1 clic depuis le catalogue MCP Control</strong><br/><br/>
  <a href="https://github.com/DeamonDev888/mcp-control" title="Installer Hyperliquid MCP avec MCP Control">
    <img src="https://raw.githubusercontent.com/DeamonDev888/hyperliquid-mcp/main/docs/assets/mcp-control-catalog.png" alt="Installation Hyperliquid MCP dans le catalogue MCP Control" />
  </a>
</p>

<p align="center">
  <strong>Détection automatique dans le tableau de bord MCP Control</strong><br/><br/>
  <a href="https://github.com/DeamonDev888/mcp-control" title="Voir Hyperliquid MCP dans MCP Control">
    <img src="https://raw.githubusercontent.com/DeamonDev888/hyperliquid-mcp/main/docs/assets/mcp-control-panel.png" alt="Hyperliquid MCP dans le tableau de bord MCP Control" />
  </a>
</p>

<p align="center">
  <strong>Serveur actif — <code>64 outils</code> · <code>2ms</code> · <code>LiteMCP</code></strong><br/><br/>
  <a href="https://github.com/DeamonDev888/mcp-control" title="Gérer Hyperliquid MCP dans MCP Control">
    <img src="https://raw.githubusercontent.com/DeamonDev888/hyperliquid-mcp/main/docs/assets/mcp-control-card.png" alt="Carte serveur actif Hyperliquid MCP (LiteMCP, 64 outils)" />
  </a>
</p>

---

## Architecture

<p align="center">
  <img src="https://raw.githubusercontent.com/DeamonDev888/hyperliquid-mcp/main/docs/assets/architecture.svg" alt="Architecture hyperliquid-mcp : Clients → LiteMCP → Hyperliquid L1" width="100%" />
</p>

---

## Installation (Windows, macOS, Linux)

### Option 1 — Via Cargo (crates.io)

```bash
cargo install litemcp-hyperliquid
```

### Option 2 — Binaires précompilés (GitHub Releases, 3 OS)

Téléchargez le binaire directement depuis la [dernière release GitHub](https://github.com/DeamonDev888/hyperliquid-mcp/releases/latest) :

| OS | Architecture | Fichier |
|---|---|---|
| **Windows** | `x86_64` | `hyperliquid-mcp-windows-x86_64.exe` |
| **macOS** | Apple Silicon (`arm64`) | `hyperliquid-mcp-macos-aarch64` |
| **macOS** | Intel (`x86_64`) | `hyperliquid-mcp-macos-x86_64` |
| **Linux** | `x86_64` | `hyperliquid-mcp-linux-x86_64` |

### Option 3 — Depuis les sources

```bash
git clone https://github.com/DeamonDev888/hyperliquid-mcp.git
cd hyperliquid-mcp
cargo build --release
```

---

## Démarrage rapide

```bash
# Mainnet — port automatique dans la tranche LiteMCP (23080..=23099) + annonce MCP Control
hyperliquid-mcp

# Testnet sur un port fixe
hyperliquid-mcp --testnet --port 23085

# Profil legacy MCP 2025-11-25 (pour clients MCP plus anciens)
hyperliquid-mcp --port 23085 --legacy
```

Au démarrage, le serveur :
1. écoute sur `http://127.0.0.1:<port>/mcp` (premier port libre de `23080..=23099` par défaut),
2. écrit son annonce dans `%TEMP%/litemcp-registry/hyperliquid.json` (ou `$TMPDIR/litemcp-registry/hyperliquid.json`) pour apparaître automatiquement dans **MCP Control** (Start/Stop/Autoboot natifs).

### Variables d'environnement (optionnelles)

Vous pouvez pré-charger un wallet au lancement **ou** le connecter dynamiquement à chaud via les outils `wallet_*` :

| Variable | Description |
|---|---|
| `HYPERLIQUID_NETWORK` | `mainnet` (défaut) ou `testnet` |
| `HYPERLIQUID_ACCOUNT_ADDRESS` | Adresse publique principale `0x...` (requise pour `/info`) |
| `HYPERLIQUID_AGENT_PRIVATE_KEY` | Clé privée **Agent Wallet / API Wallet** (recommandé : trading sans droit de retrait) |
| `HYPERLIQUID_PRIVATE_KEY` | Clé privée **Master Wallet** (optionnelle : retraits, transferts, staking, `approveAgent`) |
| `HYPERLIQUID_VAULT_ADDRESS` | Adresse d'un vault ou sous-compte par défaut |

---

## Brancher le MCP sur vos scripts, bots & agents de trading existants

Parce que `hyperliquid-mcp` expose un simple endpoint HTTP JSON-RPC stateless (`POST http://127.0.0.1:23080/mcp`), **vous n'avez besoin d'aucun SDK MCP lourd ni de réécrire votre architecture**. N'importe quel script ou algorithme de trading existant peut appeler Hyperliquid en quelques lignes HTTP — le serveur s'occupe de la signature EIP-712, du MessagePack, des nonces monotones, de la résolution Perps/Spot, du formatage des ticks et du Compte Unifié.

### En-têtes HTTP (protocole MCP `2026-07-28`)

```http
POST http://127.0.0.1:23080/mcp
Content-Type: application/json
Accept: application/json
MCP-Protocol-Version: 2026-07-28
Mcp-Method: tools/call
Mcp-Name: market_all_mids
```

*(Si votre script utilise un client MCP 2025-11-25 sans ces en-têtes, lancez simplement `hyperliquid-mcp --legacy`.)*

---

<details>
<summary><strong>1. Python</strong> — bot / algo / backtest / LangChain / CrewAI (0 dépendance crypto)</summary>

Fonctionne avec la stdlib ou `requests` / `httpx`, 0 dépendance crypto côté Python :

```python
import requests

class HyperliquidMCP:
    def __init__(self, url: str = "http://127.0.0.1:23080/mcp"):
        self.url = url
        self._id = 0

    def call(self, tool: str, arguments: dict | None = None) -> dict:
        self._id += 1
        payload = {
            "jsonrpc": "2.0",
            "id": self._id,
            "method": "tools/call",
            "params": {
                "name": tool,
                "arguments": arguments or {},
                "_meta": {
                    "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                    "io.modelcontextprotocol/clientCapabilities": {},
                },
            },
        }
        headers = {
            "Content-Type": "application/json",
            "Accept": "application/json",
            "MCP-Protocol-Version": "2026-07-28",
            "Mcp-Method": "tools/call",
            "Mcp-Name": tool,
        }
        resp = requests.post(self.url, json=payload, headers=headers, timeout=30)
        resp.raise_for_status()
        data = resp.json()
        if "error" in data:
            raise RuntimeError(f"MCP error: {data['error']}")
        result = data["result"]
        if result.get("isError"):
            raise RuntimeError(f"Tool error: {result.get('structuredContent', result)}")
        return result["structuredContent"]

# Exemple dans un bot de trading existant
hl = HyperliquidMCP("http://127.0.0.1:23080/mcp")

# 1. Prix temps réel
mids = hl.call("market_all_mids", {"coins": ["BTC", "ETH", "HYPE"]})
print("Prix mid:", mids)

# 2. Résumé compte (gère automatiquement Compte Unifié + Perps + Spot)
summary = hl.call("account_summary")
print("Mode compte:", summary["account_mode"])

# 3. Placer un ordre limite avec TP et SL
order = hl.call("trade_limit_order", {
    "coin": "BTC",
    "is_buy": True,
    "price": "46500",
    "size": "0.01",
    "tif": "Gtc",
    "take_profit_px": "49000",
    "stop_loss_px": "45500",
})
print("Ordre:", order)
```

</details>

<details>
<summary><strong>2. TypeScript / Node.js</strong> — Bun, Deno, Next.js, bots JS/TS (<code>fetch</code> natif)</summary>

Zéro dépendance externe (utilise `fetch` natif) :

```ts
export class HyperliquidMCP {
  private id = 0;
  constructor(private readonly url = "http://127.0.0.1:23080/mcp") {}

  async call<T = unknown>(tool: string, args: Record<string, unknown> = {}): Promise<T> {
    const res = await fetch(this.url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "Accept": "application/json",
        "MCP-Protocol-Version": "2026-07-28",
        "Mcp-Method": "tools/call",
        "Mcp-Name": tool,
      },
      body: JSON.stringify({
        jsonrpc: "2.0",
        id: ++this.id,
        method: "tools/call",
        params: {
          name: tool,
          arguments: args,
          _meta: {
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
          },
        },
      }),
    });
    const json = await res.json();
    if (json.error) throw new Error(`MCP error: ${JSON.stringify(json.error)}`);
    if (json.result?.isError) {
      throw new Error(`Tool error: ${JSON.stringify(json.result.structuredContent)}`);
    }
    return json.result.structuredContent as T;
  }
}

// Exemple dans un algorithme TS existant
const hl = new HyperliquidMCP();

const book = await hl.call("market_l2_book", { coin: "ETH" });
console.log("Orderbook ETH:", book);

// Grille d'ordres Pro Scale (10 ordres répartis entre 2400 et 2500)
const scale = await hl.call("trade_scale_orders", {
  coin: "ETH",
  is_buy: true,
  total_size: 1.5,
  start_price: 2400,
  end_price: 2500,
  num_orders: 10,
  size_skew: 1.5,
});
console.log("Scale:", scale);
```

</details>

<details>
<summary><strong>3. Rust</strong> — moteurs HFT, stratégies natives, agents Rust (client <code>litemcp</code>)</summary>

Directement avec le client synchrone intégré de `litemcp` (zéro tokio requis) :

```rust
use litemcp::prelude::*;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new("http://127.0.0.1:23080/mcp");

    // 1. Vérifier le statut du wallet
    let status = client.call_tool("wallet_status", json!({}))?;
    println!("Wallet: {status}");

    // 2. Régler le levier 10x Cross sur BTC
    let lev = client.call_tool(
        "trade_update_leverage",
        json!({ "coin": "BTC", "leverage": 10, "is_cross": true }),
    )?;
    println!("Levier: {lev}");

    // 3. Lancer un TWAP de 0.5 BTC sur 60 minutes
    let twap = client.call_tool(
        "trade_twap_order",
        json!({ "coin": "BTC", "is_buy": true, "size": "0.5", "minutes": 60, "randomize": true }),
    )?;
    println!("TWAP: {twap}");
    Ok(())
}
```

</details>

<details>
<summary><strong>4. Assistants IA</strong> — Claude Desktop, Claude Code, Cursor, Hermes, MCP Control</summary>

- **Via [MCP Control](https://github.com/DeamonDev888/mcp-control)** : lancez simplement `hyperliquid-mcp` — il apparaît automatiquement dans **Détectés / Serveurs** avec Start/Stop/Autoboot et pont hybride sécurisé.
- **En direct (`--legacy`)** :

```json
{
  "mcpServers": {
    "hyperliquid": {
      "url": "http://127.0.0.1:23080/mcp"
    }
  }
}
```

</details>

---

## Modèle de sécurité Wallet (3 niveaux)

1. **Lecture seule (`wallet_connect_readonly`)** : uniquement votre adresse `0x...`. Aucune clé privée en mémoire.
2. **Agent Wallet (`wallet_generate_agent` / `wallet_connect_private_key(role="agent")`)** — *recommandé* : peut trader (ordres, annulations, levier, TWAP), **ne peut jamais retirer ni transférer vos fonds**.
3. **Master Wallet (`wallet_connect_private_key(role="master")`)** : uniquement pour `wallet_approve_agent`, retraits bridge Arbitrum (`transfer_withdraw`), transferts, staking et vaults.

Toutes les clés privées en mémoire (y compris les buffers temporaires du CSPRNG) sont encapsulées dans `zeroize::Zeroizing` et effacées à la déconnexion (`wallet_disconnect`) ou à l'arrêt du process.

---

## Nouveautés v0.2.2 (Audit & durcissement E2E)

- **Résolution Spot par ID numérique corrigée** : recherche exacte sur `pair.index` (`10000 + index`, ex. `10107` → `@107` / `HYPE/USDC`) et suffixes Perps insensibles à la casse (`btc-usdc`, `eth-perp`).
- **Validation décimale stricte locale** : rejet immédiat (`invalid_input`) des notations scientifiques (`1e5`), signes (`+100`) et tailles arrondies à `"0"` sur `trade_scale_orders` / `trade_close_position`.
- **Cohérence du contexte Vault/Sous-compte** : `trade_cancel_all_orders` et `trade_close_position` utilisent automatiquement le `vault_address` actif (`wallet_set_vault`) pour la lecture `/info` comme pour la signature L1.
- **Validation stricte `vault_details`** : une adresse `user` explicite invalide renvoie désormais `invalid_input`.
- **22 tests unitaires & anti-régression** + signatures L1 (MessagePack + EIP-712) et User-Signed vérifiées en direct sur Hyperliquid Testnet.

---

## Effets de levier & modes de marge (Hyperliquid Perps)

Les perpétuels Hyperliquid offrent jusqu'à **40x de levier** selon l'actif (le Spot est uniquement 1x), avec paliers dynamiques (`marginTables`) pour les grosses positions :

| Levier max | Actifs | Palier gros notionnel |
|---:|---|---|
| **40x** | `BTC` | > 150 M USD → **20x** |
| **25x** | `ETH` | > 100 M USD → **15x** |
| **20x** | `SOL`, `XRP` | > 40 M / 70 M USD → **10x** |
| **10x** | `AVAX`, `BNB`, `LTC`, `ARB`, `DOGE`, `SUI`, `kPEPE`, `LINK`, `AAVE`… | > 3 M / 20 M USD → **5x** |
| **5x** | `ATOM`, `OP`, `INJ`, `LDO`, `STX`, `SEI`, `RUNE`, `ZRO`… | — |
| **3x** | Mid/small caps (`GMX`, `SNX`, `KAS`, `BLUR`, `TRB`…) | — |

- **Long & Short (Perps)** : sur tous les perpétuels, tu peux ouvrir un **Long** (`is_buy: true`, pari à la hausse) ou un **Short** (`is_buy: false`, pari à la baisse) avec les mêmes leviers (jusqu'à 40x). En **Spot**, seul l'achat/vente au comptant (1x) est disponible.
- **Cross (`is_cross: true`, défaut)** : la marge disponible du compte (Perps ou Compte Unifié) est partagée entre toutes les positions.
- **Isolated (`is_cross: false`)** : marge cloisonnée à la position, ajustable à chaud via `trade_update_isolated_margin`.
- **Configuration via MCP** : `trade_update_leverage({ "coin": "BTC", "leverage": 10, "is_cross": true })`, puis `trade_market_order` / `trade_limit_order` (`is_buy: true` pour Long, `is_buy: false` pour Short) et `trade_close_position` pour fermer.

### Carnet d'ordres Niveau 2 (`market_l2_book`)

Pour consulter la profondeur du marché (Order Book L2) sur n'importe quel Perp (`BTC`, `ETH`, `SOL`, `HYPE`) ou Spot (`PURR/USDC`, `@107`) :

```json
{ "coin": "BTC", "n_sig_figs": 5 }
```

- `n_sig_figs` *(optionnel, `2..=5`)* : agrégation des niveaux de prix (`5` = fin, `3` = regroupé) ; `mantissa` *(optionnel, `1..=5`)* : pas supplémentaire quand `n_sig_figs = 5`.
- Réponse : `levels[0]` = **Bids** (acheteurs), `levels[1]` = **Asks** (vendeurs), chaque niveau contenant `px` (prix), `sz` (volume total) et `n` (nombre d'ordres).

---

## Catalogue complet des 64 outils MCP

| Catégorie | Nombre | Outils |
|---|---:|---|
| **Wallet & Session** | 9 | `wallet_status`, `wallet_set_network`, `wallet_connect_readonly`, `wallet_connect_private_key`, `wallet_generate_agent`, `wallet_approve_agent`, `wallet_list_agents`, `wallet_set_vault`, `wallet_disconnect` |
| **Market Data** | 10 | `market_meta`, `market_spot_meta`, `market_all_mids`, `market_l2_book`, `market_candles`, `market_recent_trades`, `market_funding_history`, `market_predicted_fundings`, `market_perp_dexs`, `market_resolve_asset` |
| **Compte & Compte Unifié** | 12 | `account_summary`, `account_positions`, `account_open_orders`, `account_order_status`, `account_fills`, `account_funding_payments`, `account_portfolio_history`, `account_fees`, `account_rate_limit`, `account_ledger_updates`, `account_twap_history`, `account_sub_accounts` |
| **Trading Perps / Spot / Pro** | 14 | `trade_market_order`, `trade_limit_order`, `trade_trigger_order`, `trade_scale_orders`, `trade_modify_order`, `trade_cancel_order`, `trade_cancel_by_cloid`, `trade_cancel_all_orders`, `trade_schedule_cancel`, `trade_update_leverage`, `trade_update_isolated_margin`, `trade_twap_order`, `trade_twap_cancel`, `trade_close_position` |
| **Transferts, Retraits & Sous-comptes** | 9 | `transfer_usd_class`, `transfer_usd_send`, `transfer_spot_send`, `transfer_withdraw`, `sub_account_create`, `sub_account_transfer`, `sub_account_spot_transfer`, `account_set_abstraction`, `builder_approve_fee` |
| **Vaults, Staking & Leaderboard** | 10 | `vault_list`, `vault_details`, `vault_user_equities`, `vault_transfer`, `staking_summary`, `staking_delegations`, `staking_rewards`, `staking_delegate`, `leaderboard_get`, `hyperliquid_raw_info` |
| **Ressource MCP** | 1 | `hyperliquid://status` |

---

## Licence

Double licence **MIT** ou **Apache-2.0**, au choix : [LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE).
