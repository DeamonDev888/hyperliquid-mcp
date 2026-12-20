//! Signature cryptographique Hyperliquid (EIP-712 + MessagePack + secp256k1).
//!
//! Implémente exactement les deux pipelines officiels Hyperliquid :
//! 1. **L1 Actions** (`sign_l1_action`) : MessagePack (`rmp_serde::to_vec_named`) +
//!    nonce (u64 BE) + vaultAddress + expiresAfter → Keccak256 (`connectionId`) →
//!    EIP-712 `Agent(string source,bytes32 connectionId)` sur le domaine `Exchange`
//!    (chainId `1337`).
//! 2. **User-Signed Actions** (`sign_user_signed_action`) : EIP-712 direct sur le
//!    domaine `HyperliquidSignTransaction` (chainId `421614` / `0x66eee`).

use k256::ecdsa::{SigningKey, VerifyingKey};
use serde::Serialize;
use tiny_keccak::{Hasher, Keccak};
use zeroize::Zeroizing;

/// Chain ID standard pour les signatures EIP-712 user-signed Hyperliquid (`0x66eee`).
pub const USER_SIGNED_CHAIN_ID: u64 = 421_614;
pub const USER_SIGNED_CHAIN_ID_HEX: &str = "0x66eee";

/// Chain ID du domaine fantôme L1 (`Exchange`).
const L1_DOMAIN_CHAIN_ID: u64 = 1337;

/// Signature au format attendu par `POST /exchange`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SignatureWire {
    pub r: String,
    pub s: String,
    pub v: u8,
}

/// Calcule Keccak-256 sur un slice d'octets.
#[must_use]
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    let mut output = [0u8; 32];
    hasher.update(data);
    hasher.finalize(&mut output);
    output
}

/// Parse une clé privée hexadécimale (avec ou sans préfixe `0x`).
pub fn signing_key_from_hex(hex_key: &str) -> Result<SigningKey, String> {
    let cleaned = hex_key
        .trim()
        .strip_prefix("0x")
        .or_else(|| hex_key.trim().strip_prefix("0X"))
        .unwrap_or(hex_key.trim());
    let bytes = hex::decode(cleaned).map_err(|e| format!("Invalid private key hex: {e}"))?;
    if bytes.len() != 32 {
        return Err(format!(
            "Invalid private key length: expected 32 bytes (64 hex chars), got {}",
            bytes.len()
        ));
    }
    SigningKey::from_slice(&bytes).map_err(|e| format!("Invalid secp256k1 private key: {e}"))
}

/// Génère une nouvelle clé privée secp256k1 via le CSPRNG du système d'exploitation.
pub fn generate_random_key() -> Result<(SigningKey, String), String> {
    for _ in 0..8 {
        let mut bytes = Zeroizing::new([0u8; 32]);
        getrandom::fill(bytes.as_mut()).map_err(|e| format!("OS CSPRNG error: {e}"))?;
        if let Ok(key) = SigningKey::from_slice(bytes.as_ref()) {
            let hex_str = format!("0x{}", hex::encode(bytes.as_ref()));
            return Ok((key, hex_str));
        }
    }
    Err("Failed to generate a valid secp256k1 key".to_string())
}

/// Dérive les 20 octets d'adresse Ethereum depuis une `SigningKey`.
#[must_use]
pub fn address_bytes_from_key(key: &SigningKey) -> [u8; 20] {
    let verifying = VerifyingKey::from(key);
    let encoded = verifying.to_encoded_point(false);
    let pubkey_bytes = encoded.as_bytes();
    // Skip leading 0x04 uncompressed prefix byte.
    let hash = keccak256(&pubkey_bytes[1..]);
    let mut addr = [0u8; 20];
    addr.copy_from_slice(&hash[12..]);
    addr
}

/// Formate 20 octets en adresse Ethereum minuscule `0x...`.
#[must_use]
pub fn format_address(addr: &[u8; 20]) -> String {
    format!("0x{}", hex::encode(addr))
}

/// Dérive l'adresse Ethereum (`0x...` minuscule) depuis une `SigningKey`.
#[must_use]
pub fn address_from_key(key: &SigningKey) -> String {
    format_address(&address_bytes_from_key(key))
}

