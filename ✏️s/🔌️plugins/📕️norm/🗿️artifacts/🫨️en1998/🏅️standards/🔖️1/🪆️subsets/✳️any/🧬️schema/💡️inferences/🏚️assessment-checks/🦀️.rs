//! 🏚️ Assessment checks of EN 1998-3 beyond the chord rotation: the cyclic shear verification of the brittle mechanism (AS-06, AS-07) and the knowledge level gating of the analysis method (AS-01, AS-08). See [`super::part_details`] and [`part_3_state`].

use super::*;
use semio_s_artifact_norm_en1998_schema::part_3_state::{self, AnalysisMethod};
use semio_s_plugin_norm_compliance::CheckStatus;

#[path = "🧵️frp-shear.rs"]
mod frp_shear;

type Assessment = semio_s_artifact_norm_en1998_model::En1998Assessment;

/// 🧭 The analysis method in words.
fn method_name(method: AnalysisMethod) -> (&'static str, &'static str) {
    match method {
        AnalysisMethod::LateralForce => ("lateral force", "Ersatzkraftverfahren"),
        AnalysisMethod::ModalResponseSpectrum => ("modal response spectrum", "modales Antwortspektrenverfahren"),
        AnalysisMethod::NonlinearStatic => ("nonlinear static (pushover)", "nichtlinear statisches Verfahren (Pushover)"),
        AnalysisMethod::NonlinearTimeHistory => ("nonlinear time history", "nichtlineare Zeitverlaufsberechnung"),
    }
}

fn known_methods(kl: semio_s_artifact_norm_en1998_model::KnowledgeLevel) -> (String, String) {
    let (en, de): (Vec<_>, Vec<_>) = AnalysisMethod::permitted_methods(kl).into_iter().map(method_name).unzip();
    (en.join(", "), de.join(", "))
}

/// 📅 Note of the limit state check on the NA-DE return period: under the German annex the registry row `ndp.en1998.en3.na.return-period` fixes T_R = 475 yr for every limit state (AS-10) and the capacity checks apply it; the row is unverified and names the NDP of clause 2.1 of the National Annex to EN 1998-3 that has to be read; empty under the EN annex.
pub fn na_return_period_note(annex: AnnexChoice, german: bool) -> String {
    let Some(period) = semio_s_plugin_norm_compliance::ndp_number_opt("ndp.en1998.en3.na.return-period", annex) else { return String::new() };
    if german {
        format!("; NA-DE legt T_R = {period:.0} a fest (a_gR nach Tabelle NA.1) und die Grenzzustandsnachweise wenden diese Periode an (UNGEPRÜFT: Registerzeile ohne gelesenen Text, zu lesen ist der NDP zu Abschnitt 2.1 des Nationalen Anhangs zu EN 1998-3)")
    } else {
        format!("; NA-DE fixes T_R = {period:.0} yr (a_gR of Table NA.1) and the limit state checks apply this period (UNVERIFIED: registry row without a read text, the NDP to read is clause 2.1 of the National Annex to EN 1998-3)")
    }
}

/// 📏 Largest shear span ratio L_V/h of a short column, whose diagonal strut can crush first (EN 1998-3 A.3.3.1(3), not compared with the print).
const SHORT_COLUMN_RATIO: f64 = 2.0;

