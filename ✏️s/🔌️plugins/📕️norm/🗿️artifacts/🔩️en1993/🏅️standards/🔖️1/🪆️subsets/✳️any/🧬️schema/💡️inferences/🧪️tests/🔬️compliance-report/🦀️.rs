//! 🔬️ evaluate() report shape for hierarchical EN 1993 subject.

use semio_s_plugin_norm_compliance::CheckStatus;
use crate::evaluate;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

#[test]
fn authored_case_edits_change_the_ordered_report() {
    use semio_s_artifact_norm_en1993_checks::{case_catalogue::En1993Cases, En1993Units};
    use semio_s_plugin_norm_compliance::{AnnexChoice, design_case, incremental_evaluation::evaluate_units};

    let entry = design_case::entry::<En1993Cases>("C93-01").unwrap();
    let row = design_case::CaseRow::from(&design_case::seed::<En1993Cases>(&entry, "plate-authored"));
    let mut document = En1993Snapshot::example(AnnexChoice::En);
    document.cases.push(row);
    let result = |document: &En1993Snapshot| {
        let report = evaluate(document);
        assert_eq!(evaluate_units::<En1993Units>(document), report);
        report.checks.into_iter().find(|check| check.subject.path == "cases[id=plate-authored]")
    };
    let original = result(&document).unwrap().computed.value;
    document.cases[0].numbers.iter_mut().find(|number| number.id == "p_plate").unwrap().value *= 2.0;
    let edited = result(&document).unwrap().computed.value;
    assert!((edited - 2.0 * original).abs() <= 1e-8 * edited.abs().max(1.0));
    document.cases.clear();
    assert!(result(&document).is_none());
}

#[test]
fn evaluate_compliant_covers_core_parts_and_passes() {
    let report = evaluate(&En1993Snapshot::compliant_heb240_frame());
    assert!(report.checks.len() >= 8);
    assert!(report.complies());
    let parts: Vec<_> = report.by_part().into_iter().map(|(p, _)| p).collect();
    assert!(parts.iter().any(|p| p.contains("1993-1-1")));
    assert!(parts.iter().any(|p| p.contains("1993-1-8")));
}

#[test]
fn evaluate_noncompliant_has_localized_fail_remedies() {
    let report = evaluate(&En1993Snapshot::noncompliant_overloaded_frame());
    assert!(!report.complies());
    for check in report.failing() {
        assert!(!check.title.en.is_empty());
        assert!(!check.title.de.is_empty());
        assert!(!check.explanation.en.is_empty());
        assert!(!check.explanation.de.is_empty());
        assert!(!check.remedies.is_empty());
        assert!(!check.remedies[0].action.en.is_empty());
        assert!(!check.remedies[0].action.de.is_empty());
    }
    assert!(report.checks.iter().any(|c| c.status == CheckStatus::Fail && c.id.contains("6.3.1")));
}
