//! 🔄️ EN 1999-1-3 fatigue: the S–N math of `fatigue_math` with the cycle numbers and detail categories of the registry, and the grouping of fatigue details into spectra. See [`super`].

use crate::*;
pub use semio_s_artifact_norm_en1999_fatigue_math::{Cycles, equivalent_range};

/// 🔖️ Number of the registry row `ndp.en1999.fatigue.<key>`; the read is logged for the check that rests on it.
fn row(key: &str) -> f64 { semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1999.fatigue.{key}")) }

/// 📎️ N_C, N_D and N_L of the S–N curve from the registry (unverified rows).
pub fn cycles() -> Cycles { Cycles { n_c: row("n-c"), n_d: row("n-d"), n_l: row("n-l") } }

/// 📋 The detail categories of Annex J with a registry row, ascending; the category number is Δσ_C in MPa, the slopes m1 and m2 are inputs of each fatigue detail.
pub const CATEGORIES: [&str; 20] = ["14", "16", "18", "20", "22", "25", "28", "32", "36", "40", "45", "50", "56", "63", "71", "80", "90", "100", "112", "125"];

/// 📋 Detail category Δσ_C [Pa] from the registry (unknown categories return `None`).
pub fn detail_category_delta_sigma_c(category: &str) -> Option<f64> {
    let entered: f64 = category.trim().trim_end_matches("-weld").parse().ok()?;
    CATEGORIES.iter().find(|id| id.parse::<f64>().is_ok_and(|number| (number - entered).abs() < 1e-9)).map(|id| row(&format!("category.{id}")))
}

/// 📋 The category ids (`"71"`) of every Annex J row, in ascending order.
pub fn category_ids() -> Vec<String> { CATEGORIES.iter().map(|id| (*id).to_owned()).collect() }

/// 📋 The categories whose Δσ_C meets `holds`, for a remedy; their rows are not cited by the next check.
pub fn categories_where(holds: impl Fn(f64) -> bool) -> Vec<String> {
    semio_s_plugin_norm_compliance::record_ndp_reads(|| CATEGORIES.iter().filter(|id| detail_category_delta_sigma_c(id).is_some_and(&holds)).map(|id| (*id).to_owned()).collect()).0
}

/// 📈 [`Cycles::delta_sigma_d`] with the registry [`cycles`].
pub fn delta_sigma_d(delta_sigma_c: f64, m1: f64) -> f64 { cycles().delta_sigma_d(delta_sigma_c, m1) }

/// 📈 [`Cycles::delta_sigma_l`] with the registry [`cycles`].
pub fn delta_sigma_l(delta_sigma_c: f64, m1: f64, m2: f64) -> f64 { cycles().delta_sigma_l(delta_sigma_c, m1, m2) }

/// 📈 [`Cycles::fatigue_strength_pa`] with the registry [`cycles`].
pub fn fatigue_strength_pa(delta_sigma_c: f64, m1: f64, m2: f64, n_cycles: f64) -> f64 { cycles().fatigue_strength_pa(delta_sigma_c, m1, m2, n_cycles) }

/// 🔁 [`Cycles::cycles_to_failure`] with the registry [`cycles`].
pub fn cycles_to_failure(delta_sigma: f64, delta_sigma_c: f64, m1: f64, m2: f64) -> f64 { cycles().cycles_to_failure(delta_sigma, delta_sigma_c, m1, m2) }

/// 🧮 [`Cycles::damage`] with the registry [`cycles`].
pub fn damage(delta_sigma: f64, n_cycles: f64, delta_sigma_c: f64, m1: f64, m2: f64, gamma_ff: f64, gamma_mf: f64) -> f64 { cycles().damage(delta_sigma, n_cycles, delta_sigma_c, m1, m2, gamma_ff, gamma_mf) }

/// 🧮 [`Cycles::spectrum_damage`] with the registry [`cycles`].
pub fn spectrum_damage(blocks: &[(f64, f64)], delta_sigma_c: f64, m1: f64, m2: f64, gamma_ff: f64, gamma_mf: f64) -> f64 { cycles().spectrum_damage(blocks, delta_sigma_c, m1, m2, gamma_ff, gamma_mf) }

/// 🤝️ The second slope used in the calculation: the entered one, else the assumption m1 + 2, which was not confirmed in the print of the standard.
pub fn second_slope(entered: f64, m1: f64) -> f64 { if entered > 0.0 { entered } else { m1 + 2.0 } }

/// 🪜️ The part of a spectrum that needs no second slope: `below` tells whether a design range lies under the knee Δσ_D, where m2 counts, and `above` is the damage of the other blocks, which holds for every m2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KneeSplit { pub below: bool, pub above: f64 }

/// 🪜️ [`KneeSplit`] of the `blocks` `(Δσ, n)` for the first slope `m1`.
pub fn knee_split(blocks: &[(f64, f64)], delta_sigma_c: f64, m1: f64, gamma_ff: f64, gamma_mf: f64) -> KneeSplit {
    let knee = delta_sigma_d(delta_sigma_c, m1);
    let over = |range: f64| range.abs() * gamma_ff * gamma_mf >= knee;
    KneeSplit { below: blocks.iter().any(|(range, _)| *range != 0.0 && !over(*range)), above: blocks.iter().filter(|(range, _)| over(*range)).map(|(range, n)| damage(*range, *n, delta_sigma_c, m1, m1, gamma_ff, gamma_mf)).sum() }
}

pub fn gamma_mf(annex: AnnexChoice) -> f64 { na_de::AnnexParams::for_choice(annex).gamma_mf }

/// 🗂️ The spectra of a document: fatigue details of one member and one detail category form one spectrum (each row is one block `(Δσ_Ed, n)`); rows without a member stay alone. Index groups in first-seen order, the first row names the spectrum.
pub fn spectrum_groups(details: &[FatigueDetail]) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, d) in details.iter().enumerate() {
        let same = |j: usize| !d.member_id.is_empty() && details[j].member_id == d.member_id && details[j].detail_category == d.detail_category;
        match groups.iter_mut().find(|g| same(g[0])) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups
}

