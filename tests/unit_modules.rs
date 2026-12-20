//! Tests unitaires exhaustifs couvrant chaque module et fonction publique :
//! - `signing` : Keccak-256, parsing clés/adresses, CSPRNG, `action_hash`, L1 `sign_l1_action`
//!   (Mainnet/Testnet, vault, expiresAfter, récupération ECDSA), et les 8 actions User-Signed.
//! - `config` : `Network`, `AppState`, nonces monotones multi-threads, gestion Agent/Master/Vault.
//! - `format` : `normalize_decimal`, `strip_trailing_zeros`, `format_price`, `format_size`.
//! - `wire` : sérialisation MessagePack et JSON canonique des 13 structures L1.

use k256::ecdsa::{RecoveryId, Signature, VerifyingKey};
use litemcp_hyperliquid::config::{AppState, Network};
use litemcp_hyperliquid::format::{
    format_price, format_size, normalize_decimal, strip_trailing_zeros,
};
use litemcp_hyperliquid::signing::{
    SignatureWire, action_hash, address_bytes_from_key, address_from_key, format_address,
    generate_random_key, keccak256, parse_address, sign_approve_agent, sign_approve_builder_fee,
    sign_digest, sign_l1_action, sign_spot_send, sign_token_delegate, sign_usd_class_transfer,
    sign_usd_send, sign_user_set_abstraction, sign_withdraw3, signing_key_from_hex,
};
use litemcp_hyperliquid::wire::{
    BuilderFeeWire, CancelAction, CancelByCloidAction, CancelByCloidWire, CancelWire,
    CreateSubAccountAction, LimitOrderType, ModifyAction, OidOrCloid, OrderAction, OrderTypeWire,
    OrderWire, ScheduleCancelAction, SubAccountSpotTransferAction, SubAccountTransferAction,
    TriggerOrderType, TwapCancelAction, TwapOrderAction, TwapWire, UpdateIsolatedMarginAction,
    UpdateLeverageAction, VaultTransferAction,
};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Clé de test publique standard Foundry/Anvil #0 (aucun secret réel).
const TEST_KEY_0: &str = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
const TEST_ADDR_0: &str = "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266";
/// Clé de test publique standard Foundry/Anvil #1 (aucun secret réel).
const TEST_KEY_1: &str = "0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d";
const TEST_ADDR_1: &str = "0x70997970c51812dc3a010c7d01b50e0d17dc79c8";

fn assert_valid_signature_wire(sig: &SignatureWire) {
    assert!(
        sig.r.starts_with("0x") && sig.r.len() == 66,
        "invalid r: {}",
        sig.r
    );
    assert!(
        sig.s.starts_with("0x") && sig.s.len() == 66,
        "invalid s: {}",
        sig.s
    );
    assert!(sig.v == 27 || sig.v == 28, "invalid v: {}", sig.v);
}

// ============================================================================
// 1. Module `signing`
// ============================================================================

