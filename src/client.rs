//! Client HTTP synchrone Hyperliquid (`/info`, `/exchange`, `stats-data`)
//! + structures wire canoniques (ordre des champs MessagePack garanti)
//! + résolution des actifs (Perps / Spot) et formatage prix/taille.

use crate::config::{AppState, Network};
use crate::signing::{SignatureWire, format_address, sign_l1_action};
use litemcp::prelude::ToolError;
use serde::Serialize;
use serde_json::{Value, json};
use std::time::Duration;

/// Informations résolues d'un actif Hyperliquid.
#[derive(Debug, Clone)]
pub struct AssetInfo {
    /// Identifiant numérique wire (`0..` pour Perps, `10000 + index` pour Spot).
    pub asset_id: u32,
    /// Nom canonique dans `/info` (`"BTC"`, `"@107"`, `"PURR/USDC"`…).
    pub coin: String,
    /// Nombre de décimales autorisées sur la taille (`szDecimals`).
    pub sz_decimals: u32,
    /// `true` si actif Spot (`asset_id >= 10_000`).
    pub is_spot: bool,
}

/// Client HTTP synchrone partagé (basé sur `ureq` + `rustls`).
pub struct HyperliquidClient {
    agent: ureq::Agent,
}

impl Default for HyperliquidClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HyperliquidClient {
    #[must_use]
    pub fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .build();
        Self {
            agent: config.into(),
        }
    }

    /// Appelle `POST /info` (lecture sans authentification).
    pub fn info(&self, network: Network, payload: Value) -> Result<Value, ToolError> {
        self.post_json(&network.info_url(), &payload)
    }

    /// Appelle `POST /exchange` (payload déjà signé).
    pub fn exchange(&self, network: Network, payload: Value) -> Result<Value, ToolError> {
        self.post_json(&network.exchange_url(), &payload)
    }

    /// Appelle `GET https://stats-data.hyperliquid.xyz/<Mainnet|Testnet>/<path>`.
    pub fn stats_get(&self, network: Network, path: &str) -> Result<Value, ToolError> {
        let url = format!("{}/{}", network.stats_base_url(), path.trim_start_matches('/'));
        let mut resp = self.agent.get(&url).call().map_err(|e| {
            ToolError::upstream(format!("Hyperliquid stats request failed ({url}): {e}"))
        })?;
        let status = resp.status().as_u16();
        let body = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| ToolError::upstream(format!("Failed reading stats response: {e}")))?;
        if status == 429 {
            return Err(
                ToolError::rate_limited("Hyperliquid stats rate limit exceeded")
                    .retry_after_ms(1000),
            );
        }
        if !(200..300).contains(&status) {
            return Err(ToolError::upstream(format!(
                "Hyperliquid stats HTTP {status}: {body}"
            )));
        }
        serde_json::from_str(&body)
            .map_err(|e| ToolError::upstream(format!("Invalid JSON from stats endpoint: {e}")))
    }

    fn post_json(&self, url: &str, payload: &Value) -> Result<Value, ToolError> {
        let mut resp = self
            .agent
            .post(url)
            .header("Content-Type", "application/json")
            .send_json(payload)
            .map_err(|e| ToolError::upstream(format!("Hyperliquid HTTP error ({url}): {e}")))?;

        let status = resp.status().as_u16();
        let body = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| ToolError::upstream(format!("Failed reading Hyperliquid body: {e}")))?;

        if status == 429 {
            return Err(
                ToolError::rate_limited("Hyperliquid API rate limit exceeded").retry_after_ms(1000),
            );
        }
        if !(200..300).contains(&status) {
            return Err(ToolError::upstream(format!(
                "Hyperliquid HTTP {status}: {body}"
            )));
        }
        serde_json::from_str(&body)
            .map_err(|e| ToolError::upstream(format!("Invalid JSON from Hyperliquid: {e} ({body})")))
    }

    /// Signe et envoie une action L1 avec le signer de trading actif (Agent prioritaire, sinon Master).
    pub fn send_l1_action<T: Serialize>(
        &self,
        state: &AppState,
        action: &T,
        vault_override: Option<&str>,
        expires_after: Option<u64>,
    ) -> Result<Value, ToolError> {
        let key = state
            .trading_signer()
            .map_err(ToolError::invalid_input)?;
        self.send_l1_with_key(state, &key, action, vault_override, expires_after)
    }

    /// Signe et envoie une action L1 qui exige impérativement le Master Wallet (vaultTransfer, subAccounts).
    pub fn send_l1_action_as_master<T: Serialize>(
        &self,
        state: &AppState,
        action: &T,
        vault_override: Option<&str>,
    ) -> Result<Value, ToolError> {
        let key = state
            .master_signer()
            .map_err(ToolError::invalid_input)?;
        self.send_l1_with_key(state, &key, action, vault_override, None)
    }

    fn send_l1_with_key<T: Serialize>(
        &self,
        state: &AppState,
        key: &k256::ecdsa::SigningKey,
        action: &T,
        vault_override: Option<&str>,
        expires_after: Option<u64>,
    ) -> Result<Value, ToolError> {
        let network = state.network();
        let vault_bytes = state
            .resolve_vault_bytes(vault_override)
            .map_err(ToolError::invalid_input)?;
        let nonce = state.next_nonce();
        let sig = sign_l1_action(
            key,
            action,
            vault_bytes,
            nonce,
            expires_after,
            network.is_mainnet(),
        )
        .map_err(ToolError::internal)?;

        let action_json = serde_json::to_value(action)
            .map_err(|e| ToolError::internal(format!("Failed serializing action: {e}")))?;

        let mut body = json!({
            "action": action_json,
            "nonce": nonce,
            "signature": sig,
        });
        if let Some(vb) = vault_bytes {
            body["vaultAddress"] = Value::String(format_address(&vb));
        }
        if let Some(exp) = expires_after {
            body["expiresAfter"] = json!(exp);
        }
        self.exchange(network, body)
    }

    /// Envoie une action User-Signed déjà signée avec le Master Wallet.
    pub fn send_user_signed(
        &self,
        network: Network,
        action: Value,
        nonce: u64,
        signature: SignatureWire,
    ) -> Result<Value, ToolError> {
        let body = json!({
            "action": action,
            "nonce": nonce,
            "signature": signature,
        });
        self.exchange(network, body)
    }

    /// Résout un nom de coin/paire (`"BTC"`, `"ETH-USDC"`, `"PURR/USDC"`, `"@107"`, `"0"`) en `AssetInfo`.
    pub fn resolve_asset(&self, network: Network, input: &str) -> Result<AssetInfo, ToolError> {
        let raw = input.trim();
        if raw.is_empty() {
            return Err(ToolError::invalid_input("Asset/coin cannot be empty"));
        }

        // 1. Si c'est un entier direct (asset_id), on vérifie dans meta / spotMeta pour récupérer szDecimals.
        if let Ok(id) = raw.parse::<u32>() {
            if id < 10_000 {
                let meta = self.info(network, json!({ "type": "meta" }))?;
                if let Some(item) = meta["universe"].as_array().and_then(|a| a.get(id as usize)) {
                    return Ok(AssetInfo {
                        asset_id: id,
                        coin: item["name"].as_str().unwrap_or(raw).to_string(),
                        sz_decimals: item["szDecimals"].as_u64().unwrap_or(4) as u32,
                        is_spot: false,
                    });
                }
            } else {
                let spot_idx = (id - 10_000) as usize;
                let sm = self.info(network, json!({ "type": "spotMeta" }))?;
                if let Some(pair) = sm["universe"].as_array().and_then(|a| a.get(spot_idx)) {
                    let base_tok_idx = pair["tokens"]
                        .as_array()
                        .and_then(|t| t.first())
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let sz_dec = sm["tokens"]
                        .as_array()
                        .and_then(|t| t.get(base_tok_idx))
                        .and_then(|tok| tok["szDecimals"].as_u64())
                        .unwrap_or(4) as u32;
                    return Ok(AssetInfo {
                        asset_id: id,
                        coin: pair["name"].as_str().unwrap_or(raw).to_string(),
                        sz_decimals: sz_dec,
                        is_spot: true,
                    });
                }
            }
            return Ok(AssetInfo {
                asset_id: id,
                coin: raw.to_string(),
                sz_decimals: 4,
                is_spot: id >= 10_000,
            });
        }

        // 2. Spot pair (`PURR/USDC`, `HYPE/USDC`, `@107`)
        if raw.contains('/') || raw.starts_with('@') {
            let sm = self.info(network, json!({ "type": "spotMeta" }))?;
            let tokens = sm["tokens"].as_array();
            let universe = sm["universe"].as_array().ok_or_else(|| {
                ToolError::upstream("Missing 'universe' in spotMeta response")
            })?;
            let upper = raw.to_ascii_uppercase();
            for pair in universe {
                let pair_name = pair["name"].as_str().unwrap_or("");
                let idx = pair["index"].as_u64().unwrap_or(0) as u32;
                let base_tok_idx = pair["tokens"]
                    .as_array()
                    .and_then(|t| t.first())
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as usize;
                let quote_tok_idx = pair["tokens"]
                    .as_array()
                    .and_then(|t| t.get(1))
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as usize;

                let base_name = tokens
                    .and_then(|t| t.get(base_tok_idx))
                    .and_then(|tok| tok["name"].as_str())
                    .unwrap_or("");
                let quote_name = tokens
                    .and_then(|t| t.get(quote_tok_idx))
                    .and_then(|tok| tok["name"].as_str())
                    .unwrap_or("");
                let human_pair = format!("{base_name}/{quote_name}").to_ascii_uppercase();

                if pair_name.eq_ignore_ascii_case(raw) || human_pair == upper {
                    let sz_dec = tokens
                        .and_then(|t| t.get(base_tok_idx))
                        .and_then(|tok| tok["szDecimals"].as_u64())
                        .unwrap_or(4) as u32;
                    return Ok(AssetInfo {
                        asset_id: 10_000 + idx,
                        coin: pair_name.to_string(),
                        sz_decimals: sz_dec,
                        is_spot: true,
                    });
                }
            }
            return Err(ToolError::invalid_input(format!(
                "Spot pair '{raw}' not found in spotMeta"
            )));
        }

        // 3. Perp coin (`BTC`, `BTC-USDC`, `BTC-PERP`, `kPEPE`)
        let normalized = raw
            .strip_suffix("-USDC")
            .or_else(|| raw.strip_suffix("-USD"))
            .or_else(|| raw.strip_suffix("-PERP"))
            .unwrap_or(raw);
        let meta = self.info(network, json!({ "type": "meta" }))?;
        let universe = meta["universe"]
            .as_array()
            .ok_or_else(|| ToolError::upstream("Missing 'universe' in meta response"))?;

        for (i, item) in universe.iter().enumerate() {
            if let Some(name) = item["name"].as_str() {
                if name.eq_ignore_ascii_case(normalized) {
                    return Ok(AssetInfo {
                        asset_id: i as u32,
                        coin: name.to_string(),
                        sz_decimals: item["szDecimals"].as_u64().unwrap_or(4) as u32,
                        is_spot: false,
                    });
                }
            }
        }

        Err(ToolError::invalid_input(format!(
            "Perp coin '{raw}' not found in Hyperliquid meta universe"
        )))
    }

    /// Récupère le prix mid courant pour un coin via `allMids`.
    pub fn get_mid_price(&self, network: Network, coin: &str) -> Result<f64, ToolError> {
        let mids = self.info(network, json!({ "type": "allMids" }))?;
        let px_str = mids
            .get(coin)
            .and_then(Value::as_str)
            .ok_or_else(|| ToolError::upstream(format!("Mid price not found for '{coin}'")))?;
        px_str
            .parse::<f64>()
            .map_err(|e| ToolError::upstream(format!("Invalid mid price '{px_str}': {e}")))
    }
}