/// Parse une adresse Ethereum (`0x...` ou 40 hex chars) en 20 octets.
pub fn parse_address(addr: &str) -> Result<[u8; 20], String> {
    let cleaned = addr
        .trim()
        .strip_prefix("0x")
        .or_else(|| addr.trim().strip_prefix("0X"))
        .unwrap_or(addr.trim());
    let bytes = hex::decode(cleaned).map_err(|e| format!("Invalid address hex '{addr}': {e}"))?;
    if bytes.len() != 20 {
        return Err(format!(
            "Invalid Ethereum address '{addr}': expected 20 bytes, got {}",
            bytes.len()
        ));
    }
    let mut out = [0u8; 20];
    out.copy_from_slice(&bytes);
    Ok(out)
}

/// Encode un `u64` en mot ABI 32 octets big-endian.
#[must_use]
fn encode_u64(v: u64) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[24..].copy_from_slice(&v.to_be_bytes());
    word
}

/// Encode un `bool` en mot ABI 32 octets big-endian.
#[must_use]
fn encode_bool(v: bool) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[31] = u8::from(v);
    word
}

/// Encode une adresse 20 octets en mot ABI 32 octets (alignée à droite).
#[must_use]
fn encode_address(addr: &[u8; 20]) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[12..].copy_from_slice(addr);
    word
}

/// Calcule le séparateur de domaine EIP-712.
#[must_use]
fn eip712_domain_separator(name: &str, version: &str, chain_id: u64) -> [u8; 32] {
    let type_hash = keccak256(
        b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)",
    );
    let name_hash = keccak256(name.as_bytes());
    let version_hash = keccak256(version.as_bytes());
    let chain_word = encode_u64(chain_id);
    let zero_addr = [0u8; 32];

    let mut buf = Vec::with_capacity(5 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&name_hash);
    buf.extend_from_slice(&version_hash);
    buf.extend_from_slice(&chain_word);
    buf.extend_from_slice(&zero_addr);
    keccak256(&buf)
}

/// Calcule le digest final EIP-712 (`0x19 0x01 || domainSeparator || structHash`).
#[must_use]
fn eip712_digest(domain_separator: [u8; 32], struct_hash: [u8; 32]) -> [u8; 32] {
    let mut buf = Vec::with_capacity(66);
    buf.push(0x19);
    buf.push(0x01);
    buf.extend_from_slice(&domain_separator);
    buf.extend_from_slice(&struct_hash);
    keccak256(&buf)
}

/// Signe un digest de 32 octets et retourne `{ r, s, v }` (`v` ∈ {27, 28}).
pub fn sign_digest(key: &SigningKey, digest: [u8; 32]) -> Result<SignatureWire, String> {
    let (sig, recid) = key
        .sign_prehash_recoverable(&digest)
        .map_err(|e| format!("ECDSA signing failed: {e}"))?;
    let bytes = sig.to_bytes();
    let r = format!("0x{}", hex::encode(&bytes[..32]));
    let s = format!("0x{}", hex::encode(&bytes[32..64]));
    let v = 27 + recid.to_byte();
    Ok(SignatureWire { r, s, v })
}

/// Calcule le `connectionId` (`action_hash`) d'une action L1 Hyperliquid.
pub fn action_hash<T: Serialize>(
    action: &T,
    vault_address: Option<[u8; 20]>,
    nonce: u64,
    expires_after: Option<u64>,
) -> Result<[u8; 32], String> {
    let mut data =
        rmp_serde::to_vec_named(action).map_err(|e| format!("MessagePack encoding failed: {e}"))?;
    data.extend_from_slice(&nonce.to_be_bytes());
    match vault_address {
        None => data.push(0x00),
        Some(addr) => {
            data.push(0x01);
            data.extend_from_slice(&addr);
        }
    }
    if let Some(exp) = expires_after {
        data.push(0x00);
        data.extend_from_slice(&exp.to_be_bytes());
    }
    Ok(keccak256(&data))
}

/// Signe une action L1 Hyperliquid (ordres, annulations, levier, TWAP, vaults, sous-comptes...).
pub fn sign_l1_action<T: Serialize>(
    key: &SigningKey,
    action: &T,
    vault_address: Option<[u8; 20]>,
    nonce: u64,
    expires_after: Option<u64>,
    is_mainnet: bool,
) -> Result<SignatureWire, String> {
    let connection_id = action_hash(action, vault_address, nonce, expires_after)?;
    let domain_sep = eip712_domain_separator("Exchange", "1", L1_DOMAIN_CHAIN_ID);

    let agent_type_hash = keccak256(b"Agent(string source,bytes32 connectionId)");
    let source = if is_mainnet { "a" } else { "b" };
    let source_hash = keccak256(source.as_bytes());

    let mut struct_buf = Vec::with_capacity(3 * 32);
    struct_buf.extend_from_slice(&agent_type_hash);
    struct_buf.extend_from_slice(&source_hash);
    struct_buf.extend_from_slice(&connection_id);
    let struct_hash = keccak256(&struct_buf);

    let digest = eip712_digest(domain_sep, struct_hash);
    sign_digest(key, digest)
}

