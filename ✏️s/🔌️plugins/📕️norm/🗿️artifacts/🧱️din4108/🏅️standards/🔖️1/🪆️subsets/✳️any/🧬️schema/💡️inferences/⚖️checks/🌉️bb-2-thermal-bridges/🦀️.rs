//! 🌉️ DIN 4108 Beiblatt 2 of the compliance checks: the thermal bridge categories and the equivalence checks. See [`super`].

//#region 🔖️ComplianceHelpers
// #region 🔖️BB2
use crate::*;
use semio_s_plugin_norm_compliance::{ndp_common, record_ndp_reads};

pub(crate) use semio_s_artifact_norm_din4108_detail_cases as detail_corrigendum;

/// 📐️ Registry row of the flat surcharge without documented equivalence.
pub const DELTA_U_WB_FLAT: &str = "ndp.din4108-bb2.delta-u.flat";

/// 🏷️ Beiblatt 2 equivalence category wire values.
pub const BB2_CATEGORY_A: &str = "categoryA";
pub const BB2_CATEGORY_B: &str = "categoryB";
pub const BB2_DETAILED: &str = "detailed";

/// 📐️ Registry row of the flat surcharge for a building whose connections meet at least category A.
pub const DELTA_U_WB_CATEGORY_A: &str = "ndp.din4108-bb2.delta-u.category-a";

/// 🧊 Registry row of the flat surcharge for a building whose connections all meet category B.
pub const DELTA_U_WB_CATEGORY_B: &str = "ndp.din4108-bb2.delta-u.category-b";

/// 🏷️ Declared thermal-bridge category in the project model.
pub fn bb2_category(bb2_type: &str) -> &'static str {
    match bb2_type {
        "categoryA" | "A" | "W01" | "D01" | "conform" => BB2_CATEGORY_A,
        "categoryB" | "B" => BB2_CATEGORY_B,
        _ => BB2_DETAILED,
    }
}

/// 📐️ Flat surcharge supported by the documented equivalence, in W/(m²K).
/// See DIN V 18599-2:2018-09 §6.2.5 and DIN 4108 Beiblatt 2:2019-06.
pub fn delta_u_wb_limit(bridges: &[ThermalBridge], details_conform: bool) -> f64 {
    if !details_conform || bridges.is_empty() {
        return ndp_common(DELTA_U_WB_FLAT);
    }
    let mut categories = bridges.iter().map(|bridge| bb2_category(&bridge.bb2_type));
    ndp_common(if categories.clone().any(|category| category == BB2_DETAILED) {
        DELTA_U_WB_FLAT
    } else if categories.all(|category| category == BB2_CATEGORY_B) {
        DELTA_U_WB_CATEGORY_B
    } else {
        DELTA_U_WB_CATEGORY_A
    })
}

/// 📐️ ΔU_WB = Σ(ψ·l)/A [W/(m²K)].
pub fn delta_u_wb(psi_l: f64, area_m2: f64) -> f64 {
    if area_m2 <= 0.0 {
        f64::INFINITY
    } else {
        psi_l / area_m2
    }
}

