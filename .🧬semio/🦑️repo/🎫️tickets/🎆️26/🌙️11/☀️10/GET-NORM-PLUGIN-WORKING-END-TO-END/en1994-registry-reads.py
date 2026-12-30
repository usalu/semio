"""✂️ Cuts `reads-en1994.patch` from the live tree: the EN 1994 checks and oracles read the 21 rows of `en1994-registry-rows.py` instead of numbers in the code. It writes the changed files below the scratch folder given as argument and the patch into this folder, never into the live tree, and stops when an expected text is missing."""

import pathlib
import re
import subprocess
import sys

TICKET = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in TICKET.parents if (p / "🧰️framework").is_dir())
ANY = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any"
INFER = f"{ANY}/🧬️schema/💡️inferences"
CAT = f"{INFER}/⚖️checks/🧮️catalogue"
FILES, NEW = {}, {}


def text(path):
    """📖 The text under edit, read from the live tree once."""
    return FILES.setdefault(path, (ROOT / path).read_text(encoding="utf-8"))


def swap(path, *pairs, count=1):
    """🔁 Replaces texts that must occur exactly `count` times."""
    for old, new in pairs:
        found = text(path).count(old)
        assert found == count, (path[-60:], found, old[:120])
        FILES[path] = FILES[path].replace(old, new)


NEW[f"{CAT}/🔖️registry-rows/🦀️.rs"] = '''//! 🔖️ Numbers the formulas take from the registry rows of EN 1994. A row holds one number or, for a table, the text `name value …; name value …`. The reads stay out of the read log: the checks cite their rows by name (`BASIS`, `constant_basis`), so a remedy that computes again cites nothing in the next check. A missing value logs its gap and refuses the check.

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
'''

