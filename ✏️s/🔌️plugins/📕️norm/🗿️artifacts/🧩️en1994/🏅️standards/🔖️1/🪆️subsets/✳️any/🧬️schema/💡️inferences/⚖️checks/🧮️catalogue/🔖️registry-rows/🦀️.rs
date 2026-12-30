//! 🔖️ Numbers the formulas take from the registry rows of EN 1994. A row holds one number or, for a table, the text `name value …; name value …`. The reads stay out of the read log: the checks cite their rows by name (`BASIS`, `constant_basis`), so a remedy that computes again cites nothing in the next check. A missing value logs its gap and refuses the check.

use semio_s_plugin_norm_compliance::{ndp, ndp_number, AnnexChoice, NdpEntryAnnex, NdpValue};

pub const CONNECTION_DEGREE: &str = "ndp.en1994.1-1.connection.min-degree";
pub const BAR_SPACING: &str = "ndp.en1994.1-1.crack.bar-spacing";
pub const VARIABLE_DEFLECTION: &str = "ndp.en1994.1-1.deflection.variable-divisor";
pub const COLUMN_WALL: &str = "ndp.en1994.1-1.local-buckling.column";
pub const LTB_IMPERFECTION: &str = "ndp.en1994.1-1.ltb.imperfection";
pub const STUD_STRENGTH: &str = "ndp.en1994.1-1.materials.stud-fu-max";
pub const PATCH_RESISTANCE: &str = "ndp.en1994.1-1.patch.resistance";
pub const REBAR_STRESS: &str = "ndp.en1994.1-1.rebar.stress-share";
pub const SHEAR_BUCKLING: &str = "ndp.en1994.1-1.shear-buckling.eta";
pub const SHEETING_DEFLECTION: &str = "ndp.en1994.1-1.sheeting.deflection-divisor";
pub const SLAB_THICKNESS: &str = "ndp.en1994.1-1.slab.min-thickness";
pub const SLAB_TOP_REINFORCEMENT: &str = "ndp.en1994.1-1.slab.min-top-reinforcement";
pub const SLAB_SHEAR: &str = "ndp.en1994.1-1.slab.punching";
pub const STUD_SPACING: &str = "ndp.en1994.1-1.stud.max-spacing";
pub const STRAINS: &str = "ndp.en1994.1-1.strain.limits";
pub const CRITICAL_TEMPERATURE: &str = "ndp.en1994.1-2.critical-temperature";
pub const SLAB_INSULATION: &str = "ndp.en1994.1-2.slab.insulation-thickness";
pub const DAMAGE_EQUIVALENCE: &str = "ndp.en1994.2.fatigue.damage-equivalence";
pub const FATIGUE_DETAILS: &str = "ndp.en1994.2.fatigue.detail-categories";
pub const STUD_FATIGUE: &str = "ndp.en1994.2.fatigue.stud-curve";
pub const TRAFFIC_LANES: &str = "ndp.en1994.2.lm1.lanes";

/// 📚️ Every row of this module.
pub const ROWS: [&str; 21] = [
    CONNECTION_DEGREE, BAR_SPACING, VARIABLE_DEFLECTION, COLUMN_WALL, LTB_IMPERFECTION, STUD_STRENGTH, PATCH_RESISTANCE, REBAR_STRESS, SHEAR_BUCKLING, SHEETING_DEFLECTION,
    SLAB_THICKNESS, SLAB_TOP_REINFORCEMENT, SLAB_SHEAR, STUD_SPACING, STRAINS, CRITICAL_TEMPERATURE, SLAB_INSULATION, DAMAGE_EQUIVALENCE, FATIGUE_DETAILS, STUD_FATIGUE, TRAFFIC_LANES,
];

/// 🧾️ The named values of a table row; empty when the row is missing or holds no text.
pub fn parts(id: &str, annex: AnnexChoice) -> Vec<(&'static str, Vec<f64>)> {
    let Some(NdpValue::Text(text)) = ndp(id).map(|entry| entry.value(annex)) else { return Vec::new() };
    text.split(';')
        .filter_map(|part| {
            let mut words = part.split_whitespace();
            let name = words.next()?;
            Some((name, words.map(str::parse::<f64>).collect::<Result<Vec<f64>, _>>().ok()?))
        })
        .collect()
}

/// 🔢️ The `N` values under `name` for the annex; NaN and a logged gap when the row does not hold them.
pub fn values_for<const N: usize>(id: &str, name: &str, annex: AnnexChoice) -> [f64; N] {
    parts(id, annex).into_iter().find(|(key, _)| *key == name).and_then(|(_, values)| values.try_into().ok()).unwrap_or_else(|| [ndp_number(id, annex) * f64::NAN; N])
}

/// 🔢️ The `N` values under `name` of a row that is equal in both annexes.
pub fn values<const N: usize>(id: &str, name: &str) -> [f64; N] {
    values_for(id, name, AnnexChoice::En)
}

/// 🔢️ The single value under `name` of a row that is equal in both annexes.
pub fn value(id: &str, name: &str) -> f64 {
    let [value]: [f64; 1] = values(id, name);
    value
}

/// 🔢️ The number of a row with one value that is equal in both annexes.
pub fn number(id: &str) -> f64 {
    match ndp(id).map(|entry| entry.value(AnnexChoice::En)) {
        Some(NdpValue::Number(value)) => value,
        _ => ndp_number(id, AnnexChoice::En),
    }
}
