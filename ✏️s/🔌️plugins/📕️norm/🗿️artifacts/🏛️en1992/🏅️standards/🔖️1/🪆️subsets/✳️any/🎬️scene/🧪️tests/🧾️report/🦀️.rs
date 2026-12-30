//! 🧾️ The report every scene test draws: the rows of the product under their owners, without the search for remedies, which no scene shows.

use super::norm::{incremental_evaluation::{evaluate_units, owned}, CheckReport};
use super::model::En1992Snapshot;
use semio_s_artifact_norm_en1992_inferences::{evaluate_without_remedies, En1992Units};
use std::sync::Mutex;

/// 🗃️ The documents evaluated last with their reports: most tests draw the same few examples.
static KNOWN: Mutex<Vec<(En1992Snapshot, CheckReport)>> = Mutex::new(Vec::new());
/// 📏️ The most documents kept.
const KEPT: usize = 24;

/// 📦️ The report exactly as the product files it, with the remedies.
pub(super) fn filed_report_of(document: &En1992Snapshot) -> CheckReport {
    evaluate_units::<En1992Units>(document)
}

/// 🧾️ The rows of `document`, each filed under its owner as in [`filed_report_of`] but without remedies; a document evaluated before is not evaluated again.
pub(super) fn report_of(document: &En1992Snapshot) -> CheckReport {
    let known = |held: &[(En1992Snapshot, CheckReport)]| held.iter().find(|(seen, _)| seen == document).map(|(_, report)| report.clone());
    if let Some(report) = known(&KNOWN.lock().expect("known reports")) {
        return report;
    }
    let report = owned::<En1992Units>(document, evaluate_without_remedies(document));
    let mut held = KNOWN.lock().expect("known reports");
    if held.len() == KEPT {
        held.remove(0);
    }
    held.push((document.clone(), report.clone()));
    report
}