C = f"{CAT}/🦀️.rs"
swap(
    C,
    ("    pub const PATCH_BEARING_LENGTH_M: f64 = 0.1;\n}\nuse constants::*;", "    pub const PATCH_BEARING_LENGTH_M: f64 = 0.1;\n    /// 🧵 The largest reinforcement stress under the characteristic combination [Pa] (EN 1992-1-1 7.2(5)).\n    pub fn rebar_stress_limit_pa() -> f64 {\n        super::registry_rows::number(super::registry_rows::REBAR_STRESS) * REBAR_FSK\n    }\n}\nuse constants::*;"),
    ("//#region 🔖️Mounts\n", "//#region 🔖️Mounts\n#[path = \"🔖️registry-rows/🦀️.rs\"]\npub mod registry_rows;\n"),
    ("/// 🔍 C-01 validity ranges: C20/25..C60/75, S235..S460, f_u,stud ≤ 500 MPa.", "/// 🔩 Largest ultimate strength of a stud in P_Rd [Pa] (cl. 6.6.3.1).\npub fn stud_strength_limit_pa() -> f64 {\n    registry_rows::number(registry_rows::STUD_STRENGTH) * 1e6\n}\n\n/// 🔍 C-01 validity ranges: C20/25..C60/75, S235..S460 and the stud strength of [`stud_strength_limit_pa`]."),
    ("    let u = stud_fu_pa / 1e6;\n", "    let u = stud_fu_pa / 1e6;\n    let u_max = stud_strength_limit_pa() / 1e6;\n"),
    ("} else if u > 500.0 + 1e-9 {", "} else if u > u_max + 1e-9 {"),
    ('(format!("f_u,stud = {u:.0} MPa above 500 MPa"), format!("f_u,Bolzen = {u:.0} MPa über 500 MPa"))', '(format!("f_u,stud = {u:.0} MPa above {u_max:.0} MPa"), format!("f_u,Bolzen = {u:.0} MPa über {u_max:.0} MPa"))'),
    ("    if !ductile || le_m > 25.0 { return 1.0; }\n    (1.0 - (355e6 / fy_pa) * (0.75 - 0.03 * le_m)).max(0.4)\n", "    let of = |name: &str| registry_rows::value(registry_rows::CONNECTION_DEGREE, name);\n    if !ductile || le_m > of(\"span-limit\") { return 1.0; }\n    (1.0 - (of(\"reference-strength\") * 1e6 / fy_pa) * (of(\"constant\") - of(\"slope\") * le_m)).max(of(\"floor\"))\n"),
    ("/// 🔩 C-20 longitudinal spacing utilisation of one gap", "/// 🔩 Largest longitudinal stud spacing (cl. 6.6.5.5): the factor of the concrete height h_c and the absolute limit [m].\npub fn stud_spacing_maximum() -> (f64, f64) {\n    let of = |name: &str| registry_rows::value(registry_rows::STUD_SPACING, name);\n    (of(\"slab-factor\"), of(\"limit\") / 1000.0)\n}\n\n/// 🔩 C-20 longitudinal spacing utilisation of one gap"),
    ("    let rules: [(f64, &'static str); 2] = [(5.0 * d_m / s_long_m.max(1e-9), \"s_long >= 5d\"), (s_long_m / (6.0 * hc_m).min(0.8).max(1e-9), \"s_long <= min(6hc, 800)\")];", "    let (factor, limit) = stud_spacing_maximum();\n    let rules: [(f64, &'static str); 2] = [(5.0 * d_m / s_long_m.max(1e-9), \"s_long >= 5d\"), (s_long_m / (factor * hc_m).min(limit).max(1e-9), \"s_long <= min(6hc, 800)\")];"),
    ("    let alpha = match (welded, h_over_b <= 2.0) {\n        (false, true) => 0.21,\n        (false, false) => 0.34,\n        (true, true) => 0.49,\n        (true, false) => 0.76,\n    };\n    let phi = 0.5 * (1.0 + alpha * (lam - 0.2) + lam * lam);\n    (lam, ", "    let of = |name: &str| registry_rows::value(registry_rows::LTB_IMPERFECTION, name);\n    let [stocky, slender]: [f64; 2] = registry_rows::values(registry_rows::LTB_IMPERFECTION, if welded { \"welded\" } else { \"rolled\" });\n    let alpha = if h_over_b <= of(\"depth-limit\") { stocky } else { slender };\n    let phi = 0.5 * (1.0 + alpha * (lam - of(\"plateau\")) + lam * lam);\n    (lam, "),
    ("/// 🧵 EN 1992-1-1 Table 7.3N maximum bar spacing", "/// 🧵 The smallest crack width with a column in the bar spacing table [m].\npub fn tabulated_crack_width_m() -> f64 {\n    let [_, _, smallest]: [f64; 3] = registry_rows::values(registry_rows::BAR_SPACING, \"wk\");\n    smallest / 1000.0\n}\n\n/// 🧵 EN 1992-1-1 Table 7.3N maximum bar spacing"),
    ("    let rows: [(f64, [f64; 3]); 6] = [\n        (160.0, [300.0, 300.0, 200.0]),\n        (200.0, [300.0, 250.0, 150.0]),\n        (240.0, [250.0, 200.0, 100.0]),\n        (280.0, [200.0, 150.0, 50.0]),\n        (320.0, [150.0, 100.0, 0.0]),\n        (360.0, [100.0, 50.0, 0.0]),\n    ];\n    let col = if wk_m >= 0.4e-3 - 1e-12 { 0 } else if wk_m >= 0.3e-3 - 1e-12 { 1 } else { 2 };\n    let s = sigma_s / 1e6;\n    if s > 360.0 { return None; }\n    if s <= 160.0 { return Some(rows[0].1[col] / 1000.0); }\n",
     "    let widths: [f64; 3] = registry_rows::values(registry_rows::BAR_SPACING, \"wk\");\n    let col = widths.iter().position(|width| wk_m >= width / 1000.0 - 1e-12).unwrap_or(2);\n    let rows: Vec<(f64, f64)> = registry_rows::parts(registry_rows::BAR_SPACING, semio_s_plugin_norm_compliance::AnnexChoice::En).into_iter().filter_map(|(name, spacing)| Some((name.parse().ok()?, *spacing.get(col)?))).collect();\n    let s = sigma_s / 1e6;\n    let first = rows.first()?;\n    if s <= first.0 { return Some(first.1 / 1000.0); }\n"),
    ("            return Some((w[0].1[col] + t * (w[1].1[col] - w[0].1[col])) / 1000.0);", "            return Some((w[0].1 + t * (w[1].1 - w[0].1)) / 1000.0);"),
    ("    let k = (1.0 + (200.0 / (dp * 1e3)).sqrt()).min(2.0);\n    let rho = (ap / (bo * dp)).min(0.02);\n    let v_c = 0.18 / gamma_c * k * (100.0 * rho * fck).powf(1.0 / 3.0);\n    let v_min = 0.035 * k.powf(1.5) * fck.sqrt();\n", "    let of = |name: &str| registry_rows::value(registry_rows::SLAB_SHEAR, name);\n    let k = (1.0 + (of(\"size\") / (dp * 1e3)).sqrt()).min(of(\"size-limit\"));\n    let rho = (ap / (bo * dp)).min(of(\"ratio-limit\"));\n    let v_c = of(\"strength\") / gamma_c * k * (100.0 * rho * fck).powf(1.0 / 3.0);\n    let v_min = of(\"minimum\") * k.powf(1.5) * fck.sqrt();\n"),
    ("    let c_crit = 4.0 * a_m + 2.0 * PI * 2.0 * dp;\n    let k = (1.0 + (0.2 / dp).sqrt()).min(2.0);\n    let rho = (ap / (bo.max(1e-9) * dp)).min(0.02);\n", "    let of = |name: &str| registry_rows::value(registry_rows::SLAB_SHEAR, name);\n    let c_crit = 4.0 * a_m + 2.0 * PI * of(\"perimeter\") * dp;\n    let k = (1.0 + (of(\"size\") / 1000.0 / dp).sqrt()).min(of(\"size-limit\"));\n    let rho = (ap / (bo.max(1e-9) * dp)).min(of(\"ratio-limit\"));\n"),
    ("    let v_min = 0.035 * k.powf(1.5) * fck.sqrt();\n    let v_c = 0.18 / gamma_c * k * (100.0 * rho * fck).powf(1.0 / 3.0);\n    c_crit", "    let v_min = of(\"minimum\") * k.powf(1.5) * fck.sqrt();\n    let v_c = of(\"strength\") / gamma_c * k * (100.0 * rho * fck).powf(1.0 / 3.0);\n    c_crit"),
    ("    let m = mu0.clamp(0.013, 0.99);\n    39.19 * (1.0 / (0.9674 * m.powf(3.833)) - 1.0).ln() + 482.0\n", "    let of = |name: &str| registry_rows::value(registry_rows::CRITICAL_TEMPERATURE, name);\n    let m = mu0.min(0.99).max(of(\"minimum\"));\n    of(\"factor\") * (1.0 / (of(\"scale\") * m.powf(of(\"exponent\"))) - 1.0).ln() + of(\"offset\")\n"),
    ("        NonlinearInput { fyd, fcd, as_m2, y_rebar_m, fsd: REBAR_FSK / 1.15, eps_c2: 2.0e-3, eps_cu: 3.5e-3, eps_su: 0.02 }", "        let strain = |name: &str| registry_rows::value(registry_rows::STRAINS, name) / 1000.0;\n        NonlinearInput { fyd, fcd, as_m2, y_rebar_m, fsd: REBAR_FSK / 1.15, eps_c2: strain(\"parabola\"), eps_cu: strain(\"concrete\"), eps_su: strain(\"steel\") }"),
    ("    let kf = 6.0 + 2.0 * (hw_m / a_m).powi(2);\n", "    let of = |name: &str| registry_rows::value(registry_rows::PATCH_RESISTANCE, name);\n    let [plate, panel]: [f64; 2] = registry_rows::values(registry_rows::PATCH_RESISTANCE, \"buckling\");\n    let kf = plate + panel * (hw_m / a_m).powi(2);\n"),
    ("    let fcr = 0.9 * kf * E_A * tw_m.powi(3) / hw_m;", "    let fcr = of(\"critical\") * kf * E_A * tw_m.powi(3) / hw_m;"),
    ("    if lambda > 0.5 {\n        m2 = 0.02 * (hw_m / tf_m).powi(2);", "    if lambda > of(\"slenderness\") {\n        m2 = of(\"stretch\") * (hw_m / tf_m).powi(2);"),
    ("    let chi = (0.5 / lambda.max(1e-9)).min(1.0);\n    (chi * ly", "    let chi = (of(\"reduction\") / lambda.max(1e-9)).min(1.0);\n    (chi * ly"),
    ("    (0.8 * f_ed / f_rd.max(1e-9) + m_ed / m_rd.max(1e-9)) / 1.4\n", "    let [factor, limit]: [f64; 2] = registry_rows::values(registry_rows::PATCH_RESISTANCE, \"interaction\");\n    (factor * f_ed / f_rd.max(1e-9) + m_ed / m_rd.max(1e-9)) / limit\n"),
    ("    let axle_kn = if german_annex { [240.0, 160.0, 80.0] } else { [300.0, 200.0, 100.0] };\n    let udl_kpa = [9.0, 2.5, 2.5];\n", "    let annex = if german_annex { semio_s_plugin_norm_compliance::AnnexChoice::De } else { semio_s_plugin_norm_compliance::AnnexChoice::En };\n    let [axle_kn, udl_kpa]: [[f64; 3]; 2] = [\"axle\", \"area\"].map(|name| registry_rows::values_for(registry_rows::TRAFFIC_LANES, name, annex));\n"),
    ("pub const LANE_WIDTH_M: f64 = 3.0;", "pub fn lane_width_m() -> f64 {\n    registry_rows::value(registry_rows::TRAFFIC_LANES, \"width\")\n}"),
    ("(spacing_m / LANE_WIDTH_M)", "(spacing_m / lane_width_m())"),
    ("udl_n_m2 * LANE_WIDTH_M;", "udl_n_m2 * lane_width_m();"),
)

