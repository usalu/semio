//! 🏛️ The bundled ANSI/ASHRAE 140 §5.2 catalogue against this subset's committed data: the laws that keep the committed
//! case fixtures and example DSL assets equal to what `crate::bestest` builds today. The annual EnergyPlus comparison
//! lives with the production weather reader, in the `bestest-energyplus` test of the EPW extension.

use crate::bestest::{model, model_json, CASES};
use crate::model::Model;
use semio_framework_test_fixtures::fixture_path;

//#region 🧫️Fixtures
/// 📁️ The committed fixture tree, resolved from the crate manifest rather than the process
/// working directory so it holds under `cargo test` from anywhere.
fn subset_root() -> std::path::PathBuf {
    fixture_path!("../../..")
}

fn fixture_path(case: &str) -> std::path::PathBuf {
    subset_root().join("🧪️tests").join("🧫️fixtures").join(format!("🏛️bestest-{case}")).join("🔋️model.json")
}

fn example_asset_path(directory: &str) -> std::path::PathBuf {
    subset_root().join("🖼️assets").join(directory).join("🗣️.dsl.semio")
}

fn example_dsl(case: &str) -> String {
    let built = model(case).unwrap_or_else(|| panic!("case {case} must build"));
    let snapshot = crate::snapshot::energy_snapshot_with_state(crate::snapshot::ENERGY_MODEL_DOCUMENT_SCHEMA, &built, None);
    <crate::snapshot::EnergyModelSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot)
}

/// 🧫️ THE generator. Deliberately inert unless `SEMIO_ENERGY_BESTEST_REGENERATE` is set, so a
/// normal `cargo test` can never make the assertion below pass by rewriting what it checks.
#[test]
fn regenerate_bestest_fixtures() {
    if std::env::var_os("SEMIO_ENERGY_BESTEST_REGENERATE").is_none() {
        return;
    }
    for case in CASES {
        let path = fixture_path(case);
        std::fs::create_dir_all(path.parent().expect("fixture directory")).expect("fixture directory is writable");
        std::fs::write(&path, model_json(case).expect("case serializes")).expect("fixture is writable");
        let asset = example_asset_path(&format!("🏛️bestest-{case}"));
        std::fs::create_dir_all(asset.parent().expect("asset directory")).expect("asset directory is writable");
        std::fs::write(&asset, example_dsl(case)).expect("asset is writable");
    }
    std::fs::write(example_asset_path("🎬️demo"), example_dsl("600")).expect("demo asset is writable");
}

/// 🧫️ Every case's committed fixture must be byte-identical to what the builder produces today.
#[test]
fn committed_bestest_fixtures_match_the_builders() {
    for case in CASES {
        let path = fixture_path(case);
        let committed = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("committed fixture {} is missing: {error}", path.display()));
        let built = model_json(case).expect("case serializes");
        assert_eq!(committed, built, "committed fixture for case {case} is stale — rerun with SEMIO_ENERGY_BESTEST_REGENERATE=1");
    }
}

/// 🧫️ And every committed fixture must decode back into exactly the model it was made from.
#[test]
fn committed_bestest_fixtures_decode_back_into_their_models() {
    for case in CASES {
        let committed = std::fs::read_to_string(fixture_path(case)).expect("committed fixture is present");
        let decoded: Model = semio_framework_pack_json::from_json_str(&committed, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("committed fixture for case {case} does not decode: {error}"));
        assert_eq!(decoded, model(case).expect("case builds"), "committed fixture for case {case} decodes into a different model");
    }
}

/// 🧫️ Each example's committed DSL asset must carry the same case model, through this subset's
/// own text codec rather than through the fixture JSON.
#[test]
fn committed_example_assets_match_the_builders() {
    for case in CASES {
        let path = example_asset_path(&format!("🏛️bestest-{case}"));
        let committed = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("committed asset {} is missing: {error}", path.display()));
        assert_eq!(committed, example_dsl(case), "committed asset for case {case} is stale — rerun with SEMIO_ENERGY_BESTEST_REGENERATE=1");
    }
    assert_eq!(std::fs::read_to_string(example_asset_path("🎬️demo")).expect("demo asset is present"), example_dsl("600"));
}
//#endregion 🧫️Fixtures
