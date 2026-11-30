use crate::snapshot::*;
use semio_framework_test_fixtures::manifest_dir;

#[semio_framework_async_macros::async_test]
async fn document_dsl_round_trips_the_reference_fixture() {
    semio_os_store_test_support::assert_dsl_round_trip(&semio_s_artifact_norm_vdi3805_model::reference_fixture());
}

#[semio_framework_async_macros::async_test]
async fn bundled_example_fixture_parses_and_round_trips() {
    let document = parse_dsl(REFERENCE_EXAMPLE_TEXT).expect("parse bundled example");
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

#[semio_framework_async_macros::async_test]
async fn regenerate_example_dsl_assets_when_env_set() {
    if std::env::var_os("SEMIO_VDI_REGEN").is_none() {
        return;
    }
    use crate::snapshot::encode_vdi3805_dsl;
    use semio_s_artifact_norm_vdi3805_model::{conforming_valve_dataset, nonconforming_valve_dataset};
    let root = manifest_dir!();
    let assets = root.join("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets");
    let demo = assets.join("🎬️demo/🗣️.dsl.semio");
    let non = assets.join("🌶️nonconforming/🗣️.dsl.semio");
    std::fs::write(&demo, encode_vdi3805_dsl(&conforming_valve_dataset())).expect("write demo dsl");
    std::fs::write(&non, encode_vdi3805_dsl(&nonconforming_valve_dataset())).expect("write nonconforming dsl");
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, nonconforming_blatt_dataset, ASSESSED_BLATT_SHEETS};
    for sheet in ASSESSED_BLATT_SHEETS {
        if *sheet == 2 {
            continue;
        }
        let ok_dir = assets.join(format!("blatt-{sheet}"));
        let bad_dir = assets.join(format!("blatt-{sheet}-fail"));
        std::fs::create_dir_all(&ok_dir).ok();
        std::fs::create_dir_all(&bad_dir).ok();
        std::fs::write(ok_dir.join("🗣️.dsl.semio"), encode_vdi3805_dsl(&conforming_blatt_dataset(*sheet))).expect("write ok blatt");
        std::fs::write(bad_dir.join("🗣️.dsl.semio"), encode_vdi3805_dsl(&nonconforming_blatt_dataset(*sheet))).expect("write bad blatt");
    }
}

#[semio_framework_async_macros::async_test]
async fn regenerate_mutation_fixtures_when_env_set() {
    if std::env::var_os("SEMIO_VDI_REGEN_FIXTURES").is_none() {
        return;
    }
    use semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff;
    use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
    use semio_s_artifact_norm_vdi3805_mutations::Vdi3805Mutation;
    use protocol::ColdMutation;
    let root = manifest_dir!();
    let fixtures = root.join("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧫️fixtures/🧬️mutations");
    let mut regenerated = 0usize;
    for kind_dir in std::fs::read_dir(&fixtures).expect("mutations fixtures") {
        let kind_dir = kind_dir.expect("kind entry").path();
        if !kind_dir.is_dir() {
            continue;
        }
        for case_dir in std::fs::read_dir(&kind_dir).expect("case dirs") {
            let case_dir = case_dir.expect("case entry").path();
            if !case_dir.is_dir() {
                continue;
            }
            let before_path = case_dir.join("🔣️.before.json");
            let after_path = case_dir.join("🔣️.after.json");
            let mutation_path = case_dir.join("🔣️.mutation.json");
            let diff_path = case_dir.join("🔣️.diff.json");
            if !before_path.is_file() || !mutation_path.is_file() {
                continue;
            }
            let before_text = std::fs::read_to_string(&before_path).expect("read before");
            let mut before: Vdi3805Snapshot = serde_json::from_str(&before_text).unwrap_or_else(|e| panic!("decode before {}: {e}", before_path.display()));
            let before_canon = serde_json::to_string_pretty(&before).expect("encode before") + "\n";
            std::fs::write(&before_path, &before_canon).expect("write before");
            before = serde_json::from_str(&before_canon).expect("redecode before");

            let mutation_text = std::fs::read_to_string(&mutation_path).expect("read mutation");
            let mutation: Vdi3805Mutation = serde_json::from_str(&mutation_text).unwrap_or_else(|e| panic!("decode mutation {}: {e}", mutation_path.display()));
            let mutation_canon = serde_json::to_string_pretty(&mutation).expect("encode mutation") + "\n";
            std::fs::write(&mutation_path, &mutation_canon).expect("write mutation");

            let raised = <Vdi3805Mutation as ColdMutation<Vdi3805Snapshot>>::diff(&mutation, &before);
            let diff = raised.diff().clone();
            let after = protocol::apply_diff_cold(&diff, &before).unwrap_or_else(|e| panic!("apply {}: {e}", case_dir.display()));
            let diff_canon = serde_json::to_string_pretty(&diff).expect("encode diff") + "\n";
            let after_canon = serde_json::to_string_pretty(&after).expect("encode after") + "\n";
            std::fs::write(&diff_path, &diff_canon).expect("write diff");
            std::fs::write(&after_path, &after_canon).expect("write after");
            regenerated += 1;
        }
    }
    assert!(regenerated > 0, "expected to regenerate at least one fixture");
}

#[test]
fn part22_native_records_are_preserved_when_editing_catalogue_titles() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_blatt_dataset, sync_titles_into_records};

    let mut document = conforming_blatt_dataset(22);
    let product = &mut document.catalog.products[0];
    let original = product.records.clone();
    product.title = bilingual("Katalogtitel", "Catalogue title");
    sync_titles_into_records(product);
    assert_eq!(product.records, original);

    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 22 records");
    let product = &restored.products[0];
    assert_eq!(product.records, original);
    assert_eq!(product.configuration.id, "cfg.HP-12");
    assert!(product.configuration.geometry_ref.is_none());
}