K = f"{INFER}/⚖️checks/🦀️.rs"
swap(
    K,
    ("    /// 📐️ EN 1994-1-1 §6.6.5.5 — maximum stud spacing factor × concrete height h_c.\n    pub const STUD_SPACING_MAX_HC_FACTOR: f64 = 6.0;\n    /// 📐️ EN 1994-1-1 §6.6.5.5 — absolute maximum stud spacing [m].\n    pub const STUD_SPACING_MAX_ABS_M: f64 = 0.800;\n", ""),
    ("        let s_max = (STUD_SPACING_MAX_HC_FACTOR * h_c).min(STUD_SPACING_MAX_ABS_M);\n", "        let (factor, limit) = cat::stud_spacing_maximum();\n        let s_max = (factor * h_c).min(limit);\n"),
    ("        let eta = if f_y_pa <= 460e6 { 1.2 } else { 1.0 };\n        (steel.h_w_m() / steel.tw_m.max(1e-6)) / (72.0 * eps / eta)", "        let of = |name: &str| cat::registry_rows::value(cat::registry_rows::SHEAR_BUCKLING, name);\n        let [usual, high_strength]: [f64; 2] = cat::registry_rows::values(cat::registry_rows::SHEAR_BUCKLING, \"eta\");\n        let eta = if f_y_pa <= of(\"strength-limit\") * 1e6 { usual } else { high_strength };\n        (steel.h_w_m() / steel.tw_m.max(1e-6)) / (of(\"slenderness\") * eps / eta)"),
    ("    pub const STUD_DELTA_TAU_C_PA: f64 = 90e6;\n    pub const STUD_N_REF: f64 = 2.0e6;\n    pub const STUD_FATIGUE_SLOPE_M: f64 = 8.0;\n", ""),
    ("        match detail {\n            FatigueDetail::StudWelded => 80e6,\n            FatigueDetail::ShearConnector => 71e6,\n            FatigueDetail::Reinforcement => 90e6,\n            FatigueDetail::FlangeButtWeld => 71e6,\n        }\n", "        let name = match detail {\n            FatigueDetail::StudWelded => \"stud-welded\",\n            FatigueDetail::ShearConnector => \"shear-connector\",\n            FatigueDetail::Reinforcement => \"reinforcement\",\n            FatigueDetail::FlangeButtWeld => \"flange-butt-weld\",\n        };\n        rows::value(rows::FATIGUE_DETAILS, name) * 1e6\n"),
    ("    use semio_s_artifact_norm_en1994_checks_catalogue_fatigue as fatigue;\n\n    /// 🌉️ Detail category", "    use crate::catalogue::registry_rows as rows;\n    use semio_s_artifact_norm_en1994_checks_catalogue_fatigue as fatigue;\n\n    /// 🌉️ Detail category"),
    ("        fatigue::Curve { delta_c_pa: steel_detail_category_pa(detail), n_ref: STUD_N_REF, m: 3.0, gamma", "        fatigue::Curve { delta_c_pa: steel_detail_category_pa(detail), n_ref: rows::value(rows::FATIGUE_DETAILS, \"cycles\") * 1e6, m: rows::value(rows::FATIGUE_DETAILS, \"slope\"), gamma"),
    ("        fatigue::Curve { delta_c_pa: STUD_DELTA_TAU_C_PA, n_ref: STUD_N_REF, m: STUD_FATIGUE_SLOPE_M, gamma", "        let of = |name: &str| rows::value(rows::STUD_FATIGUE, name);\n        fatigue::Curve { delta_c_pa: of(\"category\") * 1e6, n_ref: of(\"cycles\") * 1e6, m: of(\"slope\"), gamma"),
    ("        let limit = match col.kind {\n            semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled => 52.0 * eps,\n            semio_s_artifact_norm_en1994_model::ColumnKind::PartiallyEncased => 44.0 * eps,\n            _ => 40.0 * eps,\n        };\n", "        let name = match col.kind {\n            semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled => \"filled\",\n            semio_s_artifact_norm_en1994_model::ColumnKind::PartiallyEncased => \"partially-encased\",\n            _ => \"otherwise\",\n        };\n        let limit = cat::registry_rows::value(cat::registry_rows::COLUMN_WALL, name) * eps;\n"),
)

B = f"{INFER}/🧮️compliance/🏗️beams/🦀️.rs"
swap(
    B,
    ("    let ratio = (b.concrete_f_ck_pa / 60e6).max(c.f_y / 460e6).max(f_u_stud / 500e6);\n", "    let u_max = cat::stud_strength_limit_pa();\n    let ratio = (b.concrete_f_ck_pa / 60e6).max(c.f_y / 460e6).max(f_u_stud / u_max);\n"),
    ('MPa inside C20/25..C60/75, S235..S460, 500 MPa.", b.concrete_f_ck_pa / 1e6, c.f_y / 1e6, f_u_stud / 1e6)', 'MPa inside C20/25..C60/75, S235..S460, {:.0} MPa.", b.concrete_f_ck_pa / 1e6, c.f_y / 1e6, f_u_stud / 1e6, u_max / 1e6)'),
    ('MPa innerhalb C20/25..C60/75, S235..S460, 500 MPa.", b.concrete_f_ck_pa / 1e6, c.f_y / 1e6, f_u_stud / 1e6)', 'MPa innerhalb C20/25..C60/75, S235..S460, {:.0} MPa.", b.concrete_f_ck_pa / 1e6, c.f_y / 1e6, f_u_stud / 1e6, u_max / 1e6)'),
    ("    let lim_q = reference / 300.0;\n", "    let div_q = cat::registry_rows::number(cat::registry_rows::VARIABLE_DEFLECTION);\n    let lim_q = reference / div_q;\n"),
    ("    let act = c.beff_h * c.hc;\n", "    let act = c.beff_h * c.hc;\n    let tabulated = cat::tabulated_crack_width_m();\n"),
    ("/// 🔬️ The smallest crack width with a bar spacing table [m]; a stricter limit is compared with the computed crack width as well.\nconst TABULATED_CRACK_WIDTH_M: f64 = 0.0002;\n\nfn crack_eval", "/// 🔬️ Crack control of one reinforcement layout; a limit below the smallest crack width of the bar spacing table is compared with the computed crack width as well.\nfn crack_eval"),
    ("    let u_sig = sigma_s / (0.8 * cat::constants::REBAR_FSK);", "    let u_sig = sigma_s / cat::constants::rebar_stress_limit_pa();"),
    ("    let lim = 0.8 * cat::constants::REBAR_FSK;", "    let lim = cat::constants::rebar_stress_limit_pa();\n    let share = lim / cat::constants::REBAR_FSK;"),
    ("MPa ≤ 0.8·f_sk = {:.0} MPa;", "MPa ≤ {share:.1}·f_sk = {:.0} MPa;"),
    ("MPa ≤ 0,8·f_sk = {:.0} MPa;", "MPa ≤ {}·f_sk = {:.0} MPa;"),
    ("rho_s * 100.0, sigma / 1e6, lim / 1e6),\n        ));", "rho_s * 100.0, sigma / 1e6, format!(\"{share:.1}\").replace('.', \",\"), lim / 1e6),\n        ));"),
)
swap(B, ("mm ≤ L/300 = {:.1} mm.", "mm ≤ L/{div_q:.0} = {:.1} mm."), count=2)
swap(B, ("TABULATED_CRACK_WIDTH_M", "tabulated"), count=3)

