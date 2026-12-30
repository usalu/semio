//! 🧰️ Helpers of the EN 1998 inference: the quantity and localisation constructors, the id selector and the annex resolution. See [`super`].

use super::*;
use semio_s_artifact_norm_en1998_model::{AnalysisDirection, En1998Building, En1998System, T1Method};
use semio_s_artifact_norm_en1998_schema::{building_effects, part_1};
use semio_s_plugin_norm_compliance::{ndp_number, record_ndp_reads};
pub use semio_s_artifact_norm_en1998_schema::inputs::{confirm, open, outside_model, require, Need};

pub fn q_force(n: f64) -> Quantity { Quantity::new(QuantityKind::Force, n) }

pub fn q_len(m: f64) -> Quantity { Quantity::length_m(m) }

pub fn q_acc(v: f64) -> Quantity { Quantity::acceleration_m_s2(v) }

pub fn q_dim(v: f64) -> Quantity { Quantity::new(QuantityKind::Dimensionless, v) }

pub fn q_press(pa: f64) -> Quantity { Quantity::new(QuantityKind::Pressure, pa) }

pub fn q_mom(nm: f64) -> Quantity { Quantity::new(QuantityKind::Moment, nm) }

/// 🛡️ A resistance of zero or less is floored to a tiny positive limit so a positive demand fails instead of passing at utilisation 0.
pub fn floor_limit(limit: Quantity) -> Quantity { Quantity::new(limit.kind, limit.value.max(1e-9)) }

pub fn lc(en: &str, de: &str) -> LocalizedCopy { LocalizedCopy::new(en, de) }

pub fn id_sel(collection: &str, id: &str) -> String {
    format!("{collection}[id={id}]")
}

pub fn resolve_annex(document: &En1998Snapshot) -> Result<AnnexParams, CheckResult> {
    match document.annex {
        AnnexChoice::De => {
            let combo = na_de::GroundCombo::from(document.site.de_ground_combo);
            Ok(AnnexParams::De { s_ap_r: document.site.s_ap_r, combo })
        }
        AnnexChoice::En => {
            let g = part_1::spectrum_ground_letter_of(document);
            let type1 = document.site.en_spectrum_type == semio_s_artifact_norm_en1998_model::EnSpectrumType::Type1;
            Ok(AnnexParams::En { a_gr: document.site.a_gr, ground: g, spectrum_type1: type1 })
        }
    }
}

/// 🧾️ Registry ids behind the design ground motion: S, T_B, T_C and T_D of the annex and the importance factor that `importance` reads.
pub fn action_ndps(params: &AnnexParams, importance: impl FnOnce() -> f64) -> Vec<&'static str> {
    record_ndp_reads(|| (params.ground_params(), importance())).1
}

/// ⚠️ Adds to `copy` that the soil factor behind `ndps` is disputed: for B-T and C-T the registry holds a larger S of Table NA.4 than the specification names; every other ground returns `copy` unchanged.
pub fn with_soil_factor_note(copy: LocalizedCopy, ndps: &[&'static str]) -> LocalizedCopy {
    let Some((ground, id, other)) = [("B-T", "ndp.en1998.na4.bt.s", 1.0), ("C-T", "ndp.en1998.na4.ct.s", 1.25)].into_iter().find(|(_, id, _)| ndps.contains(id)) else { return copy };
    let (used, _) = record_ndp_reads(|| ndp_number(id, AnnexChoice::De));
    lc(
        &format!("{} The soil factor of ground {ground} is disputed: this check uses S = {used:.2}, the specification names S = {other:.2} (DIN EN 1998-1/NA:2011). The larger value gives the larger seismic action and is on the safe side; check it against Table NA.4.", copy.en),
        &format!("{} Der Bodenparameter der Untergrundkombination {ground} ist strittig: Dieser Nachweis rechnet mit S = {}, die Spezifikation nennt S = {} (DIN EN 1998-1/NA:2011). Der größere Wert ergibt die größere Erdbebeneinwirkung und liegt auf der sicheren Seite; er ist an Tabelle NA.4 zu prüfen.", copy.de, semio_s_plugin_norm_compliance::german_number(format_args!("{used:.2}")).replace('.', ","), semio_s_plugin_norm_compliance::german_number(format_args!("{other:.2}")).replace('.', ",")),
    )
}

/// 🧾️ Registry ids behind the fundamental period of a building: ψ₂ of the masses and the cracked stiffness for the Rayleigh method, none for an entered or a height-based period.
pub fn period_ndps(building: &En1998Building) -> Vec<&'static str> {
    if building.t1_method == T1Method::Rayleigh { [mass_ndps(building), record_ndp_reads(|| cracked_stiffness::building_factor(building)).1].concat() } else { Vec::new() }
}

