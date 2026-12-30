//! 📋️ EN 1992 member evaluation against EN 1992-1-1 and 1-2, with optional bridge and liquid-retaining checks.

use super::*;

#[path = "📐️cover-and-constitutive-checks/🦀️.rs"]
mod cover_and_constitutive_checks;
use cover_and_constitutive_checks::{check_bar_cover, check_cover, check_constitutive};

use semio_s_artifact_norm_en1992_member_resistance as resistance_and_serviceability_checks;
pub use resistance_and_serviceability_checks::{crack_case, cracked_before, deep_beam_truss, governing_crack, governing_shear, governing_torsion, torsion_case, torsion_chords, torsion_cover_mm, torsion_t_min_mm, DeepTruss, DEEP_BEAM_RATIO};
use resistance_and_serviceability_checks::{punching_depth, concrete_rows, check_ultimate_resistances, check_crack_width, check_reinforcement_limits, check_strut_and_tie, check_deflection, check_deflection_profile, check_sls_stress_limits};

#[path = "🧱️slenderness-prestress-and-ductility-checks/🦀️.rs"]
mod slenderness_prestress_and_ductility_checks;
pub use slenderness_prestress_and_ductility_checks::{biaxial_moments, governing_column, BiaxialMoments, ColumnMoments};
use slenderness_prestress_and_ductility_checks::{check_column_slenderness, check_prestress, check_ductility};

#[path = "🧷️entity-cases/🦀️.rs"]
pub mod entity_cases;
use entity_cases::check_entity_cases;
pub use entity_cases::evaluate_material_cases;

#[path = "🔥️fire-resistance/🦀️.rs"]
mod fire_resistance;
use fire_resistance::{check_fire_resistance, compressed_at, fire_assumption, under_assumption};

#[path = "🔥️fire-anchorage-bridge-and-liquid-checks/🦀️.rs"]
mod fire_anchorage_bridge_and_liquid_checks;
use fire_anchorage_bridge_and_liquid_checks::{check_fire, check_anchorage_and_laps, check_bar_lengths, check_bridge, check_liquid_retaining};

pub(super) use semio_s_artifact_norm_en1992_checks_evidence::missing_inputs;
use missing_inputs::{end_span_assumption, check_deflection_loads, check_fire_requirement, check_prestress_losses, check_span, check_unread_actions, member_zero_note, missing_input, missing_punching_input, noted};

#[path = "🩹️minimal-remedies/🦀️.rs"]
pub(super) mod minimal_remedies;
use minimal_remedies::attach_minimal_remedies;

/// 📋️ Evaluate one member against EN 1992-1-1/1-2 (+ optional bridge/liquid); every failing check carries the minimal one-click remedies of [`minimal_remedies`].
pub fn evaluate_member(doc: &En1992Snapshot, member: &RcMember) -> Vec<CheckResult> {
    let mut results = evaluate_member_unsolved(doc, member);
    attach_minimal_remedies(doc, member, &mut results);
    results
}

/// ⚡️ The report with the checks of the one dragged member `member_id` re-evaluated against `document` (the preview document): no remedy search, no fire thermal solve (the fire rows stay as they were), every other row untouched and in place, so crack lines and utilisation colours follow the drag within the live budget.
pub fn preview_member_report(document: &En1992Snapshot, report: &semio_s_plugin_norm_compliance::CheckReport, member_id: &str) -> semio_s_plugin_norm_compliance::CheckReport {
    let Some(member) = document.members.iter().find(|m| m.id == member_id) else { return report.clone() };
    let mut candidate = member.clone();
    candidate.fire = None;
    let mut fresh: Vec<CheckResult> = evaluate_member_unsolved(document, &candidate).into_iter().filter(|r| !r.id.starts_with("en1992.1-2.")).collect();
    let mut out = semio_s_plugin_norm_compliance::CheckReport::default();
    let mut placed = false;
    for check in &report.checks {
        if check.subject.entity_id == member_id && !check.id.starts_with("en1992.1-2.") {
            if !placed {
                out.extend(std::mem::take(&mut fresh));
                placed = true;
            }
        } else {
            out.push(check.clone());
        }
    }
    out.extend(fresh);
    out
}