L = f"{INFER}/🧮️compliance/🧱️slabs/🦀️.rs"
swap(
    L,
    ("    let u_sh = (m_constr / m_sheet.max(1.0)).max(defl / (slab.span_m / 180.0));\n", "    let div_sheet = cat::registry_rows::number(cat::registry_rows::SHEETING_DEFLECTION);\n    let u_sh = (m_constr / m_sheet.max(1.0)).max(defl / (slab.span_m / div_sheet));\n"),
    ("    let (det_h, det_hc) = (slab.concrete_thickness_m / 0.08, 0.05 / hc);\n    let as_floor = if top { 0.002 * hc } else { 0.0 };\n", "    let [h_min, hc_min] = [\"overall\", \"concrete\"].map(|name| cat::registry_rows::value(cat::registry_rows::SLAB_THICKNESS, name) / 1000.0);\n    let rho_min = cat::registry_rows::number(cat::registry_rows::SLAB_TOP_REINFORCEMENT);\n    let (det_h, det_hc) = (slab.concrete_thickness_m / h_min, hc_min / hc);\n    let as_floor = if top { rho_min * hc } else { 0.0 };\n    let (floor_en, floor_de) = if top { (format!(\", A_s ≥ {:.1} % h_c over supports\", rho_min * 100.0), format!(\", A_s ≥ {} % h_c über Auflagern\", format!(\"{:.1}\", rho_min * 100.0).replace('.', \",\"))) } else { (String::new(), String::new()) };\n"),
    ("(I_eff mean of cracked and uncracked); h ≥ 80 mm, h_c ≥ 50 mm{}.\"", "(I_eff mean of cracked and uncracked); h ≥ {:.0} mm, h_c ≥ {:.0} mm{floor_en}.\""),
    ("(I_eff Mittel aus gerissen und ungerissen); h ≥ 80 mm, h_c ≥ 50 mm{}.\"", "(I_eff Mittel aus gerissen und ungerissen); h ≥ {:.0} mm, h_c ≥ {:.0} mm{floor_de}.\""),
    ("lim * 1e3, if top { \", A_s ≥ 0.2 % h_c over supports\" } else { \"\" })", "lim * 1e3, h_min * 1e3, hc_min * 1e3)"),
    ("lim * 1e3, if top { \", A_s ≥ 0,2 % h_c über Auflagern\" } else { \"\" })", "lim * 1e3, h_min * 1e3, hc_min * 1e3)"),
    (".max(0.08).max(hp + 0.05)", ".max(h_min).max(hp + hc_min)"),
)
swap(L, ("mm ≤ L/180 = {:.1} mm.", "mm ≤ L/{div_sheet:.0} = {:.1} mm."), ("slab.span_m / 180.0 * 1e3", "slab.span_m / div_sheet * 1e3"), count=2)

X = f"{INFER}/🧮️compliance/➕️extensions/🦀️.rs"
swap(
    X,
    ("(ε_cu = 3.5 ‰, ε_su = 20 ‰)", "(ε_cu = {:.1} ‰, ε_su = {:.0} ‰)"),
    ("(ε_cu = 3,5 ‰, ε_su = 20 ‰)", "(ε_cu = {} ‰, ε_su = {:.0} ‰)"),
    ("ratio {:.3}.\", m_nl / 1e3, kappa_u * 1e3,", "ratio {:.3}.\", m_nl / 1e3, kappa_u * 1e3, inp.eps_cu * 1e3, inp.eps_su * 1e3,"),
    ("Verhältnis {:.3}.\", m_nl / 1e3, kappa_u * 1e3,", "Verhältnis {:.3}.\", m_nl / 1e3, kappa_u * 1e3, format!(\"{:.1}\", inp.eps_cu * 1e3).replace('.', \",\"), inp.eps_su * 1e3,"),
)
swap(X, ("cat::LANE_WIDTH_M", "cat::lane_width_m()"), count=2)

G = f"{INFER}/🧮️compliance/🔥️fire-and-bridge/🦀️.rs"
swap(
    G,
    ("        let req = match rating {\n            semio_s_artifact_norm_en1994_model::FireRating::Unrated => 0.0,\n            semio_s_artifact_norm_en1994_model::FireRating::R30 => 0.060,\n            semio_s_artifact_norm_en1994_model::FireRating::R60 => 0.080,\n            semio_s_artifact_norm_en1994_model::FireRating::R90 => 0.100,\n            semio_s_artifact_norm_en1994_model::FireRating::R120 => 0.120,\n        };\n", "        let req = if rating == semio_s_artifact_norm_en1994_model::FireRating::Unrated { 0.0 } else { cat::registry_rows::value(cat::registry_rows::SLAB_INSULATION, &format!(\"{rating:?}\")) / 1000.0 };\n"),
    ("Δτ_R = {:.1} MPa (Δτ_c = 90 MPa, m = 8), damage D = n/N_R = {:.3}.\", dtau / 1e6, stud_lim / 1e6, ", "Δτ_R = {:.1} MPa (Δτ_c = {:.0} MPa, m = {:.0}), damage D = n/N_R = {:.3}.\", dtau / 1e6, stud_lim / 1e6, stud_curve.delta_c_pa / 1e6, stud_curve.m, "),
    ("Δτ_R = {:.1} MPa (Δτ_c = 90 MPa, m = 8), Schädigung D = n/N_R = {:.3}.\", dtau / 1e6, stud_lim / 1e6, ", "Δτ_R = {:.1} MPa (Δτ_c = {:.0} MPa, m = {:.0}), Schädigung D = n/N_R = {:.3}.\", dtau / 1e6, stud_lim / 1e6, stud_curve.delta_c_pa / 1e6, stud_curve.m, "),
)

swap(
    G,
    ("        !(cat::fatigue_vehicle::FACTOR_SPANS_M.0..=cat::fatigue_vehicle::FACTOR_SPANS_M.1).contains(&self.beam.span_m)\n", "        let [shortest, longest] = cat::fatigue_vehicle::factor_spans_m();\n        !(shortest..=longest).contains(&self.beam.span_m)\n"),
    ('if self.beyond() { " and given for spans of 10 to 80 m only (spanM)" } else { "" })', 'if self.beyond() { format!(" and given for spans of {} m only (spanM)", cat::fatigue_vehicle::factor_spans_m().map(|l| format!("{l:.0}")).join(" to ")) } else { String::new() })'),
    ('if self.beyond() { " und nur für Stützweiten von 10 bis 80 m gegeben (spanM)" } else { "" })', 'if self.beyond() { format!(" und nur für Stützweiten von {} m gegeben (spanM)", cat::fatigue_vehicle::factor_spans_m().map(|l| format!("{l:.0}")).join(" bis ")) } else { String::new() })'),
)
swap(G, (".ndps(&cat::fatigue_vehicle::VEHICLE_NDPS);", ".ndps(&cat::fatigue_vehicle::VEHICLE_NDPS).ndps(&[cat::registry_rows::DAMAGE_EQUIVALENCE]);"), count=2)

