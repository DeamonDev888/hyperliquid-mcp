//! Formatage et normalisation des prix et tailles selon les règles Hyperliquid.
//!
//! Règles officielles Hyperliquid :
//! - Aucun zéro superflu après la virgule (`"50000.0"` est refusé, `"50000"` est requis).
//! - Prix : au plus **5 chiffres significatifs** et au plus `(8 si Spot sinon 6) - sz_decimals`
//!   décimales (les prix entiers restent toujours valides).
//! - Taille : arrondie à `sz_decimals` décimales puis débarrassée des zéros finaux.

use litemcp::prelude::ToolError;

/// Normalise une chaîne décimale positive/nulle et supprime les zéros finaux superflus.
///
/// Rejette explicitement la notation scientifique (`1e5`), les signes (`+100`, `-1`)
/// et les caractères non numériques qui seraient refusés en HTTP 422 par Hyperliquid.
pub fn normalize_decimal(raw: &str) -> Result<String, ToolError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ToolError::invalid_input(format!(
            "Invalid decimal number '{raw}'"
        )));
    }
    let mut dot_count = 0usize;
    let mut digit_count = 0usize;
    for b in trimmed.bytes() {
        match b {
            b'0'..=b'9' => digit_count += 1,
            b'.' => {
                dot_count += 1;
                if dot_count > 1 {
                    return Err(ToolError::invalid_input(format!(
                        "Invalid decimal number '{raw}'"
                    )));
                }
            }
            _ => {
                return Err(ToolError::invalid_input(format!(
                    "Invalid decimal number '{raw}': only non-negative plain decimals (digits and optional '.') are allowed"
                )));
            }
        }
    }
    if digit_count == 0 {
        return Err(ToolError::invalid_input(format!(
            "Invalid decimal number '{raw}'"
        )));
    }
    let val: f64 = trimmed
        .parse()
        .map_err(|_| ToolError::invalid_input(format!("Invalid decimal number '{raw}'")))?;
    if !val.is_finite() || val < 0.0 {
        return Err(ToolError::invalid_input(format!(
            "Number must be finite and non-negative, got '{raw}'"
        )));
    }
    let (int_part, frac_part) = match trimmed.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (trimmed, None),
    };
    let int_clean = int_part.trim_start_matches('0');
    let int_norm = if int_clean.is_empty() { "0" } else { int_clean };
    let combined = match frac_part {
        Some(f) => format!("{int_norm}.{f}"),
        None => int_norm.to_string(),
    };
    Ok(strip_trailing_zeros(&combined))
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