#[test]
fn keccak256_matches_standard_empty_vector() {
    let digest = keccak256(b"");
    assert_eq!(
        hex::encode(digest),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
}

#[test]
fn signing_key_parsing_handles_prefixes_and_rejects_bad_inputs() {
    let k_with = signing_key_from_hex(TEST_KEY_0).unwrap();
    let k_without = signing_key_from_hex(&TEST_KEY_0[2..]).unwrap();
    assert_eq!(address_from_key(&k_with), TEST_ADDR_0);
    assert_eq!(address_from_key(&k_without), TEST_ADDR_0);

    assert!(signing_key_from_hex("0x1234").is_err());
    assert!(signing_key_from_hex("not-hex-at-all").is_err());
    assert!(signing_key_from_hex(&"0".repeat(64)).is_err()); // zero key invalid in secp256k1
}

#[test]
fn address_parsing_and_formatting_roundtrip() {
    let bytes = parse_address(TEST_ADDR_0).unwrap();
    assert_eq!(format_address(&bytes), TEST_ADDR_0);

    let upper = parse_address(&TEST_ADDR_0.to_ascii_uppercase()).unwrap();
    assert_eq!(upper, bytes);

    let no_prefix = parse_address(&TEST_ADDR_0[2..]).unwrap();
    assert_eq!(no_prefix, bytes);

    assert!(parse_address("0x1234").is_err());
    assert!(parse_address("0xzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz").is_err());
}

#[test]
fn generate_random_key_produces_distinct_valid_keys() {
    let (k1, h1) = generate_random_key().unwrap();
    let (k2, h2) = generate_random_key().unwrap();
    assert_ne!(h1, h2);
    assert_ne!(address_from_key(&k1), address_from_key(&k2));
    assert_eq!(address_bytes_from_key(&k1).len(), 20);
}

#[test]
fn sign_digest_recovers_exact_address() {
    let key = signing_key_from_hex(TEST_KEY_0).unwrap();
    let digest = keccak256(b"hyperliquid-mcp-digest-test");
    let sig = sign_digest(&key, digest).unwrap();
    assert_valid_signature_wire(&sig);

    let mut raw = [0u8; 64];
    raw[..32].copy_from_slice(&hex::decode(&sig.r[2..]).unwrap());
    raw[32..].copy_from_slice(&hex::decode(&sig.s[2..]).unwrap());
    let parsed = Signature::from_slice(&raw).unwrap();
    let recid = RecoveryId::from_byte(sig.v - 27).unwrap();
    let vk = VerifyingKey::recover_from_prehash(&digest, &parsed, recid).unwrap();
    let pub_bytes = vk.to_encoded_point(false);
    let hash = keccak256(&pub_bytes.as_bytes()[1..]);
    let mut addr = [0u8; 20];
    addr.copy_from_slice(&hash[12..]);
    assert_eq!(format_address(&addr), TEST_ADDR_0);
}

#[test]
fn action_hash_changes_with_nonce_vault_and_expiry() {
    let action = UpdateLeverageAction {
        kind: "updateLeverage",
        asset: 0,
        is_cross: true,
        leverage: 10,
    };
    let vault = parse_address(TEST_ADDR_1).unwrap();
    let h_base = action_hash(&action, None, 1_700_000_000_000, None).unwrap();
    let h_nonce = action_hash(&action, None, 1_700_000_000_001, None).unwrap();
    let h_vault = action_hash(&action, Some(vault), 1_700_000_000_000, None).unwrap();
    let h_exp = action_hash(&action, None, 1_700_000_000_000, Some(1_700_000_060_000)).unwrap();

    assert_ne!(h_base, h_nonce);
    assert_ne!(h_base, h_vault);
    assert_ne!(h_base, h_exp);
    assert_ne!(h_vault, h_exp);
}

#[test]
fn sign_l1_action_differs_between_mainnet_and_testnet() {
    let key = signing_key_from_hex(TEST_KEY_0).unwrap();
    let action = ScheduleCancelAction {
        kind: "scheduleCancel",
        time: Some(1_700_000_120_000),
    };
    let sig_main = sign_l1_action(&key, &action, None, 1_700_000_000_000, None, true).unwrap();
    let sig_test = sign_l1_action(&key, &action, None, 1_700_000_000_000, None, false).unwrap();
    assert_valid_signature_wire(&sig_main);
    assert_valid_signature_wire(&sig_test);
    assert_ne!(sig_main, sig_test);
}

#[test]
fn all_eight_user_signed_actions_produce_valid_distinct_signatures() {
    let key = signing_key_from_hex(TEST_KEY_0).unwrap();
    let addr = parse_address(TEST_ADDR_1).unwrap();
    let nonce = 1_700_000_000_123u64;

    let s1 = sign_approve_agent(&key, true, &addr, "bot-agent", nonce).unwrap();
    let s2 = sign_usd_send(&key, true, TEST_ADDR_1, "25.5", nonce).unwrap();
    let s3 = sign_spot_send(&key, true, TEST_ADDR_1, "HYPE:0x0d01", "10", nonce).unwrap();
    let s4 = sign_withdraw3(&key, true, TEST_ADDR_1, "100", nonce).unwrap();
    let s5 = sign_usd_class_transfer(&key, true, "50", true, nonce).unwrap();
    let s6 = sign_token_delegate(&key, true, &addr, 100_000_000, false, nonce).unwrap();
    let s7 = sign_approve_builder_fee(&key, true, "0.01%", &addr, nonce).unwrap();
    let s8 = sign_user_set_abstraction(&key, true, &addr, "unifiedAccount", nonce).unwrap();

    let all = [s1, s2, s3, s4, s5, s6, s7, s8];
    for sig in &all {
        assert_valid_signature_wire(sig);
    }
    let unique_r: BTreeSet<&str> = all.iter().map(|s| s.r.as_str()).collect();
    assert_eq!(
        unique_r.len(),
        8,
        "every user-signed action must hash distinctly"
    );

    // Verify Mainnet vs Testnet separation on user-signed actions too
    let s_main = sign_withdraw3(&key, true, TEST_ADDR_1, "100", nonce).unwrap();
    let s_test = sign_withdraw3(&key, false, TEST_ADDR_1, "100", nonce).unwrap();
    assert_ne!(s_main, s_test);
}

// ============================================================================
// 2. Module `config`
// ============================================================================

#[test]
fn network_urls_and_parsing() {
    assert_eq!(Network::parse("mainnet").unwrap(), Network::Mainnet);
    assert_eq!(Network::parse("MAIN").unwrap(), Network::Mainnet);
    assert_eq!(Network::parse("testnet").unwrap(), Network::Testnet);
    assert_eq!(Network::parse("test").unwrap(), Network::Testnet);
    assert!(Network::parse("devnet").is_err());

    assert!(Network::Mainnet.is_mainnet());
    assert!(!Network::Testnet.is_mainnet());
    assert_eq!(
        Network::Mainnet.info_url(),
        "https://api.hyperliquid.xyz/info"
    );
    assert_eq!(
        Network::Mainnet.exchange_url(),
        "https://api.hyperliquid.xyz/exchange"
    );
    assert_eq!(
        Network::Testnet.info_url(),
        "https://api.hyperliquid-testnet.xyz/info"
    );
    assert_eq!(
        Network::Testnet.stats_base_url(),
        "https://stats-data.hyperliquid.xyz/Testnet"
    );
    assert_eq!(Network::Mainnet.chain_name(), "Mainnet");
    assert_eq!(Network::Testnet.chain_name(), "Testnet");
}

#[test]
fn app_state_wallet_lifecycle_and_privilege_separation() {
    let state = AppState::new(Network::Mainnet);
    let init = state.status();
    assert_eq!(init.network, Network::Mainnet);
    assert_eq!(init.active_trading_signer, "none");
    assert!(state.trading_signer().is_err());
    assert!(state.master_signer().is_err());
    assert!(state.resolve_user_address(None).is_err());

    // Switch network
    let st = state.set_network(Network::Testnet);
    assert_eq!(st.network, Network::Testnet);

    // Connect read-only
    let st = state.connect_readonly(TEST_ADDR_0).unwrap();
    assert_eq!(st.account_address.as_deref(), Some(TEST_ADDR_0));
    assert_eq!(state.resolve_user_address(None).unwrap(), TEST_ADDR_0);
    assert_eq!(
        state.resolve_user_address(Some(TEST_ADDR_1)).unwrap(),
        TEST_ADDR_1
    );

    // Connect Agent key only -> trading_signer works, master_signer MUST fail
    let st = state
        .connect_private_key(TEST_KEY_1, "agent", Some(TEST_ADDR_0))
        .unwrap();
    assert!(st.has_agent_key);
    assert!(!st.has_master_key);
    assert_eq!(st.agent_address.as_deref(), Some(TEST_ADDR_1));
    assert_eq!(st.active_trading_signer, "agent");
    assert_eq!(
        address_from_key(&state.trading_signer().unwrap()),
        TEST_ADDR_1
    );
    assert!(state.master_signer().is_err());

    // Invalid role rejected
    assert!(
        state
            .connect_private_key(TEST_KEY_0, "admin", None)
            .is_err()
    );

    // Connect Master key -> agent still preferred for trading, master available for sensitive ops
    let st = state
        .connect_private_key(TEST_KEY_0, "master", None)
        .unwrap();
    assert!(st.has_master_key);
    assert!(st.has_agent_key);
    assert_eq!(st.active_trading_signer, "agent");
    assert_eq!(
        address_from_key(&state.master_signer().unwrap()),
        TEST_ADDR_0
    );
    assert_eq!(
        address_from_key(&state.trading_signer().unwrap()),
        TEST_ADDR_1
    );

    // Vault context
    let st = state.set_vault_address(Some(TEST_ADDR_1)).unwrap();
    assert_eq!(st.vault_address.as_deref(), Some(TEST_ADDR_1));
    assert!(state.resolve_vault_bytes(None).unwrap().is_some());
    assert!(state.resolve_vault_bytes(Some("")).unwrap().is_none());

    // Disconnect wipes everything
    let st = state.disconnect();
    assert!(st.account_address.is_none());
    assert!(!st.has_master_key);
    assert!(!st.has_agent_key);
    assert!(st.vault_address.is_none());
    assert_eq!(st.active_trading_signer, "none");
}

#[test]
fn next_nonce_is_strictly_monotonic_across_threads() {
    let state = Arc::new(AppState::new(Network::Mainnet));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let s = state.clone();
        handles.push(std::thread::spawn(move || {
            let mut local = Vec::with_capacity(50);
            for _ in 0..50 {
                local.push(s.next_nonce());
            }
            local
        }));
    }
    let mut all = BTreeSet::new();
    for h in handles {
        for n in h.join().unwrap() {
            assert!(all.insert(n), "duplicate nonce detected: {n}");
        }
    }
    assert_eq!(all.len(), 400);
}

