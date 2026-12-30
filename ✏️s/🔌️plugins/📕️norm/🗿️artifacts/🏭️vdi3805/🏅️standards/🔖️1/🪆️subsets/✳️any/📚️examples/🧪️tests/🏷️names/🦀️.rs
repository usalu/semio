//! 🏷️ An example keeps the promise of its name: `-fail` and `nonconforming` documents have a failing check, every other document has none.

use super::pack_twins::assets_ending;
use semio_s_artifact_norm_vdi3805_inferences::evaluate;
use semio_s_artifact_norm_vdi3805_io::text::snapshot::decode_vdi3805_dsl;

#[test]
fn every_example_keeps_the_promise_of_its_name() {
    let examples = assets_ending("dsl.semio");
    assert!(!examples.is_empty());
    let broken: Vec<String> = examples
        .into_iter()
        .filter_map(|(id, path)| {
            let document = decode_vdi3805_dsl(&std::fs::read_to_string(&path).expect("the DSL asset is utf-8 text")).unwrap_or_else(|error| panic!("{id}: {error}"));
            let failing: Vec<String> = evaluate(&document).failing().map(|check| check.id.clone()).collect();
            (failing.is_empty() == (id.ends_with("-fail") || id == "nonconforming")).then(|| format!("{id}: failing {failing:?}"))
        })
        .collect();
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
