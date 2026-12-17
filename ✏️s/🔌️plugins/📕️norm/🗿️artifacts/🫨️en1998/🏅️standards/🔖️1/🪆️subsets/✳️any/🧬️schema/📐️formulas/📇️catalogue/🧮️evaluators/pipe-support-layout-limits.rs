//! 📐️ Project-specific strain and equipment limits under EN 1998-4 §5.1(2).

/// 📄️ Admits a finite, nonnegative demand and limit from a documented and recognized authority.
pub fn verified_pair(authority: &str, reference: &str, pair: Option<(f64, f64)>) -> Option<(f64, f64)> {
    if !matches!(authority, "owner" | "manufacturer") || reference.trim().is_empty() {
        return None;
    }
    pair.filter(|(demand, limit)| demand.is_finite() && *demand >= 0.0 && limit.is_finite() && *limit >= 0.0)
}