/// 🧾️ Registry ids behind the seismic mass (ψ₂) of a building.
pub fn mass_ndps(building: &En1998Building) -> Vec<&'static str> {
    let n = building.storeys.len();
    record_ndp_reads(|| building.storeys.iter().enumerate().map(|(i, storey)| part_1::storey_seismic_mass_kg(storey, i + 1 == n)).sum::<f64>()).1
}

/// 🧾️ Registry ids behind the seismic mass and the fundamental period of a building.
pub fn building_ndps(building: &En1998Building) -> Vec<&'static str> {
    [mass_ndps(building), period_ndps(building)].concat()
}

/// 🎼️ What a declared modal analysis needs of every storey: mass and the stiffness in the direction of `system`, both directions without one; nothing for another method.
pub fn modal_needs(building: &En1998Building, system: Option<&En1998System>) -> Vec<Need> {
    if !building_effects::is_modal(building) {
        return Vec::new();
    }
    let (along_x, along_y) = system.map_or((true, true), |system| (system.direction == AnalysisDirection::X, system.direction == AnalysisDirection::Y));
    let last = building.storeys.len().saturating_sub(1);
    building.storeys.iter().enumerate().flat_map(|(index, storey)| {
        let path = format!("{}.storeys[id={}]", id_sel("buildings", &building.id), storey.id);
        let need = |field: &str, en: &str, de: &str, value: f64| Need::new(&building.id, &path, field, &format!("{en} of storey {}", storey.id), &format!("{de} des Geschosses {}", storey.id), value);
        [
            Some(need("permanentGkN", "permanent load", "ständige Last", part_1::storey_seismic_mass_kg(storey, index == last))),
            along_x.then(|| need("stiffnessX", "stiffness in x", "Steifigkeit in x", storey.stiffness_x)),
            along_y.then(|| need("stiffnessY", "stiffness in y", "Steifigkeit in y", storey.stiffness_y)),
        ].into_iter().flatten().collect::<Vec<_>>()
    }).collect()
}

/// 🧾️ The ids of `ids` that end with one of `suffixes`.
pub fn ndps_ending(ids: &[&'static str], suffixes: &[&str]) -> Vec<&'static str> {
    ids.iter().copied().filter(|id| suffixes.iter().any(|suffix| id.ends_with(suffix))).collect()
}

/// 🩹 `remedy` as a button while its check fails, else as advice in words: declaring a method or model settles no open row.
pub fn button_while(failing: bool, remedy: Remedy) -> Remedy {
    if failing { remedy } else { Remedy::advisory(remedy.target, remedy.action) }
}

/// 🧭 The remedy that declares a method allowed for a building irregular in elevation or with a long period.
pub fn analysis_method_remedy(bid: &str, bpath: &str) -> Remedy {
    Remedy::one_of(SubjectRef::new(bid, format!("{bpath}.analysisMethod"), lc("Analysis method", "Berechnungsverfahren")), vec!["mrs".into(), "pushover".into(), "nlth".into()], lc("Use and declare a modal response spectrum analysis or a nonlinear analysis.", "Modalanalyse oder nichtlineare Berechnung verwenden und angeben."))
}

/// 🧊 The remedy that declares the spatial model a building irregular in plan needs.
pub fn structural_model_remedy(bid: &str, bpath: &str) -> Remedy {
    Remedy::one_of(SubjectRef::new(bid, format!("{bpath}.structuralModel"), lc("Structural model", "Tragwerksmodell")), vec!["spatial".into()], lc("Use and declare a spatial model.", "Räumliches Modell verwenden und angeben."))
}
