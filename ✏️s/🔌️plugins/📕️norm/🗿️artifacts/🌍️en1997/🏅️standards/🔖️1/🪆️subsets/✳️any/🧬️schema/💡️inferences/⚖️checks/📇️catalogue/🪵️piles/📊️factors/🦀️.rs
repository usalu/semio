//! 🪵️ Pile correlation factors and material stiffness.

use semio_s_plugin_norm_compliance::AnnexChoice;

fn registry_pair(table: &str, row: u32, first: u8, annex: AnnexChoice) -> (f64, f64) {
    let id = |k: u8| format!("ndp.en1997.xi.{table}.n{row}.{k}");
    (semio_s_plugin_norm_compliance::ndp_number(&id(first), annex), semio_s_plugin_norm_compliance::ndp_number(&id(first + 1), annex))
}

fn tabulated_row(rows: &[u32], n: u32) -> u32 {
    rows.iter().rev().copied().find(|r| *r <= n).unwrap_or(rows[0])
}

/// 📐️ Correlation factors (ξ1, ξ2) from static load tests, read from the shared NDP registry (`ndp.en1997.xi.static.*`: EN 1997-1 Table A.9, DIN 1054 Table A 7.1 for the German annex, DE values unverified); `stiff` divides by 1.1 (ξ ≥ 1.0).
pub fn xi_static_tests(n: u32, annex: AnnexChoice, stiff: bool) -> (f64, f64) {
    let (x1, x2) = registry_pair("static", n.clamp(1, 5), 1, annex);
    if stiff { ((x1 / 1.1).max(1.0), (x2 / 1.1).max(1.0)) } else { (x1, x2) }
}

/// 📐️ Correlation factors (ξ3, ξ4) from ground-test profiles: `ndp.en1997.xi.ground.*` (EN 1997-1 Table A.10), the row of the largest tabulated n not above the number of profiles.
pub fn xi_ground_tests(n: u32) -> (f64, f64) {
    registry_pair("ground", tabulated_row(&[1, 2, 3, 4, 5, 7, 10], n.max(1)), 3, AnnexChoice::En)
}

/// 📐️ Correlation factors (ξ5, ξ6) from dynamic tests: `ndp.en1997.xi.dynamic.*` (EN 1997-1 Table A.11).
pub fn xi_dynamic_tests(n: u32) -> (f64, f64) {
    registry_pair("dynamic", tabulated_row(&[2, 5, 10, 15, 20], n.max(2)), 5, AnnexChoice::En)
}

/// 🧱️ Concrete strength classes of a pile shaft (EN 1992-1-1 Table 3.1, C12/15 to C50/60), the choices of the pile material.
pub const PILE_CONCRETE_CLASSES: [&str; 9] = ["C12/15", "C16/20", "C20/25", "C25/30", "C30/37", "C35/45", "C40/50", "C45/55", "C50/60"];

/// 🧱️ Secant modulus E_cm [Pa] of a concrete strength class from the shared registry rows `ndp.en1992.t3-1.ecm.*` (EN 1992-1-1 Table 3.1, one source for EN 1992 and the pile elastic shortening); `None` for a class outside [`PILE_CONCRETE_CLASSES`].
pub fn concrete_modulus_pa(class: &str) -> Option<f64> {
    let class = PILE_CONCRETE_CLASSES.iter().find(|known| known.eq_ignore_ascii_case(class.trim()))?;
    semio_s_plugin_norm_compliance::ndp_number_opt(&format!("ndp.en1992.t3-1.ecm.{}", class.to_ascii_lowercase().replace('/', "-")), AnnexChoice::En).map(|gpa| gpa * 1.0e9)
}

/// 🧱️ Elastic modulus E_c [Pa] of the pile shaft for the elastic shortening: the explicit modulus of the pile when it is above 0 (the override), else E_cm of its concrete class from the registry, else 0 (not given).
pub fn pile_elastic_modulus_pa(pile: &semio_s_artifact_norm_en1997_model::Pile) -> f64 {
    if pile.elastic_modulus > 0.0 {
        return pile.elastic_modulus;
    }
    pile.concrete_class.designation().and_then(concrete_modulus_pa).unwrap_or(0.0)
}

/// 📐️ Characteristic resistance min{mean/ξa; min/ξb} of a series of measured or calculated values.
pub fn characteristic_from_series(values: &[f64], xi_a: f64, xi_b: f64) -> (f64, f64, f64) {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    (mean, min, (mean / xi_a).min(min / xi_b))
}