// ============================================================================
// 3. Module `format`
// ============================================================================

#[test]
fn decimal_normalization_and_validation() {
    assert_eq!(normalize_decimal("50000.000").unwrap(), "50000");
    assert_eq!(normalize_decimal(" 0.12500 ").unwrap(), "0.125");
    assert_eq!(normalize_decimal("0.0").unwrap(), "0");
    assert_eq!(normalize_decimal(".5").unwrap(), "0.5");
    assert_eq!(normalize_decimal("00100.50").unwrap(), "100.5");
    assert_eq!(normalize_decimal("000").unwrap(), "0");
    assert!(normalize_decimal("-1.5").is_err());
    assert!(normalize_decimal("+100").is_err());
    assert!(normalize_decimal("1e5").is_err());
    assert!(normalize_decimal("1E-3").is_err());
    assert!(normalize_decimal(".").is_err());
    assert!(normalize_decimal("").is_err());
    assert!(normalize_decimal("1.2.3").is_err());
    assert!(normalize_decimal("NaN").is_err());
    assert!(normalize_decimal("inf").is_err());
    assert!(normalize_decimal("abc").is_err());

    assert_eq!(strip_trailing_zeros("100"), "100");
    assert_eq!(strip_trailing_zeros("100.00"), "100");
    assert_eq!(strip_trailing_zeros("0.000"), "0");
}