/// 🔧 Verifies the brittle shear mechanism of an assessed member, E_d = V_Ed ≤ R_d = V_R of the cyclic shear capacity with the strengths f_m/(CF γ_m) degraded by the plastic ductility demand (EN 1998-3 4.4 and A.3.3); leaves a section without a shear demand open, fails with the names of the missing fields while a demand is entered without a complete section.
pub fn check_cyclic_shear(report: &mut CheckReport, annex: AnnexChoice, a: &Assessment) {
    let demand = a.shear_force_demand_n.abs();
    let (shear, shear_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_3_state::assessment_shear_capacity(a, annex));
    let path = id_sel("assessments", &a.id);
    let check = CheckResult::assess(
        format!("en1998.3.{}.cyclicShear", a.id),
        "DIN EN 1998-3",
        ClauseId::new("EN 1998-3", "3", "A.3.3"),
        SubjectRef::new(&a.id, format!("{path}.shearForceDemandN"), lc(&a.id, &a.id)),
        lc("Cyclic shear capacity of the brittle mechanism", "Zyklische Querkrafttragfähigkeit des spröden Mechanismus"),
    );
    let need = |field: &str, en: &str, de: &str, value: f64| Need::new(&a.id, &path, field, en, de, value);
    if demand == 0.0 && a.section_depth_m > 0.0 {
        report.push(confirm(check, &[need("shearForceDemandN", "shear demand V_Ed", "Querkrafteinwirkung V_Ed", demand)]).annex(annex).ndps(&shear_ndps).build());
        return;
    }
    if demand == 0.0 {
        report.push(check.not_applicable(lc("Neither a shear demand V_Ed nor a member section is entered: the brittle mechanism is not verified.", "Weder eine Querkrafteinwirkung V_Ed noch ein Bauteilquerschnitt ist eingegeben: der spröde Mechanismus ist nicht nachgewiesen.")).annex(annex).build());
        return;
    }
    let needs = [
        need("sectionDepthM", "section depth h", "Querschnittshöhe h", a.section_depth_m),
        need("sectionWidthM", "section width b", "Querschnittsbreite b", a.section_width_m),
        need("effectiveDepthM", "effective depth d below the section depth", "statische Nutzhöhe d unter der Querschnittshöhe", if a.effective_depth_m < a.section_depth_m { a.effective_depth_m } else { 0.0 }),
        need("shearSpanM", "shear span L_V", "Schublänge L_V", a.shear_span_m),
        need("tensionSteelAreaM2", "tension reinforcement A_s1", "Zugbewehrung A_s1", a.tension_steel_area_m2),
        need("steelYieldMpa", "mean steel strength f_y", "mittlere Stahlfestigkeit f_y", a.steel_yield_mpa),
        need("concreteStrengthMpa", "mean concrete strength f_c", "mittlere Betonfestigkeit f_c", a.concrete_strength_mpa),
    ];
    let Some(shear) = shear else {
        let underived = check.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc("The shear capacity cannot be derived from the entered section.", "Die Querkrafttragfähigkeit lässt sich aus dem eingegebenen Querschnitt nicht ableiten."));
        report.push(require(underived, &needs).annex(annex).ndps(&shear_ndps).build());
        return;
    };
    let basis = part_3_state::basis(a, annex);
    let action = part_3_state::shear_demand(a, annex);
    let demand = action.governing_n();
    let (hinge_en, hinge_de) = if action.from_hinge() {
        (format!("; the member yields in bending, so the shear at its flexural strength M/L_V = {demand:.0} N counts instead of the smaller entered V_Ed = {:.0} N", action.entered_n), format!("; das Bauteil fließt auf Biegung, daher zählt die Querkraft bei seiner Biegetragfähigkeit M/L_V = {demand:.0} N statt der kleineren eingegebenen V_Ed = {:.0} N", action.entered_n))
    } else {
        (String::new(), String::new())
    };
    let mut check = check
    .utilization(q_force(demand), floor_limit(q_force(shear.resistance_n)))
    .annex(annex)
    .explanation(lc(
        &(format!("E_d = {:.0} N against R_d = V_R = {:.0} N (axial {:.0} N, concrete {:.0} N, stirrups {:.0} N, degradation {:.3} at μ_pl {:.2}, x {:.3} m, CF {:.2}, γ_el {:.2}, brittle strengths f_m/(CF γ_m))", demand, shear.resistance_n, shear.axial_n, shear.concrete_n, shear.stirrup_n, shear.degradation, shear.plastic_ductility, shear.neutral_axis_m, basis.cf, a.gamma_el) + &hinge_en),
        &(format!("E_d = {:.0} N gegen R_d = V_R = {:.0} N (Normalkraft {:.0} N, Beton {:.0} N, Bügel {:.0} N, Abminderung {} bei μ_pl {}, x {} m, CF {}, γ_el {}, spröde Festigkeiten f_m/(CF γ_m))", demand, shear.resistance_n, shear.axial_n, shear.concrete_n, shear.stirrup_n, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", shear.degradation)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", shear.plastic_ductility)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", shear.neutral_axis_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", basis.cf)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", a.gamma_el))) + &hinge_de),
    ));
    if demand > shear.resistance_n {
        check = cyclic_shear_remedy(check, annex, a, &path, &action);
    } else if a.shear_span_m <= SHORT_COLUMN_RATIO * a.section_depth_m {
        let ratio = a.shear_span_m / a.section_depth_m;
        check = outside_model(check, lc(&format!("L_V/h = {ratio:.2} makes this a short column, whose resistance is also limited by the crushing of the concrete strut along its diagonal (EN 1998-3 A.3.3.1(3)); this limit is not calculated here."), &format!("L_V/h = {} macht dies zu einer kurzen Stütze, deren Widerstand auch durch das Zerdrücken der Betonstrebe entlang ihrer Diagonale begrenzt ist (EN 1998-3 A.3.3.1(3)); diese Grenze wird hier nicht berechnet.", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}")))));
    } else if let Some(reason) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_details::chord_capacity(annex, a)).0.beyond_model() {
        check = outside_model(check, reason);
    } else if action.is_open() {
        check = outside_model(check, unknown_hinge());
    }
    let ndps = ["ndp.en1998.en3.shear.axial-limit", "ndp.en1998.en3.shear.ductility-cap", "ndp.en1998.en3.shear.ductility-slope", "ndp.en1998.en3.shear.base", "ndp.en1998.en3.shear.rho-min", "ndp.en1998.en3.shear.slenderness-slope", "ndp.en1998.en3.shear.slenderness-cap", "ndp.en1998.en3.chord-rotation.sd-factor", "ndp.en1992.m-01.gamma-c-persistent", "ndp.en1992.gamma-s"];
    report.push(check.ndps(&ndps).ndps(&shear_ndps).build());
}