/// Helper commun pour le domaine `HyperliquidSignTransaction`.
fn sign_user_struct(key: &SigningKey, struct_hash: [u8; 32]) -> Result<SignatureWire, String> {
    let domain_sep =
        eip712_domain_separator("HyperliquidSignTransaction", "1", USER_SIGNED_CHAIN_ID);
    let digest = eip712_digest(domain_sep, struct_hash);
    sign_digest(key, digest)
}

#[must_use]
fn chain_name(is_mainnet: bool) -> &'static str {
    if is_mainnet { "Mainnet" } else { "Testnet" }
}

/// Signe `approveAgent`.
pub fn sign_approve_agent(
    key: &SigningKey,
    is_mainnet: bool,
    agent_address: &[u8; 20],
    agent_name: &str,
    nonce: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:ApproveAgent(string hyperliquidChain,address agentAddress,string agentName,uint64 nonce)",
    );
    let mut buf = Vec::with_capacity(5 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&encode_address(agent_address));
    buf.extend_from_slice(&keccak256(agent_name.as_bytes()));
    buf.extend_from_slice(&encode_u64(nonce));
    sign_user_struct(key, keccak256(&buf))
}

/// Signe `usdSend`.
pub fn sign_usd_send(
    key: &SigningKey,
    is_mainnet: bool,
    destination: &str,
    amount: &str,
    time: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:UsdSend(string hyperliquidChain,string destination,string amount,uint64 time)",
    );
    let mut buf = Vec::with_capacity(5 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&keccak256(destination.as_bytes()));
    buf.extend_from_slice(&keccak256(amount.as_bytes()));
    buf.extend_from_slice(&encode_u64(time));
    sign_user_struct(key, keccak256(&buf))
}

/// Signe `spotSend`.
pub fn sign_spot_send(
    key: &SigningKey,
    is_mainnet: bool,
    destination: &str,
    token: &str,
    amount: &str,
    time: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:SpotSend(string hyperliquidChain,string destination,string token,string amount,uint64 time)",
    );
    let mut buf = Vec::with_capacity(6 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&keccak256(destination.as_bytes()));
    buf.extend_from_slice(&keccak256(token.as_bytes()));
    buf.extend_from_slice(&keccak256(amount.as_bytes()));
    buf.extend_from_slice(&encode_u64(time));
    sign_user_struct(key, keccak256(&buf))
}

/// Signe `withdraw3` (retrait USDC vers Arbitrum via le bridge L1).
pub fn sign_withdraw3(
    key: &SigningKey,
    is_mainnet: bool,
    destination: &str,
    amount: &str,
    time: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:Withdraw(string hyperliquidChain,string destination,string amount,uint64 time)",
    );
    let mut buf = Vec::with_capacity(5 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&keccak256(destination.as_bytes()));
    buf.extend_from_slice(&keccak256(amount.as_bytes()));
    buf.extend_from_slice(&encode_u64(time));
    sign_user_struct(key, keccak256(&buf))
}

/// Signe `usdClassTransfer` (transfert Spot ↔ Perps).
pub fn sign_usd_class_transfer(
    key: &SigningKey,
    is_mainnet: bool,
    amount: &str,
    to_perp: bool,
    nonce: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:UsdClassTransfer(string hyperliquidChain,string amount,bool toPerp,uint64 nonce)",
    );
    let mut buf = Vec::with_capacity(5 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&keccak256(amount.as_bytes()));
    buf.extend_from_slice(&encode_bool(to_perp));
    buf.extend_from_slice(&encode_u64(nonce));
    sign_user_struct(key, keccak256(&buf))
}

/// Signe `tokenDelegate` (staking / unstaking HYPE auprès d'un validateur).
pub fn sign_token_delegate(
    key: &SigningKey,
    is_mainnet: bool,
    validator: &[u8; 20],
    wei: u64,
    is_undelegate: bool,
    nonce: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:TokenDelegate(string hyperliquidChain,address validator,uint64 wei,bool isUndelegate,uint64 nonce)",
    );
    let mut buf = Vec::with_capacity(6 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&encode_address(validator));
    buf.extend_from_slice(&encode_u64(wei));
    buf.extend_from_slice(&encode_bool(is_undelegate));
    buf.extend_from_slice(&encode_u64(nonce));
    sign_user_struct(key, keccak256(&buf))
}

