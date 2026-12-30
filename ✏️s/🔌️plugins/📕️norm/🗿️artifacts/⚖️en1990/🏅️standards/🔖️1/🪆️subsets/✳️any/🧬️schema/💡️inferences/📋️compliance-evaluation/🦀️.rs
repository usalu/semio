//! 📋️ Evaluation entry point of the EN 1990 compliance report: the member loop that gathers every check into one report. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::incremental_evaluation::Gate;

//#region 🔖️ComplianceReport
pub fn evaluate(document: &En1990Snapshot) -> CheckReport {
    evaluate_scoped(document, Scope::All)
}

/// ⚖️ The global part of the document-wide verdicts.
pub const VERDICTS_PART: &str = "document";

/// 📏️ The global part of the input bounds: it reads every number of the bounded rows, so it is a unit of its own and an edit of a row number leaves the verdicts clean.
pub const INPUT_BOUNDS_PART: &str = "input-bounds";

/// 🛂️ What every member and document-analysis row needs from the document-wide gates: whether the inputs are valid and which members have broken or missing wiring. One gate belongs to the unit list of one document revision ([`En1990Units`] creates it), so a cold pass over `n` members evaluates the gates once, not `n` times.
pub struct RowGate {
    admitted: bool,
    broken: std::collections::BTreeSet<String>,
}

impl RowGate {
    pub fn of(document: &En1990Snapshot) -> Self {
        let mut sink = CheckReport::default();
        let admitted = push_input_validation(&mut sink, document);
        let broken = if admitted && !document.members.is_empty() { push_referential_integrity(&mut sink, document) } else { std::collections::BTreeSet::new() };
        Self { admitted, broken }
    }

    pub fn admitted(&self) -> bool {
        self.admitted
    }

    pub fn broken(&self) -> &std::collections::BTreeSet<String> {
        &self.broken
    }
}

/// 🧼️ Starts a row with an empty NDP read log: reads a previous row did not cite must not leak into the first check of this one, so a row yields the same checks alone (as a unit) and inside the whole report.
fn isolate() {
    semio_s_plugin_norm_compliance::drain_ndp_reads();
}

/// 🎯️ The evaluation restricted to `scope` (every check outside the member loop, or one member row); the gates (input validation, empty members, broken wiring) are evaluated per call, so the ordered concatenation of the scopes is [`evaluate`]; a unit list shares them through [`evaluate_gated`].
pub fn evaluate_scoped(document: &En1990Snapshot, scope: Scope<'_>) -> CheckReport {
    evaluate_gated(document, scope, &Gate::new())
}

/// 🎯️ [`evaluate_scoped`] with the row gates taken from `gate` (computed by the first row that asks); the global scopes emit the gate checks themselves and never read it.
pub fn evaluate_gated(document: &En1990Snapshot, scope: Scope<'_>, gate: &Gate<RowGate>) -> CheckReport {
    let mut report = CheckReport::default();
    isolate();
    let own = scope.part(VERDICTS_PART).then(|| push_verdicts(&mut report, document));
    if scope.part(INPUT_BOUNDS_PART) {
        isolate();
        push_input_bounds(&mut report, document);
    }
    if matches!(scope, Scope::Globals | Scope::Part(_)) {
        return report;
    }
    let RowGate { admitted, broken } = own.as_ref().unwrap_or_else(|| gate.get(|| RowGate::of(document)));
    if !admitted {
        return report;
    }
    for (_, member) in document.members.iter().enumerate().filter(|(index, _)| scope.admits("members", *index)).inspect(|_| isolate()) {
        if broken.contains(&member.id) {
            push_member_unassessable(&mut report, document, member);
            continue;
        }
        push_missing_effects(&mut report, document, member);
        push_zero_actions(&mut report, document, member);
        let actions = member_actions(document, &member.id);
        let open = open_actions(document, member);
        if actions.iter().all(|action| action.value == 0.0) {
            push_member_without_actions(&mut report, document, member, &open);
        } else {
            push_uls_str_geo(&mut report, document, member, &actions, &open);
            push_geo_set_c(&mut report, document, member, &actions, &open);
            push_traffic_group_combinations(&mut report, document, member, &actions);
            push_uls_equ(&mut report, document, member, &actions, &open);
            push_accidental(&mut report, document, member, &actions, &open);
            push_seismic(&mut report, document, member, &actions, &open);
            push_sls_action_effects(&mut report, document, member, &actions, &open);
            push_fat(&mut report, document, member, &actions, &open);
            push_execution_situation(&mut report, document, member, &actions, &open);
        }
        push_sls_deflection(&mut report, document, member);
        push_sls_vibration(&mut report, document, member);
        push_limit_basis(&mut report, document, member);
        push_a2_bridge_sls(&mut report, document, member);
        push_rail_sls(&mut report, document, member);
        push_frame_drift(&mut report, document, member);
        push_material_design(&mut report, document, member);
        push_geometry_design(&mut report, document, member);
        push_analysis_model(&mut report, document, member);
        push_fatigue_damage(&mut report, document, member);
    }
    push_document_analyses(&mut report, document, scope);
    report
}

/// ⚖️ The document-wide verdicts (validation, integrity, reliability class, working life, Annex B, overrides, traffic groups) and the gate they give the rows of the same pass.
fn push_verdicts(report: &mut CheckReport, document: &En1990Snapshot) -> RowGate {
    let admitted = push_input_validation(report, document);
    if !admitted || document.members.is_empty() {
        if admitted {
            report.push(
                CheckResult::assess("en1990.members", "EN 1990", ClauseId::new("EN 1990", "§2", "members"), project_subject(document), copy("Members", "Bauteile"))
                .not_applicable(copy("No members / verification points defined.", "Keine Bauteile / Nachweisstellen definiert."))
                .annex(document.annex)
                .build(),
            );
        }
        return RowGate { admitted, broken: Default::default() };
    }
    let broken = push_referential_integrity(report, document);
    push_rc_vs_cc(report, document);
    push_design_working_life(report, document);
    push_annex_b_dsl_il(report, document);
    push_k_fi_applied(report, document);
    for index in 0..document.factor_overrides.len() {
        push_factor_overrides(report, document, index);
    }
    push_traffic_groups(report, document);
    push_traffic_group_rows(report, document);
    report.push(check_reliability_index_for(document.beta_computed, document.consequence_class, document.reliability_class.number(), document.reference_period_years, document.annex));
    RowGate { admitted, broken }
}

/// 📊️ The reliability analyses, test series and design cases of the document, independent of the member loop.
fn push_document_analyses(report: &mut CheckReport, document: &En1990Snapshot, scope: Scope<'_>) {
    for (_, analysis) in document.reliability_analyses.iter().enumerate().filter(|(index, _)| scope.admits("reliabilityAnalyses", *index)).inspect(|_| isolate()) {
        push_reliability_analysis(report, document, analysis);
    }
    for (_, series) in document.test_series.iter().enumerate().filter(|(index, _)| scope.admits("testSeries", *index)).inspect(|_| isolate()) {
        push_test_series(report, document, series);
        push_test_standard(report, document, series);
    }
    for (_, case) in document.cases.iter().enumerate().filter(|(index, _)| scope.admits("cases", *index)).inspect(|_| isolate()) {
        report.extend(catalogue::evaluate_design_case(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(case), document.annex));
    }
}
//#endregion 🔖️ComplianceReport
