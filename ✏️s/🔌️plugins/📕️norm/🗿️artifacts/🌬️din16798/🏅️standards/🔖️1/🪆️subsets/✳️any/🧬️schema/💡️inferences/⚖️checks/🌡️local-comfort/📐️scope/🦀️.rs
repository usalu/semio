//! 📐️ The German Category II indoor environment scope shared by the assessments.

use semio_s_artifact_norm_din16798_model::ZoneDocument;

/// 🇩🇪 Confirm the Category II room uses and activity modelled under NA.1 and NA.2.
pub(super) fn german_category_ii_room(zone: &ZoneDocument) -> bool {
    matches!(zone.comfort_category.trim().to_ascii_uppercase().as_str(), "II" | "2")
        && matches!(zone.usage_type.trim().to_ascii_lowercase().as_str(), "office" | "meeting" | "classroom")
        && zone.metabolic_rate_met.is_finite()
        && (zone.metabolic_rate_met - 1.2).abs() <= 1e-12
}