/// ❔ The reason why a yielding member without a known flexural strength gets no shear verdict.
fn unknown_hinge() -> LocalizedCopy {
    lc("the member yields in bending, but its section gives no flexural strength, so the shear it can cause is not known.", "das Bauteil fließt auf Biegung, sein Querschnitt liefert aber keine Biegetragfähigkeit, daher ist die Querkraft, die es hervorrufen kann, nicht bekannt.")
}

fn cyclic_shear_remedy(check: semio_s_plugin_norm_compliance::CheckBuilder, annex: AnnexChoice, a: &Assessment, path: &str, action: &part_3_state::ShearDemand) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let demand = action.governing_n();
    let reach = |spacing: f64| part_3_state::assessment_shear_capacity(&Assessment { stirrup_spacing_m: spacing, ..a.clone() }, annex).map_or(0.0, |s| s.resistance_n);
    if a.stirrup_leg_area_m2 > 0.0 && a.stirrup_spacing_m > 0.02 && reach(0.02) >= demand {
        let (mut high, mut low) = (a.stirrup_spacing_m, 0.02);
        for _ in 0..48 {
            let mid = 0.5 * (high + low);
            if reach(mid) >= demand { low = mid } else { high = mid }
        }
        return check.remedy(Remedy::at_most(
            SubjectRef::new(&a.id, format!("{path}.stirrupSpacingM"), lc("Stirrup spacing s_h", "Bügelabstand s_h")),
            q_len(a.stirrup_spacing_m),
            q_len(low),
            lc("Reduce the stirrup spacing to raise the stirrup contribution V_w of the cyclic shear capacity.", "Bügelabstand verringern, um den Bügelanteil V_w der zyklischen Querkrafttragfähigkeit zu erhöhen."),
        ));
    }
    if action.from_hinge() {
        return check.remedy(Remedy::advisory(SubjectRef::new(&a.id, format!("{path}.stirrupSpacingM"), lc("Stirrup spacing s_h", "Bügelabstand s_h")), lc("Strengthen the member in shear (jacket, FRP): its own flexural strength causes the shear, so a smaller entered demand does not help.", "Bauteil auf Querkraft verstärken (Mantel, FRP): seine eigene Biegetragfähigkeit ruft die Querkraft hervor, eine kleinere eingegebene Beanspruchung hilft daher nicht.")));
    }
    let capacity = reach(a.stirrup_spacing_m);
    let bound = if a.shear_force_demand_n < 0.0 { Remedy::at_least } else { Remedy::at_most };
    check.remedy(bound(
        SubjectRef::new(&a.id, format!("{path}.shearForceDemandN"), lc("Shear force demand V_Ed", "Querkraftbeanspruchung V_Ed")),
        q_force(demand),
        q_force(capacity.copysign(a.shear_force_demand_n)),
        lc("Strengthen the member in shear (jacket, FRP) or reduce the shear demand, e.g. by limiting the flexural hinge capacity.", "Bauteil auf Querkraft verstärken (Mantel, FRP) oder die Querkraftbeanspruchung verringern, z. B. durch Begrenzung der Biegegelenk-Kapazität."),
    ))
}

/// 🧭 Whether the assessment of the supported building runs the pushover (N2) analysis: the building is found and every storey has a shear resistance.
pub fn pushover_used(document: &semio_s_artifact_norm_en1998_model::En1998Snapshot, a: &Assessment) -> bool {
    document.buildings.iter().find(|b| b.id == a.supported_building_id).is_some_and(|b| !b.storeys.is_empty() && b.storeys.iter().all(|s| s.shear_resistance_n > 0.0))
}

