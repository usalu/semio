/// 🧾 Whether the rectangular footing eccentricity requires a documented precaution assessment (EN 1997-1 6.5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrecautionReview { NotRequired, Unverified, Adequate, Inadequate }

/// 📏 Reviews the one-third threshold and the declared evidence, independently on each axis.
pub fn precaution_review(e: f64, dimension: f64, reference: &str, assessment: &str, conclusion: &str) -> PrecautionReview {
    if !e.is_finite() || !dimension.is_finite() || dimension <= 0.0 { return PrecautionReview::Unverified; }
    if e.abs() <= dimension / 3.0 { return PrecautionReview::NotRequired; }
    if reference.trim().is_empty() || assessment.trim().is_empty() { return PrecautionReview::Unverified; }
    match conclusion { "adequate" => PrecautionReview::Adequate, "inadequate" => PrecautionReview::Inadequate, _ => PrecautionReview::Unverified }
}