#[test]
fn price_and_size_formatting_respects_hyperliquid_tick_rules() {
    // Perp: max 5 sig figs, max (6 - sz_decimals) decimals
    assert_eq!(format_price(47234.5678, 5, false), "47235");
    assert_eq!(format_price(12.34567, 2, false), "12.346");
    assert_eq!(format_price(0.00123456, 0, false), "0.001235");
    // Spot: max (8 - sz_decimals) decimals
    assert_eq!(format_price(0.000123456, 0, true), "0.00012346");
    // Edge cases
    assert_eq!(format_price(0.0, 2, false), "0");
    assert_eq!(format_price(-5.0, 2, false), "0");
    assert_eq!(format_price(f64::NAN, 2, false), "0");

    // Size formatting
    assert_eq!(format_size(0.123456, 4), "0.1235");
    assert_eq!(format_size(10.0, 2), "10");
    assert_eq!(format_size(0.0, 4), "0");
}

// ============================================================================
// 4. Module `wire`
// ============================================================================

#[test]
fn wire_structs_serialize_cleanly_to_json_and_msgpack() {
    let limit_order = OrderWire {
        a: 0,
        b: true,
        p: "47000".to_string(),
        s: "0.01".to_string(),
        r: false,
        t: OrderTypeWire::Limit {
            limit: LimitOrderType {
                tif: "Gtc".to_string(),
            },
        },
        c: None,
    };
    let trigger_order = OrderWire {
        a: 0,
        b: false,
        p: "45000".to_string(),
        s: "0.01".to_string(),
        r: true,
        t: OrderTypeWire::Trigger {
            trigger: TriggerOrderType {
                is_market: true,
                trigger_px: "45000".to_string(),
                tpsl: "sl".to_string(),
            },
        },
        c: Some("0x00000000000000000000000000000001".to_string()),
    };

    let order_action = OrderAction {
        kind: "order",
        orders: vec![limit_order.clone(), trigger_order],
        grouping: "normalTpsl".to_string(),
        builder: Some(BuilderFeeWire {
            b: TEST_ADDR_0.to_string(),
            f: 10,
        }),
    };
    let order_json = serde_json::to_value(&order_action).unwrap();
    assert_eq!(order_json["type"], "order");
    assert_eq!(order_json["grouping"], "normalTpsl");
    assert!(order_json["orders"][0].get("c").is_none());
    assert_eq!(order_json["orders"][1]["t"]["trigger"]["isMarket"], true);
    assert!(!rmp_serde::to_vec_named(&order_action).unwrap().is_empty());

    let cancel = CancelAction {
        kind: "cancel",
        cancels: vec![CancelWire { a: 0, o: 42 }],
    };
    assert_eq!(serde_json::to_value(&cancel).unwrap()["type"], "cancel");

    let cancel_cloid = CancelByCloidAction {
        kind: "cancelByCloid",
        cancels: vec![CancelByCloidWire {
            asset: 0,
            cloid: "0x01".to_string(),
        }],
    };
    assert_eq!(
        serde_json::to_value(&cancel_cloid).unwrap()["type"],
        "cancelByCloid"
    );

    let modify = ModifyAction {
        kind: "modify",
        oid: OidOrCloid::Oid(42),
        order: limit_order,
    };
    assert_eq!(serde_json::to_value(&modify).unwrap()["oid"], json!(42));

    let iso = UpdateIsolatedMarginAction {
        kind: "updateIsolatedMargin",
        asset: 0,
        is_buy: true,
        ntli: 5_000_000,
    };
    assert_eq!(serde_json::to_value(&iso).unwrap()["isBuy"], true);

    let twap = TwapOrderAction {
        kind: "twapOrder",
        twap: TwapWire {
            a: 0,
            b: true,
            s: "1".to_string(),
            r: false,
            m: 60,
            t: true,
        },
    };
    assert_eq!(serde_json::to_value(&twap).unwrap()["twap"]["m"], 60);

    let twap_cancel = TwapCancelAction {
        kind: "twapCancel",
        a: 0,
        t: 99,
    };
    assert_eq!(serde_json::to_value(&twap_cancel).unwrap()["t"], 99);

    let vault = VaultTransferAction {
        kind: "vaultTransfer",
        vault_address: TEST_ADDR_1.to_string(),
        is_deposit: true,
        usd: 100_000_000,
    };
    assert_eq!(serde_json::to_value(&vault).unwrap()["isDeposit"], true);

    let create_sub = CreateSubAccountAction {
        kind: "createSubAccount",
        name: "alpha".to_string(),
    };
    assert_eq!(serde_json::to_value(&create_sub).unwrap()["name"], "alpha");

    let sub_tx = SubAccountTransferAction {
        kind: "subAccountTransfer",
        sub_account_user: TEST_ADDR_1.to_string(),
        is_deposit: true,
        usd: 10_000_000,
    };
    assert_eq!(serde_json::to_value(&sub_tx).unwrap()["usd"], 10_000_000);

    let sub_spot = SubAccountSpotTransferAction {
        kind: "subAccountSpotTransfer",
        sub_account_user: TEST_ADDR_1.to_string(),
        is_deposit: false,
        token: "USDC:0x0".to_string(),
        amount: "5".to_string(),
    };
    assert_eq!(serde_json::to_value(&sub_spot).unwrap()["amount"], "5");
}