/// 🧭 The analysis method of an assessment: the typed input `analysisMethod`, or for `derived` the pushover (N2) when the supported building has a shear resistance in every storey and the lateral force method otherwise (EN 1998-3 4.3).
pub fn analysis_method(document: &semio_s_artifact_norm_en1998_model::En1998Snapshot, a: &Assessment) -> AnalysisMethod {
    use semio_s_artifact_norm_en1998_model::AnalysisMethodChoice as Choice;
    match a.analysis_method {
        Choice::Derived if pushover_used(document, a) => AnalysisMethod::NonlinearStatic,
        Choice::Derived | Choice::Lf => AnalysisMethod::LateralForce,
        Choice::Mrs => AnalysisMethod::ModalResponseSpectrum,
        Choice::Pushover => AnalysisMethod::NonlinearStatic,
        Choice::Nlth => AnalysisMethod::NonlinearTimeHistory,
    }
}

/// 🧭 Reports the analysis methods the assessment uses against those its knowledge level permits (EN 1998-3 Table 3.1): the lateral force capacity check is always permitted, the pushover (N2) check needs KL2 or KL3; a violation is a warning with the remedy to raise the knowledge level.
pub fn check_analysis_method(report: &mut CheckReport, annex: AnnexChoice, document: &semio_s_artifact_norm_en1998_model::En1998Snapshot, a: &Assessment) {
    let basis = part_3_state::basis(a, annex);
    let used = analysis_method(document, a);
    let ok = used.permitted_at(a.knowledge_level);
    let path = id_sel("assessments", &a.id);
    let kl = part_3_state::knowledge_level_token(a.knowledge_level).to_uppercase();
    let (name, permitted) = (method_name(used), known_methods(a.knowledge_level));
    let mut check = CheckResult::assess(
        format!("en1998.3.{}.analysisMethod", a.id),
        "DIN EN 1998-3",
        ClauseId::new("EN 1998-3", "3", "4.3"),
        SubjectRef::new(&a.id, format!("{path}.analysisMethod"), lc(&a.id, &a.id)),
        lc("Analysis method permitted by the knowledge level", "Vom Kenntnisstand erlaubtes Berechnungsverfahren"),
    )
    .status(if ok { CheckStatus::Pass } else { CheckStatus::Warning })
    .annex(annex)
    .explanation(lc(
        &format!("Analysis method {} with knowledge level {kl} (CF {:.2}, applied {:.2}); permitted: {}", name.0, basis.cf_table, basis.cf, permitted.0),
        &format!("Berechnungsverfahren {} mit Kenntnisstand {kl} (CF {}, angesetzt {}); erlaubt: {}", name.1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", basis.cf_table)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", basis.cf)), permitted.1),
    ));
    if !ok {
        check = check.remedy(Remedy::one_of(
            SubjectRef::new(&a.id, format!("{path}.knowledgeLevel"), lc("Knowledge level", "Kenntnisstand")),
            vec!["kl2".into(), "kl3".into()],
            lc("Raise the knowledge level to KL2 or KL3 (extended or comprehensive investigation) or restrict the assessment to the lateral force and modal response spectrum methods.", "Kenntnisstand auf KL2 oder KL3 anheben (erweiterte oder umfassende Untersuchung) oder die Bewertung auf Ersatzkraft- und Antwortspektrenverfahren beschränken."),
        ));
        check = check.remedy(Remedy::one_of(
            SubjectRef::new(&a.id, format!("{path}.analysisMethod"), lc("Analysis method", "Berechnungsverfahren")),
            vec!["lf".into(), "mrs".into()],
            lc("Choose the lateral force or the modal response spectrum method, the methods KL1 permits.", "Ersatzkraft- oder modales Antwortspektrenverfahren wählen, die Verfahren, die KL1 erlaubt."),
        ));
    }
    report.push(check.build());
}

/// 🧵️ Reports assessment-linked FRP cyclic-shear evidence.
pub fn check_frp_shear(report: &mut CheckReport, document: &semio_s_artifact_norm_en1998_model::En1998Snapshot, annex: AnnexChoice, assessment: &Assessment) { frp_shear::check(report, document, annex, assessment); }

/// 🔗️ Reports unresolved FRP assessment associations.
pub fn check_frp_association(report: &mut CheckReport, document: &semio_s_artifact_norm_en1998_model::En1998Snapshot, annex: AnnexChoice, case: &semio_s_plugin_norm_compliance::design_case::CaseRow) { frp_shear::check_association(report, document, annex, case); }
