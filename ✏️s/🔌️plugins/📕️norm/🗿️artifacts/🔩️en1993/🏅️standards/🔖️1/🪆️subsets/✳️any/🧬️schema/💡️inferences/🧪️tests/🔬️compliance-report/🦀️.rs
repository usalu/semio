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
fn a_forgotten_load_of_a_design_case_stays_open_and_a_proven_failure_still_fails() {
    use semio_s_artifact_norm_en1993_checks::case_catalogue::En1993Cases;
    use semio_s_plugin_norm_compliance::{AnnexChoice, design_case};

    let statuses = |id: &str, set: &[(&str, f64)]| {
        let entry = design_case::entry::<En1993Cases>(id).unwrap();
        let mut row = design_case::CaseRow::from(&design_case::seed::<En1993Cases>(&entry, "authored"));
        for (key, value) in set {
            row.numbers.iter_mut().find(|number| number.id == *key).unwrap().value = *value;
        }
        let mut document = En1993Snapshot::example(AnnexChoice::En);
        document.cases.push(row);
        evaluate(&document).checks.into_iter().filter(|check| check.subject.path == "cases[id=authored]").map(|check| (check.status, check.remedies.into_iter().map(|r| r.target.path).collect::<Vec<_>>())).collect::<Vec<_>>()
    };
    let open = statuses("C93-01", &[("p_plate", 0.0)]);
    assert!(!open.is_empty());
    assert!(open.iter().all(|(status, paths)| *status == CheckStatus::UnverifiedBasis && paths.iter().any(|path| path == "cases[id=authored].numbers[id=p_plate].value")), "{open:?}");
    let failed = statuses("C93-03", &[("delta_tau", 0.0), ("delta_sigma", 200.0), ("delta_sigma_c", 71.0)]);
    assert!(failed.iter().any(|(status, _)| *status == CheckStatus::Fail), "{failed:?}");
}

#[test]
fn evaluate_compliant_covers_core_parts_and_passes() {
    let report = evaluate(&En1993Snapshot::compliant_heb240_frame());
    assert!(report.checks.len() >= 8);
    assert!(report.failing().next().is_none());
    assert!(!report.complies(), "open norm values block a compliant verdict");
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
