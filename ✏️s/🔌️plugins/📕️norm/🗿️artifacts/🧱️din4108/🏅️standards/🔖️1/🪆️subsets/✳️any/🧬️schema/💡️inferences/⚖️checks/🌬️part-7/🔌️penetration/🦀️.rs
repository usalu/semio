//! 🔌️ Planning clearance and documented installation of airtight-sheet penetrations.
//! @see https://www.baunormenlexikon.de/norm/din-4108-7/b03b5034-2a8d-4e24-ac40-4369ee2b8751

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef, UnitId};

pub(crate) const ENTRY: &str = "DINL-05";
const STANDARD: &str = "DIN 4108-7:2026-04";
const KEYS: &[&str] = &["penetration_detail", "penetration_plan", "penetration_product", "penetration_available", "penetration_required", "penetration_inspection", "penetration_seal"];
const CHOICES: &[InputChoice] = &[
    InputChoice::new("unknown", "Unverified", "Ungeprüft"),
    InputChoice::new("complete", "Connection airtight around the penetration", "Anschluss an der Durchdringung umlaufend luftdicht"),
    InputChoice::new("incomplete", "Connection interrupted or leaking", "Anschluss unterbrochen oder undicht"),
];
const INPUTS: &[InputSpec] = &[
    InputSpec::text(KEYS[0], "Penetration through an airtight sheet", "Durchdringung einer Luftdichtheitsbahn").scope(ENTRY),
    InputSpec::text(KEYS[1], "Drawing or survey showing the tightest clearance", "Zeichnung oder Aufmaß mit dem kleinsten Abstand").scope(ENTRY),
    InputSpec::text(KEYS[2], "Installation instructions or project clearance basis", "Montageanleitung oder projektspezifische Abstandsgrundlage").scope(ENTRY),
    InputSpec::number(KEYS[3], "Smallest available clearance to neighbouring penetrations or building elements", "Kleinster verfügbarer Abstand zu benachbarten Durchdringungen oder Bauteilen", UnitId::Millimetre).scope(ENTRY),
    InputSpec::number(KEYS[4], "Minimum clearance required by the recorded installation method", "Nach dokumentiertem Einbauverfahren erforderlicher Mindestabstand", UnitId::Millimetre).scope(ENTRY),
    InputSpec::text(KEYS[5], "Installed seal inspection reference", "Prüfnachweis zum ausgeführten Anschluss").scope(ENTRY),
    InputSpec::choice(KEYS[6], "Inspection finding", "Prüfbefund", CHOICES).scope(ENTRY),
];

fn working_clearance(detail: &str, plan: &str, product: &str, available: f64, required: f64) -> Option<bool> {
    let source_present = [detail, plan, product].iter().all(|source| !source.trim().is_empty());
    (source_present && available.is_finite() && available >= 0.0 && required.is_finite() && required > 0.0).then_some(available >= required)
}

fn installed_seal(detail: &str, inspection: &str, finding: &str) -> Option<bool> {
    match (detail.trim().is_empty(), inspection.trim().is_empty(), finding) {
        (false, false, "complete") => Some(true),
        (false, false, "incomplete") => Some(false),
        _ => None,
    }
}

fn status(result: Option<bool>) -> CheckStatus {
    match result { Some(true) => CheckStatus::Pass, Some(false) => CheckStatus::Fail, None => CheckStatus::UnverifiedBasis }
}

pub(crate) struct PenetrationCases;

impl CaseCatalogue for PenetrationCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: ENTRY, part: STANDARD, clause: "9.2.4", en: "Airtight-sheet penetration", de: "Durchdringung einer Luftdichtheitsbahn", inputs: KEYS, geometry: None }]
    }

    fn vocabulary() -> &'static [InputSpec] { INPUTS }

    fn evaluate(_: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let text = |index: usize| case.values.texts.get(KEYS[index]).map_or("", String::as_str);
        let number = |index: usize| case.values.numbers.get(KEYS[index]).copied().unwrap_or(f64::NAN);
        let check = |suffix: &str, title: LocalizedCopy| CheckResult::assess(
            format!("din4108-7.penetration.{}.{suffix}", case.id), STANDARD, ClauseId::new("DIN 4108-7", "7", "9.2.4"),
            SubjectRef::new(&case.id, format!("cases[id={}].{}", case.id, KEYS[0]), title.clone()), title,
        ).annex(annex);
        let available = number(3);
        let required = number(4);
        let planned = working_clearance(text(0), text(1), text(2), available, required);
        let mut plan = check("clearance", LocalizedCopy::new("Penetration working clearance", "Arbeitsabstand an der Durchdringung"));
        if planned.is_some() {
            plan = plan.minimum(Quantity::new(QuantityKind::Length, available / 1000.0), Quantity::new(QuantityKind::Length, required / 1000.0));
        }
        let plan = plan.status(status(planned)).explanation(match planned {
            Some(true) => LocalizedCopy::new("The documented minimum clearance meets the value required by the recorded installation method.", "Der dokumentierte kleinste Abstand erreicht den nach dem erfassten Einbauverfahren erforderlichen Wert."),
            Some(false) => LocalizedCopy::new("The documented minimum clearance falls below the requirement of the recorded installation method.", "Der dokumentierte kleinste Abstand unterschreitet die Vorgabe des erfassten Einbauverfahrens."),
            None => LocalizedCopy::new("Identify the penetration, drawing or survey and installation basis. Enter the available and required clearance.", "Durchdringung, Zeichnung oder Aufmaß und Einbaugrundlage angeben. Verfügbaren und erforderlichen Abstand erfassen."),
        });
        let installed = installed_seal(text(0), text(5), text(6));
        let installation = check("seal", LocalizedCopy::new("Installed penetration seal", "Ausgeführte Abdichtung der Durchdringung")).status(status(installed)).explanation(match installed {
            Some(true) => LocalizedCopy::new("The inspection documents an airtight connection around the penetration.", "Die Prüfung dokumentiert einen umlaufend luftdichten Anschluss an der Durchdringung."),
            Some(false) => LocalizedCopy::new("The inspection documents an interrupted or leaking connection.", "Die Prüfung dokumentiert einen unterbrochenen oder undichten Anschluss."),
            None => LocalizedCopy::new("Identify the penetration and record the inspection reference and finding for the installed connection.", "Durchdringung bezeichnen und Prüfnachweis sowie Befund zum ausgeführten Anschluss erfassen."),
        });
        vec![plan.build(), installation.build()]
    }
}