/// ✅️ Compare the detailed thermal-bridge contribution with the applicable flat-rate reference; a sum below 0 stays open without a utilisation, because it is right only when every junction is recorded.
pub fn check_equivalence(bridges: &[ThermalBridge], elements: &[EnvelopeElement], details_conform: bool) -> CheckResult {
    let subject = SubjectRef::new("", "thermalBridges", loc("Thermal bridges", "Wärmebrücken"));
    if bridges.is_empty() {
        return CheckResult::assess(
            "din4108-bb2.delta-u",
            "DIN 4108 Bbl.2",
            ClauseId::new("DIN 4108 Bbl.2", "§5", "5.1"),
            subject,
            loc("Calculated thermal-bridge surcharge against the flat rate", "Berechneter Wärmebrückenzuschlag im Vergleich zum Pauschalwert"),
        )
        .not_applicable(loc("No thermal bridges are recorded.", "Es sind keine Wärmebrücken erfasst."))
        .annex(AnnexChoice::De)
        .build();
    }
    if let Some(gap) = bridge_gap(bridges).or_else(|| envelope_area_gap(elements)) {
        return gap.check("din4108-bb2.delta-u".into(), "DIN 4108 Bbl.2", ClauseId::new("DIN 4108 Bbl.2", "§5", "5.1"), loc("Calculated thermal-bridge surcharge against the flat rate", "Berechneter Wärmebrückenzuschlag im Vergleich zum Pauschalwert"));
    }
    let area_m2 = opaque_envelope_area(elements);
    let psi_l = psi_l_sum(bridges);
    let actual = delta_u_wb(psi_l, area_m2);
    let (limit, rows) = record_ndp_reads(|| delta_u_wb_limit(bridges, details_conform));
    let zero_entries = if actual > limit { Vec::new() } else { zero_psi_entries(bridges) };
    let assessment = CheckResult::assess(
        "din4108-bb2.delta-u",
        "DIN 4108 Bbl.2",
        ClauseId::new("DIN 4108 Bbl.2", "§5", "5.1"),
        subject.clone(),
        loc("Calculated thermal-bridge surcharge against the flat rate", "Berechneter Wärmebrückenzuschlag im Vergleich zum Pauschalwert"),
    )
    .annex(AnnexChoice::De)
    .ndps(&rows);
    let lowers_the_loss = actual < 0.0;
    let assessment = if lowers_the_loss {
        assessment.informative(Quantity::u_value_w_m2k(actual)).status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
    } else {
        assessment.utilization(Quantity::u_value_w_m2k(actual), Quantity::u_value_w_m2k(limit))
    };
    let (note, note_de) = if lowers_the_loss {
        (" The recorded junctions lower the heat loss. That is right only when every junction is recorded, so this check is neither passed nor failed.", " Die erfassten Anschlüsse senken den Wärmeverlust. Das ist nur richtig, wenn alle Anschlüsse erfasst sind, daher ist dieser Nachweis weder erfüllt noch nicht erfüllt.")
    } else {
        ("", "")
    };
    let conform = choices::yes_no(details_conform);
    let categories = choices::labels(choices::BB2, choices::BB2.iter().map(|choice| choice.value).filter(|value| bridges.iter().any(|bridge| bb2_category(&bridge.bb2_type) == *value)));
    let explanation = loc(
        &format!("ΔU_WB = {actual:.3} (limit {limit:.3}) from Σψ·l = {psi_l:.3} over A = {area_m2:.1}. Beiblatt 2 details conform: {}. Equivalence category: {}.{note}", conform.en, categories.en),
        &format!("ΔU_WB = {} (Grenze {}) aus Σψ·l = {} über A = {}. Beiblatt-2-Details konform: {}. Äquivalenzkategorie: {}.{note_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{actual:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{psi_l:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{area_m2:.1}")), conform.de, categories.de),
    );
    let mut builder = keep_open(assessment, explanation, &zero_entries, ZeroMeaning::MeantOrForgotten);
    if lowers_the_loss {
        builder = builder.remedy(Remedy::advisory(subject, loc("Record every junction of the envelope with its Ψ and length, or confirm that the list is complete.", "Alle Anschlüsse der Hüllfläche mit Ψ und Länge erfassen oder bestätigen, dass die Liste vollständig ist.")));
    }
    if actual > limit {
        if let Some((bridge, psi_req)) = clearing_psi(bridges, |sum| delta_u_wb(sum, area_m2) <= limit) {
            builder = builder.remedy(Remedy::at_most(
                SubjectRef::new(
                    &bridge.id,
                    bridge_field_path(&bridge.id, "psi"),
                    loc(&format!("Bridge {}", bridge.id), &format!("Wärmebrücke {}", bridge.id)),
                ),
                Quantity::new(QuantityKind::ThermalConductivity, bridge.psi),
                Quantity::new(QuantityKind::ThermalConductivity, psi_req),
                loc(
                    &format!("Reduce ψ of '{}' from {:.3} to ≤ {:.3} W/(m·K) using an assessed junction detail.", bridge.id, bridge.psi, psi_req),
                    &format!("ψ von '{}' von {} auf ≤ {} W/(m·K) mit einem bewerteten Anschlussdetail senken.", bridge.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", bridge.psi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", psi_req))),
                ),
            ));
        }
    }
    builder.build()
}

/// ✅️ Per-bridge Beiblatt 2 equivalence category (DIN 4108 Bbl.2 §5).
pub fn check_bridge_category(bridge: &ThermalBridge) -> CheckResult {
    if let Some(gap) = psi_gap(bridge) {
        return gap.check(format!("din4108-bb2.bridge.{}", bridge.id), "DIN 4108 Bbl.2", ClauseId::new("DIN 4108 Bbl.2", "§5", "5.1"), loc("Declared thermal-bridge category", "Angegebene Wärmebrückenkategorie"));
    }
    let subject = SubjectRef::new(
        &bridge.id,
        bridge_field_path(&bridge.id, "bb2Type"),
        loc(&format!("Bridge {}", bridge.id), &format!("Wärmebrücke {}", bridge.id)),
    );
    let category = bb2_category(&bridge.bb2_type);
    let name = choices::label(choices::BB2, category);
    let builder = CheckResult::assess(
        format!("din4108-bb2.bridge.{}", bridge.id),
        "DIN 4108 Bbl.2",
        ClauseId::new("DIN 4108 Bbl.2", "§5", "5.1"),
        subject,
        loc("Declared thermal-bridge category", "Angegebene Wärmebrückenkategorie"),
    ).annex(AnnexChoice::De);
    if category == BB2_DETAILED {
        builder.not_applicable(loc(
            "This junction requires its own calculation or evidence of equivalence to a published detail.",
            "Dieser Anschluss erfordert eine eigene Berechnung oder einen Gleichwertigkeitsnachweis zu einem veröffentlichten Detail.",
        )).build()
    } else {
        builder.status(semio_s_plugin_norm_compliance::CheckStatus::Info).explanation(loc(
            &format!("Junction '{}': {}, ψ = {:.3} W/(m·K).", bridge.id, name.en, bridge.psi),
            &format!("Anschluss '{}': {}, ψ = {} W/(m·K).", bridge.id, name.de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", bridge.psi))),
        )).build()
    }
}
// #endregion 🔖️BB2
//#endregion 🔖️ComplianceHelpers