V = f"{CAT}/🚚️fatigue-vehicle/🦀️.rs"
swap(
    V,
    ("use super::{within, SpanPosition};\n", "use super::registry_rows::{value, values, DAMAGE_EQUIVALENCE};\nuse super::{within, SpanPosition};\n"),
    ("/// 📏️ Zone beside an internal support, as a share of the span, that takes the factors of a support.\nconst SUPPORT_ZONE: f64 = 0.15;\n", ""),
    ("/// 📏️ Spans the factor λ₁ is given for [m]; recalled values, no print read.\npub const FACTOR_SPANS_M: (f64, f64) = (10.0, 80.0);\n/// 🚛️ Lorries λ₂·λ₃ = 1 stands for: 0.5·10⁶ a year over 100 years; recalled values, no print read.\nconst REFERENCE_CROSSINGS: f64 = 0.5e6 * 100.0;\n/// 🔩️ λ_v,1 of headed studs on road bridges; recalled value, no print read.\nconst STUD_SPAN_FACTOR: f64 = 1.55;\n", ""),
    ("    let (left, right) = (layout.own > 0,", "    let zone = value(DAMAGE_EQUIVALENCE, \"zone\");\n    let (left, right) = (layout.own > 0,"),
    ("s <= SUPPORT_ZONE * span_m || right && s >= (1.0 - SUPPORT_ZONE) * span_m", "s <= zone * span_m || right && s >= (1.0 - zone) * span_m"),
    ("fn traffic(crossings: f64, lanes: usize) -> f64 {\n    crossings.max(1.0) / REFERENCE_CROSSINGS * lanes.max(1) as f64\n}\n", "/// 📏️ Spans the factor λ₁ is given for [m].\npub fn factor_spans_m() -> [f64; 2] {\n    values(DAMAGE_EQUIVALENCE, \"span\")\n}\n\nfn traffic(crossings: f64, lanes: usize) -> f64 {\n    crossings.max(1.0) / (value(DAMAGE_EQUIVALENCE, \"crossings\") * 1e6) * lanes.max(1) as f64\n}\n"),
    ("the span counts within [`FACTOR_SPANS_M`]. Recalled values, no print read.", "the span counts within [`factor_spans_m`]."),
    (text(V)[text(V).index("    let l = within(span_m, FACTOR_SPANS_M.0"):text(V).index("/// 🔩️ λ_v = λ_v,1")], """    let of = |name: &str| value(DAMAGE_EQUIVALENCE, name);
    let pair = |name: &str| -> [f64; 2] { values(DAMAGE_EQUIVALENCE, name) };
    let [shortest, longest] = factor_spans_m();
    let l = within(span_m, shortest, longest);
    let between = |from: f64, to: f64, low: f64, high: f64| low + (high - low) * (l - from) / (to - from);
    let (first, most) = if near_support {
        let ([start, middle, end], [low, high], turn): ([f64; 3], _, _) = (values(DAMAGE_EQUIVALENCE, "support"), pair("support-limit"), of("support-turn"));
        if l < turn { (between(shortest, turn, start, middle), low) } else { (between(turn, longest, middle, end), between(turn, longest, low, high)) }
    } else {
        let ([start, end], [high, low]) = (pair("midspan"), pair("midspan-limit"));
        (between(shortest, longest, start, end), between(shortest, of("midspan-limit-span"), high, low).max(low))
    };
    (first * traffic(crossings, lanes).powf(1.0 / of("steel-slope"))).min(most)
}

"""),
    ("of headed studs with the slope 8. Recalled values, no print read.", "of headed studs."),
    ("    STUD_SPAN_FACTOR * traffic(crossings, lanes).powf(1.0 / 8.0)\n", "    let of = |name: &str| value(DAMAGE_EQUIVALENCE, name);\n    of(\"stud\") * traffic(crossings, lanes).powf(1.0 / of(\"stud-slope\"))\n"),
)
VT = f"{CAT}/🚚️fatigue-vehicle/🧪️tests/🦀️.rs"
swap(VT, ("fn the_equivalence_factors_are_bounded() {\n", "fn the_equivalence_factors_are_bounded() {\n    let reference = value(DAMAGE_EQUIVALENCE, \"crossings\") * 1e6;\n"))
swap(VT, ("REFERENCE_CROSSINGS", "reference"), count=4)

R = f"{INFER}/🧮️compliance/🦀️.rs"
CITES = {
    "3.materials": ["STUD_STRENGTH"], "6.2.1.3.mrd": ["STUD_STRENGTH"], "6.2.1.3.linear": ["STUD_STRENGTH"], "6.2.1.4.mkappa": ["STRAINS"], "6.2.1.reversal": ["LTB_IMPERFECTION"],
    "6.2.2.vpl": ["SHEAR_BUCKLING"], "6.2.2.4.vm-sagging": ["SHEAR_BUCKLING"], "6.2.2.4.vm": ["SHEAR_BUCKLING"], "6.4.ltb": ["LTB_IMPERFECTION"],
    "6.6.5.5.spacing": ["STUD_SPACING"], "6.6.3.1.prd": ["STUD_STRENGTH"], "6.6.2.perstud": ["STUD_STRENGTH"], "6.6.1.2.etamin": ["CONNECTION_DEGREE", "STUD_STRENGTH"],
    "7.3.1.deflection-variable": ["VARIABLE_DEFLECTION"], "7.4.crack": ["BAR_SPACING", "REBAR_STRESS"], "7.4.3.tension-stiffening": ["REBAR_STRESS"], "2.lm1": ["SHEAR_BUCKLING", "TRAFFIC_LANES"],
    "6.7.1.scope": ["COLUMN_WALL"], "9.7.5.vrd": ["SLAB_SHEAR"], "9.7.6.punching": ["SLAB_SHEAR"], "9.8.sls": ["SLAB_THICKNESS", "SLAB_TOP_REINFORCEMENT"],
    "1-2.4.3.theta": ["CRITICAL_TEMPERATURE"], "2.6.8.2.delta-sigma": ["FATIGUE_DETAILS"], "2.6.8.3.stud": ["STUD_FATIGUE", "STUD_STRENGTH"],
}
ALONE = {"6.4.patch": ["PATCH_RESISTANCE"], "9.3.sheeting": ["SHEETING_DEFLECTION"], "1-2.slab.insulation": ["SLAB_INSULATION"]}
for family, names in CITES.items():
    line = re.search(rf'    \("{re.escape(family)}", &\[(.*)\]\),\n', text(R))
    assert line, family
    swap(R, (line.group(0), f'    ("{family}", &[{line.group(1)}, {", ".join("rows::" + n for n in names)}]),\n'))
swap(
    R,
    ('    ("2.6.8.3.stud", &["ndp.en1994.c-53.1", rows::STUD_FATIGUE, rows::STUD_STRENGTH]),\n];', '    ("2.6.8.3.stud", &["ndp.en1994.c-53.1", rows::STUD_FATIGUE, rows::STUD_STRENGTH]),\n' + "".join(f'    ("{f}", &[{", ".join("rows::" + n for n in names)}]),\n' for f, names in ALONE.items()) + "];"),
    ("clause readings and values the formulas hold as numbers. None", "clause readings, the rows of [`rows`] its formulas read and values the formulas still hold as numbers. None"),
    ("/// 🔖️ The [`BASIS`] of the check `id` (`en1994.<family>.<member>`).\nfn basis_of", "/// 🔖️ The [`BASIS`] of the check `id` (`en1994.<family>.<member>`).\npub(crate) fn basis_of"),
    ("use semio_s_artifact_norm_en1994_checks::{case_catalogue,", "use semio_s_artifact_norm_en1994_checks::catalogue::registry_rows as rows;\nuse semio_s_artifact_norm_en1994_checks::{case_catalogue,"),
)

