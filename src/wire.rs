//! Structures wire canoniques des actions L1 Hyperliquid.
//!
//! ⚠️ **Important** : l'ordre des champs dans chaque struct est critique car
//! `rmp_serde::to_vec_named` sérialise les clés MessagePack dans l'ordre exact
//! de déclaration pour calculer le `connectionId` (`action_hash`).

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LimitOrderType {
    pub tif: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TriggerOrderType {
    #[serde(rename = "isMarket")]
    pub is_market: bool,
    #[serde(rename = "triggerPx")]
    pub trigger_px: String,
    pub tpsl: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum OrderTypeWire {
    Limit { limit: LimitOrderType },
    Trigger { trigger: TriggerOrderType },
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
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

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BuilderFeeWire {
    pub b: String,
    pub f: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct OrderAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub orders: Vec<OrderWire>,
    pub grouping: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builder: Option<BuilderFeeWire>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CancelWire {
    pub a: u32,
    pub o: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CancelAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub cancels: Vec<CancelWire>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CancelByCloidWire {
    pub asset: u32,
    pub cloid: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CancelByCloidAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub cancels: Vec<CancelByCloidWire>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum OidOrCloid {
    Oid(u64),
    Cloid(String),
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ModifyAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub oid: OidOrCloid,
    pub order: OrderWire,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UpdateLeverageAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub asset: u32,
    #[serde(rename = "isCross")]
    pub is_cross: bool,
    pub leverage: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UpdateIsolatedMarginAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub asset: u32,
    #[serde(rename = "isBuy")]
    pub is_buy: bool,
    pub ntli: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TwapWire {
    pub a: u32,
    pub b: bool,
    pub s: String,
    pub r: bool,
    pub m: u64,
    pub t: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TwapOrderAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub twap: TwapWire,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TwapCancelAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub a: u32,
    pub t: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ScheduleCancelAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct VaultTransferAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(rename = "vaultAddress")]
    pub vault_address: String,
    #[serde(rename = "isDeposit")]
    pub is_deposit: bool,
    pub usd: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CreateSubAccountAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SubAccountTransferAction {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(rename = "subAccountUser")]
    pub sub_account_user: String,
    #[serde(rename = "isDeposit")]
    pub is_deposit: bool,
    pub usd: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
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