/// Signe `approveBuilderFee`.
pub fn sign_approve_builder_fee(
    key: &SigningKey,
    is_mainnet: bool,
    max_fee_rate: &str,
    builder: &[u8; 20],
    nonce: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:ApproveBuilderFee(string hyperliquidChain,string maxFeeRate,address builder,uint64 nonce)",
    );
    let mut buf = Vec::with_capacity(5 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&keccak256(max_fee_rate.as_bytes()));
    buf.extend_from_slice(&encode_address(builder));
    buf.extend_from_slice(&encode_u64(nonce));
    sign_user_struct(key, keccak256(&buf))
}

/// Signe `userSetAbstraction` (changement de mode de compte : unifiedAccount, portfolioMargin, disabled).
pub fn sign_user_set_abstraction(
    key: &SigningKey,
    is_mainnet: bool,
    user: &[u8; 20],
    abstraction: &str,
    nonce: u64,
) -> Result<SignatureWire, String> {
    let type_hash = keccak256(
        b"HyperliquidTransaction:UserSetAbstraction(string hyperliquidChain,address user,string abstraction,uint64 nonce)",
    );
    let mut buf = Vec::with_capacity(5 * 32);
    buf.extend_from_slice(&type_hash);
    buf.extend_from_slice(&keccak256(chain_name(is_mainnet).as_bytes()));
    buf.extend_from_slice(&encode_address(user));
    buf.extend_from_slice(&keccak256(abstraction.as_bytes()));
    buf.extend_from_slice(&encode_u64(nonce));
    sign_user_struct(key, keccak256(&buf))
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::ecdsa::{RecoveryId, Signature};

    const ANVIL_KEY_0: &str = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
    const ANVIL_ADDR_0: &str = "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266";

    #[test]
    fn derives_known_ethereum_address() {
        let key = signing_key_from_hex(ANVIL_KEY_0).unwrap();
        assert_eq!(address_from_key(&key), ANVIL_ADDR_0);
    }

    #[test]
    fn sign_l1_action_recovers_expected_signer() {
        #[derive(Serialize)]
        struct DummyAction {
            #[serde(rename = "type")]
            kind: &'static str,
            asset: u32,
            #[serde(rename = "isCross")]
            is_cross: bool,
            leverage: u32,
        }

        let key = signing_key_from_hex(ANVIL_KEY_0).unwrap();
        let action = DummyAction {
            kind: "updateLeverage",
            asset: 0,
            is_cross: true,
            leverage: 10,
        };
        let nonce = 1_700_000_000_000u64;
        let sig = sign_l1_action(&key, &action, None, nonce, None, true).unwrap();
        assert!(sig.r.starts_with("0x") && sig.r.len() == 66);
        assert!(sig.s.starts_with("0x") && sig.s.len() == 66);
        assert!(sig.v == 27 || sig.v == 28);

        // Recompute digest and verify public key recovery matches ANVIL_ADDR_0.
        let conn_id = action_hash(&action, None, nonce, None).unwrap();
        let domain_sep = eip712_domain_separator("Exchange", "1", L1_DOMAIN_CHAIN_ID);
        let agent_type = keccak256(b"Agent(string source,bytes32 connectionId)");
        let mut sbuf = Vec::with_capacity(96);
        sbuf.extend_from_slice(&agent_type);
        sbuf.extend_from_slice(&keccak256(b"a"));
        sbuf.extend_from_slice(&conn_id);
        let digest = eip712_digest(domain_sep, keccak256(&sbuf));

        let mut raw = [0u8; 64];
        raw[..32].copy_from_slice(&hex::decode(&sig.r[2..]).unwrap());
        raw[32..].copy_from_slice(&hex::decode(&sig.s[2..]).unwrap());
        let parsed_sig = Signature::from_slice(&raw).unwrap();
        let recid = RecoveryId::from_byte(sig.v - 27).unwrap();
        let recovered = VerifyingKey::recover_from_prehash(&digest, &parsed_sig, recid).unwrap();
        let encoded = recovered.to_encoded_point(false);
        let hash = keccak256(&encoded.as_bytes()[1..]);
        let mut addr = [0u8; 20];
        addr.copy_from_slice(&hash[12..]);
        assert_eq!(format_address(&addr), ANVIL_ADDR_0);
    }

    #[test]
    fn random_key_generation_works() {
        let (key, hex_key) = generate_random_key().unwrap();
        let parsed = signing_key_from_hex(&hex_key).unwrap();
        assert_eq!(address_from_key(&key), address_from_key(&parsed));
    }
}