D = f"{INFER}/⚖️checks/📇️catalogue/🦀️.rs"
swap(
    D,
    ('"C94-02" => &["ndp.en1993.gamma-m1"],', '"C94-02" => &["ndp.en1993.gamma-m1", crate::catalogue::registry_rows::PATCH_RESISTANCE],'),
    ('        "C94-07" => ', '        "C94-06" => &[crate::catalogue::registry_rows::CRITICAL_TEMPERATURE],\n        "C94-07" => '),
    ('"C94-10" => &["ndp.en1993.gamma-m1", "ndp.en1994.c-51.1"],', '"C94-10" => &["ndp.en1993.gamma-m1", "ndp.en1994.c-51.1", crate::catalogue::registry_rows::LTB_IMPERFECTION],'),
)

swap(f"{ANY}/🎬️scene/🌉️beams/🦀️.rs", ("super::checks::catalogue::LANE_WIDTH_M * lanes as f64", "super::checks::catalogue::lane_width_m() * lanes as f64"), ("k: 1.0 / 3.0 }", "k: 1.0 / super::checks::catalogue::lane_width_m() }"))
swap(f"{ANY}/🎬️scene/🌈️fields/🦀️.rs", ("(0.8 * catalogue::constants::REBAR_FSK)", "catalogue::constants::rebar_stress_limit_pa()"))
swap(f"{ANY}/✏️editor/📌️panels/📚️catalogue/🦀️.rs", ("    let (s_min, s_max) = part_1_1::stud_spacing_limits_m(&beam,", "    let (factor, limit) = semio_s_artifact_norm_en1994_checks::catalogue::stud_spacing_maximum();\n    let (s_min, s_max) = part_1_1::stud_spacing_limits_m(&beam,"), ('format!("min({} × h_c, {} m)", part_1_1::STUD_SPACING_MAX_HC_FACTOR, part_1_1::STUD_SPACING_MAX_ABS_M)', 'format!("min({factor} × h_c, {limit} m)")'))