/// 📋️ The member checks without the solved remedies.
pub fn evaluate_member_unsolved(doc: &En1992Snapshot, member: &RcMember) -> Vec<CheckResult> {
    evaluate_member_for(doc, member, &Scope { wanted: None, effects: None, mesh: fire_field::Mesh::Checked })
}

/// 🎯️ What one evaluation of a member covers: every check, or for the check id `wanted` only the group that reports it, which the remedy search re-evaluates; the `effects` of the member when they are known, and the `mesh` of the fire field.
pub(crate) struct Scope<'a> {
    pub wanted: Option<&'a str>,
    pub effects: Option<&'a [DesignEffects]>,
    pub mesh: fire_field::Mesh,
}

/// 🎯️ [`evaluate_member_unsolved`] in a [`Scope`].
pub(crate) fn evaluate_member_for(doc: &En1992Snapshot, member: &RcMember, scope: &Scope<'_>) -> Vec<CheckResult> {
    comparable(member_rows(doc, member, scope))
}

fn member_rows(doc: &En1992Snapshot, member: &RcMember, scope: &Scope<'_>) -> Vec<CheckResult> {
    effort::add(effort::EVALUATION);
    let wanted = scope.wanted;
    let in_group = |starts: &[&str]| wanted.is_none_or(|id| starts.iter().any(|start| id.starts_with(start)));
    let mut out = member_bound_failures(doc, member);
    if !out.is_empty() {
        return out;
    }
    let annex = doc.annex;
    let Some(concrete) = doc.concrete(&member.concrete_grade_id) else {
        let options: Vec<String> = doc.concrete_grades.iter().map(|g| g.id.clone()).collect();
        let mut missing = CheckResult::assess(format!("en1992.materials.concrete.{}", member.id), part_11(), clause_11("§3.1"), member_ref(doc, member, &member_path(&member.id, "concreteGradeId")), l("Concrete grade", "Betonfestigkeitsklasse"))
            .annex(annex)
            .explanation(l(
                &format!("Concrete grade id '{}' is missing.", member.concrete_grade_id),
                &format!("Betonfestigkeitsklasse-Id '{}' fehlt.", member.concrete_grade_id),
            ))
            .status(CheckStatus::Fail);
        missing = missing.remedy(Remedy::one_of(
            member_ref(doc, member, &member_path(&member.id, "concreteGradeId")),
            if options.is_empty() { vec!["c30".into()] } else { options },
            l("Choose one of the entered concrete grades.", "Eine der eingegebenen Betonfestigkeitsklassen wählen."),
        ));
        out.push(missing.build());
        return out;
    };
    let Some(reinf) = doc.reinforcement(&member.reinforcement_grade_id) else {
        let options: Vec<String> = doc.reinforcement_grades.iter().map(|g| g.id.clone()).collect();
        let mut missing = CheckResult::assess(format!("en1992.materials.steel.{}", member.id), part_11(), clause_11("§3.2"), member_ref(doc, member, &member_path(&member.id, "reinforcementGradeId")), l("Reinforcement grade", "Betonstahl"))
            .annex(annex)
            .explanation(l(
                &format!("Reinforcement grade id '{}' is missing.", member.reinforcement_grade_id),
                &format!("Betonstahl-Id '{}' fehlt.", member.reinforcement_grade_id),
            ))
            .status(CheckStatus::Fail);
        missing = missing.remedy(Remedy::one_of(
            member_ref(doc, member, &member_path(&member.id, "reinforcementGradeId")),
            if options.is_empty() { vec!["b500".into()] } else { options },
            l("Choose one of the entered reinforcement grades.", "Eine der eingegebenen Betonstahlgüten wählen."),
        ));
        out.push(missing.build());
        return out;
    };
    let f_ck = concrete.f_ck;
    let f_yk = reinf.f_yk;
    let e_s = reinf.e_s;
    let eps_cu2 = concrete.eps_cu2();
    let n_parabola = concrete.n_parabola();
    let f_ck_cube = concrete.f_ck_cube();
    let params = na_de::AnnexParams::for_choice(annex);
    if in_group(&["en1992.4."]) { check_cover(doc, member, &mut out, annex, f_ck); }
    if in_group(&["en1992.4."]) { check_bar_cover(doc, member, &mut out, annex, f_ck); }
    if in_group(&["en1992.3."]) { check_constitutive(doc, member, &mut out, annex, concrete, f_ck, eps_cu2, n_parabola, f_ck_cube); }
    let effects: std::borrow::Cow<[DesignEffects]> = scope.effects.map_or_else(|| std::borrow::Cow::Owned(combine_member_actions(member, &record_ndp_reads(|| doc.action_factors()).0)), std::borrow::Cow::Borrowed);
    let sections = record_ndp_reads(|| Sections::of(doc, member, f_ck, f_yk, e_s, annex, &effects)).0;
    let geo = sections.sagging().geo;
    let has = |situation: &str| effects.iter().any(|e| e.situation == situation);
    let fire_situation = if ndp(annex, "ndp.en1992.psi-fire-lead") >= 1.5 || !has("sls_freq") { "sls_qp" } else { "sls_freq" };
    if in_group(&["en1992.5.3."]) { check_span(doc, member, &mut out, annex); }
    if in_group(&["en1992.5.1."]) { check_unread_actions(doc, member, &mut out, annex); }
    if in_group(&["en1992.1-2."]) { check_fire_requirement(doc, member, &mut out, annex); }
    if in_group(&["en1992.7.4."]) { check_deflection_loads(doc, member, &mut out, annex); }
    if in_group(&["en1992.5.10."]) { check_prestress_losses(doc, member, &mut out, annex); }
    if in_group(&["en1992.6.1.", "en1992.6.2.", "en1992.6.3.", "en1992.6.4.", "en1992.9.4.3."]) { check_ultimate_resistances(doc, member, &mut out, annex, f_ck, f_yk, &sections, &effects); }
    if in_group(&["en1992.7.3."]) { check_crack_width(doc, member, &mut out, annex, f_ck, e_s, &sections, &effects); }
    if in_group(&["en1992.9.minas.", "en1992.9.maxas."]) { check_reinforcement_limits(doc, member, &mut out, annex, f_ck, f_yk, &sections, &effects); }
    if in_group(&["en1992.6.5."]) { check_strut_and_tie(doc, member, &mut out, annex, f_ck, &geo); }
    if in_group(&["en1992.7.4."]) { check_deflection(doc, member, &mut out, annex, f_ck, f_yk, sections.spanning(member)); }
    if in_group(&["en1992.7.4."]) { check_deflection_profile(doc, member, &mut out, annex, concrete, e_s, &sections, &effects); }
    if in_group(&["en1992.5.8."]) { check_column_slenderness(doc, member, &mut out, annex, &sections, &effects); }
    if in_group(&["en1992.5.10.", "en1992.integrity."]) { check_prestress(doc, member, &mut out, annex, f_ck, &geo, &effects); }
    if in_group(&["en1992.annexC."]) { check_ductility(doc, member, &mut out, annex, reinf); }
    if in_group(&["en1992.1-2."]) { check_fire(doc, member, &mut out, annex, geo.fire_dimension(member.kind), &sections.sagging().sec, compressed_at(&effects, fire_situation)); }
    if in_group(&["en1992.1-2."]) { check_fire_resistance(doc, member, &mut out, annex, &sections, f_yk, &effects, fire_situation, scope.mesh); }
    if in_group(&["en1992.7.2."]) { check_sls_stress_limits(doc, member, &mut out, annex, f_ck, f_yk, &sections, &effects); }
    if in_group(&["en1992.8.4.", "en1992.8.7."]) { check_anchorage_and_laps(doc, member, &mut out, annex, concrete, f_yk, &params); }
    if in_group(&["en1992.8.4."]) { check_bar_lengths(doc, member, &mut out, annex); }
    if in_group(&["en1992-2."]) { check_bridge(doc, member, &mut out, annex, f_ck); }
    if in_group(&["en1992-3."]) { check_liquid_retaining(doc, member, &mut out, annex, e_s, conc(f_ck / 1.0e6).ecm * 1.0e6, governing_crack(member, &sections, annex, f_ck, e_s, &effects).filter(|(_, width)| width.is_finite())); }
    end_span_assumption(doc, member, &mut out);
    if wanted.is_none() { check_entity_cases(doc, member, &mut out, annex, f_ck, f_yk, punching_depth(&sections, &effects)); }
    out
}
