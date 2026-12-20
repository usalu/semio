use super::{Evidence, locked_manifest, plain_foreign};
use std::path::Path;

const SOURCE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const UNIT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const OTHER: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

#[test]
fn retry_requires_matching_tree_status_and_unambiguous_owned_evidence() {
    for row in include_str!("settlement.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, observed, settled, classified, pure, cancelled, sequence, source, allowed] = fields.as_slice() else {
            panic!("{row}");
        };
        let exact = format!("compiler broker refused: [admission-tempfail] owned-growth 2 {SOURCE} {UNIT} waited 120 s");
        let mut evidence = Evidence::default();
        match *observed {
            "exact" => evidence.observe(&exact, true),
            "repeated" => {
                evidence.observe(&exact, true);
                evidence.observe(&exact, true);
            }
            "different" => {
                evidence.observe(&exact, true);
                evidence.observe(&format!("[admission-tempfail] owned-growth 2 {SOURCE} {OTHER} waited 120 s"), true);
            }
            "ordinary" => evidence.observe("[admission-tempfail] waited 120 s", true),
            "mixed" => {
                evidence.observe(&exact, true);
                evidence.observe("[parent-memory] refused", true);
            }
            "malformed" => evidence.observe("[admission-tempfail] owned-growth 2 bad-input", true),
            "none" => {}
            _ => panic!("{name}"),
        }
        let result = evidence.confirmed(settled.parse().unwrap(), classified.parse().unwrap(), *pure == "yes", *cancelled == "yes", sequence.parse().unwrap(), if *source == "same" { SOURCE } else { OTHER });
        assert_eq!(result, (*allowed == "yes").then_some(UNIT), "{name}");
    }
}

#[test]
fn manifest_is_locked_and_unambiguous_before_the_operand_boundary() {
    let cwd = Path::new("held");
    for row in include_str!("manifests.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, arguments, manifest] = fields.as_slice() else {
            panic!("{row}");
        };
        let actual = locked_manifest(cwd, arguments.split(' '));
        let expected = (*manifest != "-").then(|| cwd.join(manifest));
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn unrelated_plain_errors_cannot_be_owned_retry_evidence() {
    assert!(plain_foreign("  error: expected an expression"));
    assert!(plain_foreign("error: no matching package"));
    assert!(!plain_foreign("error: could not compile test-pkg (lib)"));
    assert!(!plain_foreign("error: [admission-tempfail] owned-growth 2 digest digest waited 120 s"));
}
