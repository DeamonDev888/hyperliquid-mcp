//! Configuration réseau, gestion d'état des wallets (Master / Agent / Read-Only)
//! et générateur de nonces strictement monotones.

use crate::signing::{address_from_key, parse_address, signing_key_from_hex};
use k256::ecdsa::SigningKey;
use serde::{Deserialize, Serialize};
use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

/// Réseau Hyperliquid ciblé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    Mainnet,
    Testnet,
}

impl Network {
    #[must_use]
    pub fn is_mainnet(self) -> bool {
        matches!(self, Self::Mainnet)
    }

    #[must_use]
    pub fn api_base_url(self) -> &'static str {
        match self {
            Self::Mainnet => "https://api.hyperliquid.xyz",
            Self::Testnet => "https://api.hyperliquid-testnet.xyz",
        }
    }

    #[must_use]
    pub fn info_url(self) -> String {
        format!("{}/info", self.api_base_url())
    }

    #[must_use]
    pub fn exchange_url(self) -> String {
        format!("{}/exchange", self.api_base_url())
    }

    #[must_use]
    pub fn stats_base_url(self) -> &'static str {
        match self {
            Self::Mainnet => "https://stats-data.hyperliquid.xyz/Mainnet",
            Self::Testnet => "https://stats-data.hyperliquid.xyz/Testnet",
        }
    }

    #[must_use]
    pub fn chain_name(self) -> &'static str {
        match self {
            Self::Mainnet => "Mainnet",
            Self::Testnet => "Testnet",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "mainnet" | "main" => Ok(Self::Mainnet),
            "testnet" | "test" => Ok(Self::Testnet),
            other => Err(format!(
                "Unknown network '{other}': expected 'mainnet' or 'testnet'"
            )),
        }
    }
}

/// État courant des clés et du contexte de compte.
#[derive(Debug)]
pub struct WalletState {
    pub network: Network,
    /// Adresse publique principale (Master) utilisée pour les requêtes `/info`.
    pub account_address: Option<String>,
    /// Clé privée du wallet principal (optionnelle — requise pour retraits, transferts, approveAgent, staking).
    master_key_hex: Option<Zeroizing<String>>,
    /// Clé privée de l'Agent Wallet / API Wallet (optionnelle — trading sécurisé sans droit de retrait).
    agent_key_hex: Option<Zeroizing<String>>,
    /// Adresse publique de l'Agent Wallet actif.
    pub agent_address: Option<String>,
    /// Adresse optionnelle d'un vault ou sous-compte pour trader en son nom.
    pub vault_address: Option<String>,
}

/// Résumé public (sans jamais exposer de clé privée).
#[derive(Debug, Clone, Serialize)]
pub struct WalletStatus {
    pub network: Network,
    pub api_url: String,
    pub account_address: Option<String>,
    pub has_master_key: bool,
    pub has_agent_key: bool,
    pub agent_address: Option<String>,
    pub active_trading_signer: &'static str,
    pub vault_address: Option<String>,
}

/// État global partagé entre tous les handlers d'outils MCP.
pub struct AppState {
    wallet: RwLock<WalletState>,
    last_nonce: AtomicU64,
}

impl AppState {
    /// Initialise un état vierge (sans lire les variables d'environnement — idéal pour les tests).
    #[must_use]
    pub fn new(network: Network) -> Self {
        Self {
            wallet: RwLock::new(WalletState {
                network,
                account_address: None,
                master_key_hex: None,
                agent_key_hex: None,
                agent_address: None,
                vault_address: None,
            }),
            last_nonce: AtomicU64::new(0),
        }
    }