/// Normalise une chaîne décimale (retire les zéros inutiles après la virgule, exigé par Hyperliquid).
pub fn normalize_decimal(raw: &str) -> Result<String, ToolError> {
    let trimmed = raw.trim();
    let val: f64 = trimmed
        .parse()
        .map_err(|_| ToolError::invalid_input(format!("Invalid decimal number '{raw}'")))?;
    if !val.is_finite() || val < 0.0 {
        return Err(ToolError::invalid_input(format!(
            "Number must be finite and non-negative, got '{raw}'"
        )));
    }
    Ok(strip_trailing_zeros(trimmed))
}

/// Retire les zéros finaux d'une chaîne décimale (`"50000.00"` → `"50000"`, `"0.100"` → `"0.1"`).
#[must_use]
pub fn strip_trailing_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_string();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-0" {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Formate un prix conformément aux règles de tick Hyperliquid :
/// au plus 5 chiffres significatifs et au plus `(8 si spot sinon 6) - sz_decimals` décimales.
#[must_use]
pub fn format_price(px: f64, sz_decimals: u32, is_spot: bool) -> String {
    if px <= 0.0 || !px.is_finite() {
        return "0".to_string();
    }
    let max_dec = (if is_spot { 8u32 } else { 6u32 }).saturating_sub(sz_decimals) as usize;
    // Arrondi à 5 chiffres significatifs
    let magnitude = px.abs().log10().floor() as i32;
    let sig_decimals = (4 - magnitude).max(0) as usize;
    let decimals = sig_decimals.min(max_dec);
    let formatted = format!("{px:.decimals$}");
    strip_trailing_zeros(&formatted)
}