/// 🧮 `(Δσ_C, m1, m2)` of a spectrum from its first row (the S–N curve is the one of the first block; `m2` by [`second_slope`]).
pub fn spectrum_curve(first: &FatigueDetail) -> Option<(f64, f64, f64)> {
    let dc = detail_category_delta_sigma_c(&first.detail_category)?;
    (first.m1 > 0.0).then(|| (dc, first.m1, second_slope(first.m2, first.m1)))
}

/// 🎯 The stress blocks of a fatigue category: the `fatigueDetails` rows of the same member and detail category.
pub fn category_blocks<'a>(category: &FatigueCategory, details: &'a [FatigueDetail]) -> Vec<&'a FatigueDetail> {
    details.iter().filter(|d| d.member_id == category.member_id && d.detail_category == category.detail_category).collect()
}

/// 🧮 `(Δσ_C, m1, m2)` of a category: Δσ_C from Annex J by the detail category, the slopes from the category row when positive, else from its first block (`m2` by [`second_slope`] of [`category_second_slope`]).
pub fn category_curve(category: &FatigueCategory, blocks: &[&FatigueDetail]) -> Option<(f64, f64, f64)> {
    let dc = detail_category_delta_sigma_c(&category.detail_category)?;
    let first = blocks.first();
    let m1 = if category.m1 > 0.0 { category.m1 } else { first.map_or(0.0, |b| b.m1) };
    (m1 > 0.0).then(|| (dc, m1, second_slope(category_second_slope(category, blocks), m1)))
}

/// 🪜️ The second slope entered for a category: its own, else the one of its first block while the category gives no first slope either; 0 when none is entered.
pub fn category_second_slope(category: &FatigueCategory, blocks: &[&FatigueDetail]) -> f64 {
    if category.m2 > 0.0 { category.m2 } else if category.m1 <= 0.0 { blocks.first().map_or(0.0, |b| b.m2.max(0.0)) } else { 0.0 }
}

/// 📊 Palmgren–Miner damage of one category over its blocks.
#[derive(Clone, Debug, PartialEq)]
pub struct CategoryDamage {
    pub delta_sigma_c: f64,
    pub m1: f64,
    pub m2: f64,
    pub total: f64,
    pub shares: Vec<f64>,
    pub governing: usize,
}

/// 📊 D = Σ n/N of a category (`None` while the category is unknown or no slope is positive); γ_Ff and γ_Mf are the annex values.
pub fn category_damage(category: &FatigueCategory, details: &[FatigueDetail], gamma_ff: f64, gamma_mf: f64) -> Option<CategoryDamage> {
    let blocks = category_blocks(category, details);
    let (dc, m1, m2) = category_curve(category, &blocks)?;
    let shares: Vec<f64> = blocks.iter().map(|d| damage(d.delta_sigma_ed, d.n_cycles, dc, m1, m2, gamma_ff, gamma_mf)).collect();
    let governing = shares.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i);
    Some(CategoryDamage { delta_sigma_c: dc, m1, m2, total: shares.iter().sum(), shares, governing })
}

/// 🗂️ Whether a spectrum group (index list into `details`) belongs to a category row, so the category check replaces the plain spectrum check.
pub fn group_has_category(group: &[usize], details: &[FatigueDetail], categories: &[FatigueCategory]) -> bool {
    group.first().is_some_and(|i| categories.iter().any(|c| c.member_id == details[*i].member_id && c.detail_category == details[*i].detail_category))
}
