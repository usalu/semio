//! 🏷️ The verdict of every example agrees with the name it carries.

use pack::snapshot::ArtifactDsl;
use semio_s_artifact_norm_din18599_checks::evaluate_document;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_ui_locale::{Locale, Terminology};

/// 🏷️ An example that calls itself compliant has no failing row, one that calls itself non-compliant has at least one.
#[test]
fn every_example_keeps_the_promise_of_its_name() {
    let mut kept = 0;
    for (id, label, text) in [
        (crate::demo::ID, crate::demo::label(), crate::demo::PRIMARY_TEXT),
        (crate::compliant_detached::ID, crate::compliant_detached::label(), crate::compliant_detached::PRIMARY_TEXT),
        (crate::noncompliant_detached::ID, crate::noncompliant_detached::label(), crate::noncompliant_detached::PRIMARY_TEXT),
        (crate::compliant_two_zone::ID, crate::compliant_two_zone::label(), crate::compliant_two_zone::PRIMARY_TEXT),
        (crate::cooled_office::ID, crate::cooled_office::label(), crate::cooled_office::PRIMARY_TEXT),
    ] {
        let label = label.resolve(Terminology::Native, Locale::En).to_lowercase();
        if !label.contains("compliant") {
            continue;
        }
        let report = evaluate_document(&<Din18599Snapshot as ArtifactDsl>::parse_dsl(text).unwrap());
        assert_eq!(report.failing().next().is_some(), label.contains("non-compliant"), "{id}: {:?}", report.failing().map(|check| &check.id).collect::<Vec<_>>());
        kept += 1;
    }
    assert_eq!(kept, 4);
}