/// Formate une taille selon `sz_decimals` et retire les zéros finaux.
#[must_use]
pub fn format_size(sz: f64, sz_decimals: u32) -> String {
    if sz <= 0.0 || !sz.is_finite() {
        return "0".to_string();
    }
    let formatted = format!("{sz:.prec$}", prec = sz_decimals as usize);
    strip_trailing_zeros(&formatted)
}

// ============================================================================
// Structures Wire L1 canoniques (l'ordre des champs est critique pour msgpack)
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct LimitOrderType {
    pub tif: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TriggerOrderType {
    #[serde(rename = "isMarket")]
    pub is_market: bool,
    #[serde(rename = "triggerPx")]
    pub trigger_px: String,
    pub tpsl: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum OrderTypeWire {
    Limit { limit: LimitOrderType },
    Trigger { trigger: TriggerOrderType },
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderWire {
    pub a: u32,
    pub b: bool,
    pub p: String,
    pub s: String,
    pub r: bool,
    pub t: OrderTypeWire,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub c: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuilderFeeWire {
    pub b: String,
    pub f: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub orders: Vec<OrderWire>,
    pub grouping: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builder: Option<BuilderFeeWire>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CancelWire {
    pub a: u32,
    pub o: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CancelAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub cancels: Vec<CancelWire>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CancelByCloidWire {
    pub asset: u32,
    pub cloid: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CancelByCloidAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub cancels: Vec<CancelByCloidWire>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum OidOrCloid {
    Oid(u64),
    Cloid(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct ModifyAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub oid: OidOrCloid,
    pub order: OrderWire,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateLeverageAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub asset: u32,
    #[serde(rename = "isCross")]
    pub is_cross: bool,
    pub leverage: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateIsolatedMarginAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub asset: u32,
    #[serde(rename = "isBuy")]
    pub is_buy: bool,
    pub ntli: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TwapWire {
    pub a: u32,
    pub b: bool,
    pub s: String,
    pub r: bool,
    pub m: u64,
    pub t: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TwapOrderAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub twap: TwapWire,
}

#[derive(Debug, Clone, Serialize)]
pub struct TwapCancelAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub a: u32,
    pub t: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduleCancelAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VaultTransferAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(rename = "vaultAddress")]
    pub vault_address: String,
    #[serde(rename = "isDeposit")]
    pub is_deposit: bool,
    pub usd: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateSubAccountAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubAccountTransferAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(rename = "subAccountUser")]
    pub sub_account_user: String,
    #[serde(rename = "isDeposit")]
    pub is_deposit: bool,
    pub usd: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubAccountSpotTransferAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(rename = "subAccountUser")]
    pub sub_account_user: String,
    #[serde(rename = "isDeposit")]
    pub is_deposit: bool,
    pub token: String,
    pub amount: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_formatting_strips_trailing_zeros() {
        assert_eq!(strip_trailing_zeros("50000.00"), "50000");
        assert_eq!(strip_trailing_zeros("0.1000"), "0.1");
        assert_eq!(strip_trailing_zeros("47234"), "47234");
        assert_eq!(format_price(47234.5678, 5, false), "47235");
        assert_eq!(format_price(12.34567, 2, false), "12.346");
        assert_eq!(format_size(0.123456, 4), "0.1235");
    }
}