    /// Initialise l'état depuis les variables d'environnement éventuelles.
    pub fn from_env(default_testnet: bool) -> Self {
        let network = std::env::var("HYPERLIQUID_NETWORK")
            .ok()
            .and_then(|v| Network::parse(&v).ok())
            .unwrap_or(if default_testnet {
                Network::Testnet
            } else {
                Network::Mainnet
            });

        let mut account_address = std::env::var("HYPERLIQUID_ACCOUNT_ADDRESS")
            .ok()
            .and_then(|v| parse_address(&v).ok())
            .map(|b| crate::signing::format_address(&b));

        let master_key_hex = std::env::var("HYPERLIQUID_PRIVATE_KEY")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .and_then(|raw| {
                let key = signing_key_from_hex(&raw).ok()?;
                if account_address.is_none() {
                    account_address = Some(address_from_key(&key));
                }
                Some(Zeroizing::new(raw.trim().to_string()))
            });

        let mut agent_address = None;
        let agent_key_hex = std::env::var("HYPERLIQUID_AGENT_PRIVATE_KEY")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .and_then(|raw| {
                let key = signing_key_from_hex(&raw).ok()?;
                agent_address = Some(address_from_key(&key));
                Some(Zeroizing::new(raw.trim().to_string()))
            });

        let vault_address = std::env::var("HYPERLIQUID_VAULT_ADDRESS")
            .ok()
            .and_then(|v| parse_address(&v).ok())
            .map(|b| crate::signing::format_address(&b));

        Self {
            wallet: RwLock::new(WalletState {
                network,
                account_address,
                master_key_hex,
                agent_key_hex,
                agent_address,
                vault_address,
            }),
            last_nonce: AtomicU64::new(0),
        }
    }

    /// Génère un nonce milliseconde strictement croissant (thread-safe).
    pub fn next_nonce(&self) -> u64 {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(1);
        let mut prev = self.last_nonce.load(Ordering::Relaxed);
        loop {
            let next = if now_ms > prev { now_ms } else { prev + 1 };
            match self.last_nonce.compare_exchange_weak(
                prev,
                next,
                Ordering::SeqCst,
                Ordering::Relaxed,
            ) {
                Ok(_) => return next,
                Err(actual) => prev = actual,
            }
        }
    }

    pub fn network(&self) -> Network {
        self.wallet.read().expect("wallet lock poisoned").network
    }

    pub fn set_network(&self, network: Network) -> WalletStatus {
        let mut w = self.wallet.write().expect("wallet lock poisoned");
        w.network = network;
        Self::status_from(&w)
    }

    pub fn status(&self) -> WalletStatus {
        let w = self.wallet.read().expect("wallet lock poisoned");
        Self::status_from(&w)
    }

    fn status_from(w: &WalletState) -> WalletStatus {
        let active_trading_signer = if w.agent_key_hex.is_some() {
            "agent"
        } else if w.master_key_hex.is_some() {
            "master"
        } else {
            "none"
        };
        WalletStatus {
            network: w.network,
            api_url: w.network.api_base_url().to_string(),
            account_address: w.account_address.clone(),
            has_master_key: w.master_key_hex.is_some(),
            has_agent_key: w.agent_key_hex.is_some(),
            agent_address: w.agent_address.clone(),
            active_trading_signer,
            vault_address: w.vault_address.clone(),
        }
    }

    /// Configure une adresse publique en lecture seule (ne supprime pas les clés déjà chargées sauf si différent).
    pub fn connect_readonly(&self, address: &str) -> Result<WalletStatus, String> {
        let bytes = parse_address(address)?;
        let formatted = crate::signing::format_address(&bytes);
        let mut w = self.wallet.write().expect("wallet lock poisoned");
        w.account_address = Some(formatted);
        Ok(Self::status_from(&w))
    }

