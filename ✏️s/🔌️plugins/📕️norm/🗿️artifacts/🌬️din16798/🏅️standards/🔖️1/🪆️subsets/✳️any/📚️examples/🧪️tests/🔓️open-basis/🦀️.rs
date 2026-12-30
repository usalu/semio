//! 🔓️ A compliant example has no failing row and no input error, explains every open row, and passes at least once as soon as every norm value cited by one compared row is confirmed.

use semio_s_artifact_norm_din16798_inferences::evaluate;
use semio_s_artifact_norm_din16798_io::text::snapshot::decode_din16798_dsl;
use semio_s_plugin_norm_compliance::{ndp_is_verified_for, CheckStatus};

#[test]
fn compliant_examples_are_open_only_for_a_named_value_or_reason() {
    for (name, text) in [("compliant-office", crate::compliant_office::PRIMARY_TEXT), ("residential-method3", crate::residential_method3::PRIMARY_TEXT)] {
        let report = evaluate(&decode_din16798_dsl(text).unwrap_or_else(|error| panic!("{name}: {error}")));
        assert_eq!(report.summary.fail, 0, "{name}: {:?}", report.failing().map(|row| row.id.clone()).collect::<Vec<_>>());
        assert!(!report.checks.iter().any(|row| row.id.starts_with("din16798.integrity.")), "{name} has an input error");
        for row in report.checks.iter().filter(|row| row.status == CheckStatus::UnverifiedBasis) {
            let open: Vec<_> = row.ndps().iter().filter(|id| !ndp_is_verified_for(id, row.annex)).collect();
            for (text, title) in [(&row.explanation.en, &row.title.en), (&row.explanation.de, &row.title.de)] {
                assert!(open.iter().all(|id| text.contains(id.as_str())), "{name}: {} does not name {open:?}", row.id);
                assert!(!text.trim().is_empty() && text != title, "{name}: {} is open without a reason", row.id);
            }
        }
        for row in report.checks.iter().filter(|row| row.status == CheckStatus::Warning) {
            assert!(!row.explanation.en.trim().is_empty() && !row.explanation.de.trim().is_empty() && !row.remedies.is_empty(), "{name}: {} warns without a reason and a remedy", row.id);
        }
        let compared: Vec<_> = report.checks.iter().filter(|row| row.rated_utilisation().is_some()).collect();
        assert!(compared.len() >= 10, "{name} compares only {} rows", compared.len());
        for row in compared {
            assert!(!row.ndps().is_empty(), "{name}: {} cites no registry row", row.id);
        }
        let confirmed = report.checks.iter().any(|row| row.rated_utilisation().is_some() && !row.ndps().is_empty() && !row.unverified_basis());
        assert!(!confirmed || report.summary.pass > 0, "{name} compares against confirmed values only and passes nowhere");
    }
}
