//! 🧱️ DIN 4108-3:2024-03 §5.3.2.1 selected masonry-cladding conditions.

use semio_s_plugin_norm_compliance::design_case::CaseValues;
use semio_s_plugin_norm_compliance::ndp_common;

/// 📏️ Assesses one documented cladding condition without certifying the entire wall.
pub(super) fn assess(values: &CaseValues) -> Option<bool> {
    if values.texts.get("masonry_cladding_basis")?.as_str() != "confirmed" || values.texts.get("masonry_cladding_evidence")?.trim().is_empty() { return None; }
    let (key, minimum, maximum) = match values.texts.get("masonry_cladding_route")?.as_str() {
        "mortared" => ("masonry_cladding_joint", ndp_common("ndp.din4108-3.masonry-cladding.joint-share-min"), Some(100.0)),
        "one-sided" => ("masonry_cladding_opening", ndp_common("ndp.din4108-3.masonry-cladding.opening"), None),
        _ => return None,
    };
    let value = *values.numbers.get(key)?;
    if !value.is_finite() || value < 0.0 || maximum.is_some_and(|max| value > max) { return None; }
    if key == "masonry_cladding_opening" { return (value == minimum).then_some(true); }
    Some(value >= minimum)
}
