//! Formatage et normalisation des prix et tailles selon les règles Hyperliquid.
//!
//! Règles officielles Hyperliquid :
//! - Aucun zéro superflu après la virgule (`"50000.0"` est refusé, `"50000"` est requis).
//! - Prix : au plus **5 chiffres significatifs** et au plus `(8 si Spot sinon 6) - sz_decimals`
//!   décimales (les prix entiers restent toujours valides).
//! - Taille : arrondie à `sz_decimals` décimales puis débarrassée des zéros finaux.

use litemcp::prelude::ToolError;

/// Normalise une chaîne décimale positive/nulle et supprime les zéros finaux superflus.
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
