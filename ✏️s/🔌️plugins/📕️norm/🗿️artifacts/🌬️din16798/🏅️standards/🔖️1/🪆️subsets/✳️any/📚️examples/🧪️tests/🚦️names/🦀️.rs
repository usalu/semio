//! 🚦️ Every example document keeps the promise of its name.

use semio_s_artifact_norm_din16798_inferences::evaluate;
use semio_s_artifact_norm_din16798_io::text::snapshot::decode_din16798_dsl;

/// 🏷️ Whether the name promises a document without a failing row; `None` where it promises nothing.
fn promises_compliance(id: &str) -> Option<bool> {
    if id.starts_with("noncompliant") || id.ends_with("-fail") {
        Some(false)
    } else if id.starts_with("compliant") || id.ends_with("-pass") {
        Some(true)
    } else {
        None
    }
}

#[test]
fn every_example_keeps_the_promise_of_its_name() {
    let mut kept = [false; 2];
    for (id, path) in crate::pack_twins::assets_ending("dsl.semio") {
        let Some(compliant) = promises_compliance(&id) else {
            continue;
        };
        let text = std::fs::read_to_string(&path).expect("the DSL asset is utf-8 text");
        let report = evaluate(&decode_din16798_dsl(&text).unwrap_or_else(|error| panic!("{id}: {error}")));
        let failing: Vec<_> = report.failing().map(|check| check.id.clone()).collect();
        assert_eq!(failing.is_empty(), compliant, "{id}: failing rows {failing:?}");
        kept[usize::from(compliant)] = true;
    }
    assert_eq!(kept, [true; 2], "one example per promise is expected");
}
