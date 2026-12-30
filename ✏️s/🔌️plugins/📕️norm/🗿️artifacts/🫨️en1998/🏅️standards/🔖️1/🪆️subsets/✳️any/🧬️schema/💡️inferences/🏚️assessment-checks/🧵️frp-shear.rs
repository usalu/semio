//! 🧵️ Assessment-owned FRP cyclic shear under EN 1998-3 A.4.4.2(9).

use super::*;
use semio_s_artifact_norm_en1998_schema::retrofit::frp_cyclic_shear::{HingeWrap, ShearEvidence};

fn text<'a>(case: &'a semio_s_plugin_norm_compliance::design_case::CaseRow, key: &str) -> Option<&'a str> {
    let mut values = case.texts.iter().filter(|row| row.id == key);
    let value = values.next()?.value.as_str();
    values.next().is_none().then_some(value)
}

fn number(case: &semio_s_plugin_norm_compliance::design_case::CaseRow, key: &str) -> Option<f64> {
    let mut values = case.numbers.iter().filter(|row| row.id == key);
    let value = values.next()?.value;
    values.next().is_none().then_some(value)
}

/// 🔗️ Refuses to treat a missing or ambiguous assessment association as established.
pub(super) fn check_association(report: &mut CheckReport, document: &semio_s_artifact_norm_en1998_model::En1998Snapshot, annex: AnnexChoice, case: &semio_s_plugin_norm_compliance::design_case::CaseRow) {
    if case.entry_id != "C98-56" { return; }
    let target = text(case, "frp_assessment_id").unwrap_or("");
    if !target.trim().is_empty() && document.assessments.iter().filter(|row| row.id == target).count() == 1 && document.cases.iter().filter(|row| row.id == case.id).count() == 1 { return; }
    report.push(CheckResult::assess(format!("en1998.3.retrofit.frp-shear.association.{}.verification", case.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "A.4.4.2(9)"), SubjectRef::new(&case.id, format!("cases[id={}]", case.id), lc(&case.id, &case.id)), lc("FRP assessment association", "FRP-Bewertungszuordnung")).status(CheckStatus::UnverifiedBasis).annex(annex).explanation(lc("The FRP evidence must name one unique assessment and case.", "Der FRP-Nachweis muss genau eine eindeutige Bewertung und einen eindeutigen Fall benennen.")).build());
}

/// ⚖️ Checks each uniquely associated, documented hinge independently of the unretrofitted member check.
pub(super) fn check(report: &mut CheckReport, document: &semio_s_artifact_norm_en1998_model::En1998Snapshot, annex: AnnexChoice, assessment: &Assessment) {
    let action = part_3_state::shear_demand(assessment, annex);
    for case in document.cases.iter().filter(|case| case.entry_id == "C98-56" && text(case, "frp_assessment_id") == Some(assessment.id.as_str())) {
        let evaluate = || {
            if document.assessments.iter().filter(|row| row.id == assessment.id).count() != 1 || document.cases.iter().filter(|row| row.id == case.id).count() != 1 || text(case, "frp_member_ref")?.trim().is_empty() { return None; }
            let wrap = HingeWrap { width: number(case, "cyclic_frp_width")?, height: number(case, "cyclic_frp_height")?, effective_depth: number(case, "cyclic_frp_depth")?, wrap_length: number(case, "cyclic_frp_length")?, thickness: number(case, "cyclic_frp_thickness")?, ultimate_strength: number(case, "cyclic_frp_ultimate")?, partial_factor: number(case, "cyclic_frp_factor")? };
            let matches = |entered: f64, metres: f64| metres.is_finite() && metres > 0.0 && (entered - metres * 1000.0).abs() <= 1e-8 * entered.abs().max(1.0);
            if !matches(wrap.width, assessment.section_width_m) || !matches(wrap.height, assessment.section_depth_m) || !matches(wrap.effective_depth, assessment.effective_depth_m) { return None; }
            let base = part_3_state::assessment_shear_capacity(assessment, annex)?;
            let evidence = ShearEvidence { confirmed: text(case, "cyclic_frp_basis")? == "confirmed", source: text(case, "frp_source")?, assessment_id: &assessment.id, associated_assessment_id: text(case, "frp_assessment_id")?, base_resistance_n: base.resistance_n, degradation: base.degradation, gamma_el: assessment.gamma_el, demand_n: action.governing_n() };
            let result = wrap.assessment_shear(&evidence)?;
            Some((result, base, wrap.contribution_n()?))
        };
        let path = format!("cases[id={}]", case.id);
        let check = CheckResult::assess(format!("en1998.3.{}.retrofit.frp-shear.{}.verification", assessment.id, case.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "A.4.4.2(9)"), SubjectRef::new(&assessment.id, &path, lc(&assessment.id, &assessment.id)), lc("FRP-retrofitted cyclic shear", "Zyklische Querkraft mit FRP-Ertüchtigung")).annex(annex);
        let (evaluated, ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(evaluate);
        let check = if let Some((result, base, contribution)) = evaluated {
            let judged = check.ndps(&ndps).utilization(q_force(action.governing_n()), floor_limit(q_force(result.resistance_n))).explanation(lc(&format!("Existing A.12 resistance {:.3} N; A.33 reinforcement contribution {:.3} N is multiplied by degradation {:.6} and divided by γ_el {:.6}; total {:.3} N. Evidence: {}.", base.resistance_n, contribution, base.degradation, assessment.gamma_el, result.resistance_n, text(case, "frp_source").unwrap_or("")), &format!("Bestehender A.12-Widerstand {} N; A.33-Bewehrungsanteil {} N wird mit {} abgemindert und durch γ_el {} geteilt; Gesamtwert {} N. Nachweis: {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", base.resistance_n)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", contribution)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.6}", base.degradation)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.6}", assessment.gamma_el)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", result.resistance_n)), text(case, "frp_source").unwrap_or(""))));
            let holds = action.governing_n() <= result.resistance_n;
            match semio_s_plugin_norm_compliance::record_ndp_reads(|| part_details::chord_capacity(annex, assessment)).0.beyond_model().or_else(|| action.is_open().then(unknown_hinge)).filter(|_| holds) {
                Some(reason) => outside_model(judged, reason),
                None => judged,
            }
        } else {
            check.status(CheckStatus::UnverifiedBasis).explanation(lc("The unique assessment, member hinge, full wrap, matching geometry and material evidence must be documented.", "Eindeutige Bewertung, Bauteilgelenk, vollständige Umschnürung, übereinstimmende Geometrie und Werkstoffnachweise müssen dokumentiert sein."))
        };
        report.push(check.build());
    }
}
