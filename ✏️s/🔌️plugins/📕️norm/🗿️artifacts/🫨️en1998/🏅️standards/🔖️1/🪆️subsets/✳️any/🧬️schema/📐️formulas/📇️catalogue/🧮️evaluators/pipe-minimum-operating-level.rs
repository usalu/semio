//! 📏️ Global pipeline deformation criterion under EN 1998-4 §5.2.1(2).

/// 🔧️ Returns the bounded deformation limit for a positive governing yield displacement.
pub fn deformation_limit(demand: f64, yielding: f64) -> Option<(f64, f64)> {
    if !demand.is_finite() || demand < 0.0 || !yielding.is_finite() || yielding <= 0.0 {
        return None;
    }
    let limit = 1.5 * yielding;
    limit.is_finite().then_some((demand, limit))
}