    /// Connecte une clé privée (`master` ou `agent`).
    pub fn connect_private_key(
        &self,
        private_key: &str,
        role: &str,
        account_address_override: Option<&str>,
    ) -> Result<WalletStatus, String> {
        let key = signing_key_from_hex(private_key)?;
        let derived = address_from_key(&key);
        let mut w = self.wallet.write().expect("wallet lock poisoned");
        match role {
            "master" => {
                w.master_key_hex = Some(Zeroizing::new(private_key.trim().to_string()));
                if let Some(ov) = account_address_override {
                    let b = parse_address(ov)?;
                    w.account_address = Some(crate::signing::format_address(&b));
                } else {
                    w.account_address = Some(derived);
                }
            }
            "agent" => {
                w.agent_key_hex = Some(Zeroizing::new(private_key.trim().to_string()));
                w.agent_address = Some(derived);
                if let Some(ov) = account_address_override {
                    let b = parse_address(ov)?;
                    w.account_address = Some(crate::signing::format_address(&b));
                }
            }
            other => {
                return Err(format!(
                    "Invalid role '{other}': expected 'master' or 'agent'"
                ));
            }
        }
        Ok(Self::status_from(&w))
    }

    /// Définit ou réinitialise le contexte vault / sous-compte.
    pub fn set_vault_address(&self, vault: Option<&str>) -> Result<WalletStatus, String> {
        let formatted = match vault {
            Some(v) if !v.trim().is_empty() => {
                let b = parse_address(v)?;
                Some(crate::signing::format_address(&b))
            }
            _ => None,
        };
        let mut w = self.wallet.write().expect("wallet lock poisoned");
        w.vault_address = formatted;
        Ok(Self::status_from(&w))
    }

    /// Déconnecte les clés et réinitialise le wallet en mémoire (effacement via Zeroizing).
    pub fn disconnect(&self) -> WalletStatus {
        let mut w = self.wallet.write().expect("wallet lock poisoned");
        w.account_address = None;
        w.master_key_hex = None;
        w.agent_key_hex = None;
        w.agent_address = None;
        w.vault_address = None;
        Self::status_from(&w)
    }

    /// Résout l'adresse utilisateur pour `/info` (paramètre explicite sinon adresse connectée).
    pub fn resolve_user_address(&self, explicit: Option<&str>) -> Result<String, String> {
        if let Some(addr) = explicit.filter(|s| !s.trim().is_empty()) {
            let b = parse_address(addr)?;
            return Ok(crate::signing::format_address(&b));
        }
        let w = self.wallet.read().expect("wallet lock poisoned");
        w.account_address.clone().ok_or_else(|| {
            "No user address provided and no wallet connected. Call wallet_connect_readonly or wallet_connect_private_key first.".to_string()
        })
    }

    /// Retourne le signer pour les actions de trading L1 (préfère l'Agent Wallet si présent, sinon Master).
    pub fn trading_signer(&self) -> Result<SigningKey, String> {
        let w = self.wallet.read().expect("wallet lock poisoned");
        if let Some(ref agent) = w.agent_key_hex {
            return signing_key_from_hex(agent);
        }
        if let Some(ref master) = w.master_key_hex {
            return signing_key_from_hex(master);
        }
        Err("No signing key loaded. Connect an agent or master private key via wallet_connect_private_key first.".to_string())
    }

    /// Retourne le signer Master (obligatoire pour les actions user-signed : retraits, transferts, staking, approveAgent).
    pub fn master_signer(&self) -> Result<SigningKey, String> {
        let w = self.wallet.read().expect("wallet lock poisoned");
        let master = w.master_key_hex.as_ref().ok_or_else(|| {
            "Master private key required for this action (agent wallets cannot withdraw, transfer, stake, or approve agents). Connect a master key via wallet_connect_private_key(role=\"master\").".to_string()
        })?;
        signing_key_from_hex(master)
    }

    /// Résout le vaultAddress optionnel (paramètre explicite sinon contexte actif).
    pub fn resolve_vault_bytes(&self, explicit: Option<&str>) -> Result<Option<[u8; 20]>, String> {
        if let Some(v) = explicit {
            if v.trim().is_empty() {
                return Ok(None);
            }
            return parse_address(v).map(Some);
        }
        let w = self.wallet.read().expect("wallet lock poisoned");
        match &w.vault_address {
            Some(v) => parse_address(v).map(Some),
            None => Ok(None),
        }
    }
}