ORACLE = f"{ANY}/🔮️oracles"
NEW[f"{ORACLE}/🔖️registry-rows/🐍️.py"] = '''"""🔖️ Numbers of the EN 1994 registry rows for the oracles, read from the JSON itself: one number, or a table written as `name value …; name value …`."""

import functools
import json
import pathlib


@functools.lru_cache(maxsize=1)
def entries():
    """📚️ The registry by row id."""
    path = next(p / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json" for p in pathlib.Path(__file__).resolve().parents if p.name == "📕️norm")
    return {entry["id"]: entry for entry in json.loads(path.read_text(encoding="utf-8"))["entries"]}


def table(row, annex="en"):
    """🧾️ The named value lists of a table row."""
    text = entries()[f"ndp.en1994.{row}"]["naDe" if annex == "de" else "recommended"]
    return {name: [float(value) for value in values] for name, *values in (part.split() for part in text.split(";"))}


def value(row, name, annex="en"):
    """🔢️ The single value under `name` of a table row."""
    (number,) = table(row, annex)[name]
    return number


def number(row, annex="en"):
    """🔢️ The number of a row with one value."""
    return float(entries()[f"ndp.en1994.{row}"]["naDe" if annex == "de" else "recommended"])
'''
O = f"{ORACLE}/🚦️check-outcome/🐍️.py"
swap(
    O,
    ('CONTINUOUS, COLUMNS, SLABS, FAMILIES, VEHICLE = _sibling("📉️continuous"), _sibling("🏛️columns"), _sibling("🧱️slabs"), _sibling("🧭️families"), _sibling("🚚️fatigue-vehicle")', 'CONTINUOUS, COLUMNS, SLABS, FAMILIES, VEHICLE = _sibling("📉️continuous"), _sibling("🏛️columns"), _sibling("🧱️slabs"), _sibling("🧭️families"), _sibling("🚚️fatigue-vehicle")\nROWS = FAMILIES.ROWS'),
    ("        eta_min = 1.0 if not ductile or span > 25 else max(1 - 355e6 / fy * (0.75 - 0.03 * span), 0.4)\n", '        degree = functools.partial(ROWS.value, "1-1.connection.min-degree")\n        eta_min = 1.0 if not ductile or span > degree("span-limit") else max(1 - degree("reference-strength") * 1e6 / fy * (degree("constant") - degree("slope") * span), degree("floor"))\n'),
    ("    phi = 0.5 * (1 + (0.21 if steel.h / steel.b <= 2 else 0.34) * (slender - 0.2) + slender ** 2)\n", '    curve = ROWS.table("1-1.ltb.imperfection")\n    phi = 0.5 * (1 + curve["rolled"][0 if steel.h / steel.b <= curve["depth-limit"][0] else 1] * (slender - curve["plateau"][0]) + slender ** 2)\n'),
    ("(sigma_0 + delta) / (0.8 * REBAR_FSK))]", '(sigma_0 + delta) / (ROWS.number("1-1.rebar.stress-share") * REBAR_FSK))]'),
    ("abs(d_var) / (span / 300))]", 'abs(d_var) / (span / ROWS.number("1-1.deflection.variable-divisor")))]'),
    ('FATIGUE_DETAIL = {"studWelded": 80e6, "shearConnector": 71e6, "reinforcement": 90e6, "flangeButtWeld": 71e6}\n', 'FATIGUE_DETAIL = {"studWelded": "stud-welded", "shearConnector": "shear-connector", "reinforcement": "reinforcement", "flangeButtWeld": "flange-butt-weld"}\n'),
    ("    resistance = lambda category, slope: category * (2e6 / cycles) ** (1 / slope) / GAMMA_MF[annex]\n", '    resistance = lambda row, category: ROWS.value(row, category) * 1e6 * (ROWS.value(row, "cycles") * 1e6 / cycles) ** (1 / ROWS.value(row, "slope")) / GAMMA_MF[annex]\n'),
    ('    detail = FATIGUE_DETAIL[doc["fatigueDetail"]]\n', '    details, detail, stud_c = "2.fatigue.detail-categories", FATIGUE_DETAIL[doc["fatigueDetail"]], ROWS.value("2.fatigue.stud-curve", "category") * 1e6\n'),
    ("sigma / resistance(detail, 3) if sigma >= 1.0 else computed[0] / (detail / GAMMA_MF[annex])", 'sigma / resistance(details, detail) if sigma >= 1.0 else computed[0] / (ROWS.value(details, detail) * 1e6 / GAMMA_MF[annex])'),
    ("tau / resistance(90e6, 8) if tau >= 1.0 else computed[1] / (90e6 / GAMMA_MF[annex])", 'tau / resistance("2.fatigue.stud-curve", "category") if tau >= 1.0 else computed[1] / (stud_c / GAMMA_MF[annex])'),
    (text(O)[text(O).index("BAR_SPACING = {"):text(O).index("\n\n\ndef crack(")], '''def _bar_spacing():
    """🧵 The table columns per crack width [mm]: (steel stress [MPa], bar spacing [mm]) without the empty places."""
    rows = ROWS.table("1-1.crack.bar-spacing")
    widths = rows.pop("wk")
    return {width: tuple((float(stress), spacings[i]) for stress, spacings in rows.items() if spacings[i] > 0) for i, width in enumerate(widths)}


BAR_SPACING = _bar_spacing()'''),
    ("sigma / (0.8 * REBAR_FSK))\n", 'sigma / (ROWS.number("1-1.rebar.stress-share") * REBAR_FSK))\n'),
    (text(O)[text(O).index("LANES = {"):text(O).index("\n\n\ndef load_model_1(")], '''LANES = {annex: tuple((axle * 1e3, area * 1e3) for axle, area in zip(*(ROWS.table("2.lm1.lanes", annex)[key] for key in ("axle", "area")))) for annex in ("en", "de")}
LANE_WIDTH, TANDEM = ROWS.value("2.lm1.lanes", "width"), 1.2'''),
    ('if any(r["fUPa"] > 500e6 + 1 for r', 'if any(r["fUPa"] > ROWS.number("1-1.materials.stud-fu-max") * 1e6 + 1 for r'),
    ("    if (beam[\"steel\"][\"heightM\"] - 2 * beam[\"steel\"][\"tfM\"]) / beam[\"steel\"][\"twM\"] > 72 / (1.2 if fy <= 460e6 else 1.0) * math.sqrt(235e6 / fy):", "    web = ROWS.table(\"1-1.shear-buckling.eta\")\n    if (beam[\"steel\"][\"heightM\"] - 2 * beam[\"steel\"][\"tfM\"]) / beam[\"steel\"][\"twM\"] > web[\"slenderness\"][0] / web[\"eta\"][0 if fy <= web[\"strength-limit\"][0] * 1e6 else 1] * math.sqrt(235e6 / fy):"),
    ('    cites = PARTIAL_FACTORS + (("ndp.en1994.2.rebar-fatigue-range",) if ".tension-stiffening." in check else ())\n', '    cites = PARTIAL_FACTORS + tuple(f"ndp.en1994.{row}" for family, rows in OWN_ROWS.items() if f".{family}." in check for row in rows)\n'),
    ('INFORMATIVE = (".beff.", ".class.", ".layout.")\n', '''INFORMATIVE = (".beff.", ".class.", ".layout.")
OWN_ROWS = {
    "tension-stiffening": ("2.rebar-fatigue-range", "1-1.rebar.stress-share"), "etamin": ("1-1.connection.min-degree",), "vpl": ("1-1.shear-buckling.eta",), "reversal": ("1-1.ltb.imperfection",), "spacing": ("1-1.stud.max-spacing",),
    "deflection-variable": ("1-1.deflection.variable-divisor",), "punching": ("1-1.slab.punching",), "delta-sigma": ("2.fatigue.detail-categories",), "6.8.3.stud": ("2.fatigue.stud-curve",), "7.4.crack": ("1-1.crack.bar-spacing", "1-1.rebar.stress-share"), "2.lm1": ("2.lm1.lanes",), "9.8.sls": ("1-1.slab.min-thickness", "1-1.slab.min-top-reinforcement"), "1-2.slab.insulation": ("1-2.slab.insulation-thickness",),
}
'''),
)
M = f"{ORACLE}/🚦️check-outcome/🧭️families/🐍️.py"
swap(
    M,
    ('import math\n\nimport numpy as np\n\nSTUD_MIN_FACTOR, STUD_MAX_FACTOR, STUD_MAX_ABS = 5.0, 6.0, 0.8\n', 'import importlib.util\nimport math\nimport pathlib\n\nimport numpy as np\n\n_SPEC = importlib.util.spec_from_file_location("en1994_registry_rows", pathlib.Path(__file__).resolve().parents[2] / "🔖️registry-rows" / "🐍️.py")\nROWS = importlib.util.module_from_spec(_SPEC)\n_SPEC.loader.exec_module(ROWS)\nSTUD_MIN_FACTOR, STUD_MAX_FACTOR, STUD_MAX_ABS = 5.0, ROWS.value("1-1.stud.max-spacing", "slab-factor"), ROWS.value("1-1.stud.max-spacing", "limit") / 1e3\n'),
    ("    k = min(1 + math.sqrt(200 / (d_p * 1e3)), 2.0)\n    rho_l = min(a_p / (b_o * d_p), 0.02) if b_o > 0 else 0.02\n    v_c = max(0.18 / gamma_c * k * (100 * rho_l * fck) ** (1 / 3), 0.035 * k ** 1.5 * math.sqrt(fck))\n    c_crit = 4 * PUNCHING_FOOTPRINT + 2 * math.pi * 2 * d_p\n", '    row = {name: numbers[0] for name, numbers in ROWS.table("1-1.slab.punching").items()}\n    k = min(1 + math.sqrt(row["size"] / (d_p * 1e3)), row["size-limit"])\n    rho_l = min(a_p / (b_o * d_p), row["ratio-limit"]) if b_o > 0 else row["ratio-limit"]\n    v_c = max(row["strength"] / gamma_c * k * (100 * rho_l * fck) ** (1 / 3), row["minimum"] * k ** 1.5 * math.sqrt(fck))\n    c_crit = 4 * PUNCHING_FOOTPRINT + 2 * math.pi * row["perimeter"] * d_p\n'),
)
LOAD = '_SPEC = importlib.util.spec_from_file_location("en1994_registry_rows", pathlib.Path(__file__).resolve().parents[2] / "🔖️registry-rows" / "🐍️.py")\nROWS = importlib.util.module_from_spec(_SPEC)\n_SPEC.loader.exec_module(ROWS)\n'
swap(
    f"{ORACLE}/🚦️check-outcome/🧱️slabs/🐍️.py",
    ("SHEETING_FYP, REBAR_FSK = 280e6, 500e6\n", LOAD + "SHEETING_FYP, REBAR_FSK = 280e6, 500e6\n"),
    ("SLAB_MIN, CONCRETE_MIN, TOP_BARS_MIN, SAG_DIVISOR = 0.08, 0.05, 0.002, 250.0\n", 'SLAB_MIN, CONCRETE_MIN = (ROWS.value("1-1.slab.min-thickness", name) / 1e3 for name in ("overall", "concrete"))\nTOP_BARS_MIN, SAG_DIVISOR = ROWS.number("1-1.slab.min-top-reinforcement"), 250.0\n'),
    ("sag / (span / 180))\n", 'sag / (span / ROWS.number("1-1.sheeting.deflection-divisor")))\n'),
    ('INSULATION = {"r30": 0.06, "r60": 0.08, "r90": 0.10, "r120": 0.12}\n', 'INSULATION = {name.lower(): numbers[0] / 1e3 for name, numbers in ROWS.table("1-2.slab.insulation-thickness").items()}\n'),
)
swap(
    f"{ORACLE}/🚦️check-outcome/🏛️columns/🐍️.py",
    ("import itertools\nimport math\n\nimport numpy as np\n", "import importlib.util\nimport itertools\nimport math\nimport pathlib\n\nimport numpy as np\n\n" + LOAD),
    ('WALL_LIMIT = {"concreteFilled": 52.0, "partiallyEncased": 44.0, "encased": 40.0}\n', 'WALL_LIMIT = {kind: ROWS.value("1-1.local-buckling.column", name) for kind, name in (("concreteFilled", "filled"), ("partiallyEncased", "partially-encased"), ("encased", "otherwise"))}\n'),
)
W = f"{ORACLE}/🚦️check-outcome/🚚️fatigue-vehicle/🐍️.py"
swap(
    W,
    ("import math\n\nimport numpy as np\n", "import importlib.util\nimport math\nimport pathlib\n\nimport numpy as np\n\n" + LOAD + 'ROW = {name: numbers if len(numbers) > 1 else numbers[0] for name, numbers in ROWS.table("2.fatigue.damage-equivalence").items()}\n'),
    ("; and the damage equivalence factors (recalled values, no print read).", "; and the damage equivalence factors of the registry row."),
    ("max(crossings, 1.0) / 50e6 * lanes", 'max(crossings, 1.0) / (ROW["crossings"] * 1e6) * lanes'),
    ("lambda_1 (2.55 to 1.85 in the span; 2.0 to 1.7 to 2.2 at a support, 10 to 80 m) times the fifth root of the lorries over 50 million, at most lambda_max.", "lambda_1 of the span times the root of the lorries over the reference, at most lambda_max."),
    (text(W)[text(W).index("    l = min(max(span, 10.0), 80.0)"):text(W).index("\n\ndef stud_factor")], '''    shortest, longest = ROW["span"]
    l = min(max(span, shortest), longest)
    if near_support:
        first, most = np.interp(l, (shortest, ROW["support-turn"], longest), ROW["support"]), np.interp(l, (ROW["support-turn"], longest), ROW["support-limit"])
    else:
        first, most = np.interp(l, (shortest, longest), ROW["midspan"]), np.interp(l, (shortest, ROW["midspan-limit-span"]), ROW["midspan-limit"])
    return min(first * traffic(crossings, lanes) ** (1 / ROW["steel-slope"]), most)
'''),
    ("return 1.55 * traffic(crossings, lanes) ** 0.125", 'return ROW["stud"] * traffic(crossings, lanes) ** (1 / ROW["stud-slope"])'),
    ("left and x <= 0.15 * span + SIDE or right and x >= 0.85 * span - SIDE", 'left and x <= ROW["zone"] * span + SIDE or right and x >= (1 - ROW["zone"]) * span - SIDE'),
)
H = f"{ORACLE}/🧮️catalogue/🐍️.py"
swap(
    H,
    ("EA = 210e9\nES = 210e9\n", 'EA = 210e9\nES = 210e9\n_SPEC = importlib.util.spec_from_file_location("en1994_registry_rows", Path(__file__).resolve().parents[1] / "🔖️registry-rows" / "🐍️.py")\nROWS = importlib.util.module_from_spec(_SPEC)\n_SPEC.loader.exec_module(ROWS)\n'),
    ("    alpha = {(False, True): 0.21, (False, False): 0.34, (True, True): 0.49, (True, False): 0.76}[(welded, h_over_b <= 2.0)]\n    phi = 0.5 * (1 + alpha * (lam - 0.2) + lam * lam)\n", '    curve = ROWS.table("1-1.ltb.imperfection")\n    alpha = curve["welded" if welded else "rolled"][0 if h_over_b <= curve["depth-limit"][0] else 1]\n    phi = 0.5 * (1 + alpha * (lam - curve["plateau"][0]) + lam * lam)\n'),
    ("    kf = 6 + 2 * (hw / a) ** 2\n    fcr = 0.9 * kf", '    row = ROWS.table("1-1.patch.resistance")\n    kf = row["buckling"][0] + row["buckling"][1] * (hw / a) ** 2\n    fcr = row["critical"][0] * kf'),
    ("    if lam > 0.5:\n        ly, lam = at(0.02 * (hw / tf) ** 2)\n    chi = min(0.5 / lam, 1.0)\n", '    if lam > row["slenderness"][0]:\n        ly, lam = at(row["stretch"][0] * (hw / tf) ** 2)\n    chi = min(row["reduction"][0] / lam, 1.0)\n'),
    ("    return 39.19 * math.log(1 / (0.9674 * mu0 ** 3.833) - 1) + 482\n", '    row = functools.partial(ROWS.value, "1-2.critical-temperature")\n    return row("factor") * math.log(1 / (row("scale") * mu0 ** row("exponent")) - 1) + row("offset")\n'),
    ('    v["eta_min_8m"] = max(1 - (355 / 355) * (0.75 - 0.03 * 8), 0.4)\n', '    degree = functools.partial(ROWS.value, "1-1.connection.min-degree")\n    v["eta_min_8m"] = max(1 - (degree("reference-strength") / 355) * (degree("constant") - degree("slope") * 8), degree("floor"))\n'),
    ('0.60 / min(6 * 0.085, 0.8))', '0.60 / min(ROWS.value("1-1.stud.max-spacing", "slab-factor") * 0.085, ROWS.value("1-1.stud.max-spacing", "limit") / 1e3))'),
    ("    k_v = min(2.0, 1 + math.sqrt(200 / 125))\n    rho_v = min(ap / (0.4 * 0.125), 0.02)\n    v_c = 0.18 / 1.5 * k_v * (100 * rho_v * 30) ** (1 / 3)\n    v_min = 0.035 * k_v ** 1.5", '    shear = functools.partial(ROWS.value, "1-1.slab.punching")\n    k_v = min(shear("size-limit"), 1 + math.sqrt(shear("size") / 125))\n    rho_v = min(ap / (0.4 * 0.125), shear("ratio-limit"))\n    v_c = shear("strength") / 1.5 * k_v * (100 * rho_v * 30) ** (1 / 3)\n    v_min = shear("minimum") * k_v ** 1.5'),
    ('    v["patch_interaction"] = (0.8 * 150e3 / v["patch_f_rd"] + 300e3 / 450e3) / 1.4\n', '    share, limit = ROWS.table("1-1.patch.resistance")["interaction"]\n    v["patch_interaction"] = (share * 150e3 / v["patch_f_rd"] + 300e3 / 450e3) / limit\n'),
)
for module in ("functools", "importlib.util"):
    if not re.search(rf"^import {re.escape(module)}$", text(H), re.M):
        FILES[H] = re.sub(r"^import ", f"import {module}\nimport ", text(H), count=1, flags=re.M)

NEW[f"{INFER}/🧪️tests/🔖️registry-reads/🦀️.rs"] = (TICKET / "en1994-registry-reads-test.rs").read_text(encoding="utf-8")
swap(f"{INFER}/🦀️.rs", ('#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n', '#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n#[cfg(test)]\n#[path = "🧪️tests/🔖️registry-reads/🦀️.rs"]\nmod registry_reads;\n'))

out = pathlib.Path(sys.argv[1])
for side, content in (("a", {p: (ROOT / p).read_text(encoding="utf-8") for p in FILES}), ("b", FILES | NEW)):
    for path, body in content.items():
        target = out / side / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(body, encoding="utf-8")
done = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-index", "--no-prefix", "a", "b"], cwd=out, capture_output=True, text=True)
assert done.returncode == 1, done.stderr
(TICKET / "reads-en1994.patch").write_text(done.stdout.replace("diff --git a/a/", "diff --git a/"), encoding="utf-8")
print(f"reads-en1994.patch: {len(FILES)} files changed, {len(NEW)} new")
