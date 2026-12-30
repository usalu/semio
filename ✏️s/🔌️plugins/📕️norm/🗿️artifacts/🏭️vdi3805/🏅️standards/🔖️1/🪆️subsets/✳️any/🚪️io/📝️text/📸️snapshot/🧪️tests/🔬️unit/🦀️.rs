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

#[test]
fn part02_technical_700_survives_title_edits_and_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_valve_dataset, sync_titles_into_records, text_in};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("part-02-record-700.json")).expect("technical fixture");
    let fields: Vec<String> = fixture["fields"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
    let mut document = conforming_valve_dataset();
    let product = &mut document.catalog.products[0];
    assert_eq!(product.sheet.0, fixture["sheet"].as_u64().unwrap() as u16);
    product.records.iter_mut().find(|r| r.family.0 == "700").unwrap().fields = fields.clone();
    product.title = bilingual("Geänderter Titel", "Changed title");
    sync_titles_into_records(product);
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 2 technical records");
    let product = &restored.products[0];
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    assert_eq!(text_in(&product.title, "de"), fixture["referenceTitle"].as_str().unwrap());
    assert_eq!(text_in(&product.title, "en"), fixture["referenceTitle"].as_str().unwrap());
    assert_eq!(product.configuration.id, "cfg.VLV-50-001");
    assert_eq!(product.configuration.geometry_ref.as_deref(), Some("geom-valve-50"));
}

#[test]
fn part29_technical_700_survives_title_edits_and_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_blatt_dataset, sync_titles_into_records, text_in};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("part-02-record-700.json")).expect("technical fixture");
    let fields: Vec<String> = fixture["part29Fields"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
    let mut document = conforming_blatt_dataset(29);
    let product = &mut document.catalog.products[0];
    product.records.iter_mut().find(|r| r.family.0 == "700").unwrap().fields = fields.clone();
    product.title = bilingual("Geänderter Titel", "Changed title");
    sync_titles_into_records(product);
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 29 technical records");
    let product = &restored.products[0];
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    assert_eq!(text_in(&product.title, "de"), product.identity.article_number);
    assert_eq!(text_in(&product.title, "en"), product.identity.article_number);
}

#[test]
fn part26_technical_700_keeps_the_cogeneration_class_on_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_blatt_dataset, sync_titles_into_records, text_in};
    let mut document = conforming_blatt_dataset(26);
    let product = &mut document.catalog.products[0];
    let record = product.records.iter().find(|record| record.family.0 == "700").unwrap();
    assert_eq!(record.fields[25], "10");
    let fields = record.fields.clone();
    product.title = bilingual("Geänderter Titel", "Changed title");
    sync_titles_into_records(product);
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 26 technical records");
    let product = &restored.products[0];
    assert_eq!(product.records.iter().find(|record| record.family.0 == "700").unwrap().fields, fields);
    assert_eq!(text_in(&product.title, "de"), product.identity.article_number);
    assert_eq!(text_in(&product.title, "en"), product.identity.article_number);
}

#[test]
fn part27_technical_700_survives_title_edits_and_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_blatt_dataset, sync_titles_into_records, text_in};
    let rows = include_str!("../../../../../🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-module-connection.tsv");
    let row = rows.lines().find(|line| line.starts_with("pipe-spacing\t")).unwrap();
    let fields: Vec<String> = row.split('\t').nth(4).unwrap().split('|').map(str::to_owned).collect();
    let mut document = conforming_blatt_dataset(27);
    let product = &mut document.catalog.products[0];
    product.records.iter_mut().find(|r| r.family.0 == "700").unwrap().fields = fields.clone();
    product.title = bilingual("Geänderter Titel", "Changed title");
    sync_titles_into_records(product);
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 27 technical records");
    let product = &restored.products[0];
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    assert_eq!(text_in(&product.title, "de"), product.identity.article_number);
    assert_eq!(text_in(&product.title, "en"), product.identity.article_number);
}

#[test]
fn part27_collector_record_preserves_retired_width() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, NativeRecord, RecordFamilyId};
    let rows = include_str!("../../../../../🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-collector.tsv");
    let row = rows.lines().find(|line| line.starts_with("retired-preserved\t")).unwrap();
    let fields: Vec<String> = row.split('\t').nth(4).unwrap().split('|').map(str::to_owned).collect();
    let mut document = conforming_blatt_dataset(27);
    document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId("710.31".into()), fields: fields.clone(), extensions: Default::default() });
    document.catalog.file.record_count += 1;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 27 collector");
    assert_eq!(restored.products[0].records.iter().find(|record| record.family.0 == "710.31").unwrap().fields, fields);
    assert_eq!(serialize_native_text(&restored), native);
}

#[test]
fn part27_headpiece_record_survives_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, NativeRecord, RecordFamilyId};
    let rows = include_str!("../../../../../🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-headpiece.tsv");
    let row = rows.lines().find(|line| line.starts_with("end-max-index\t")).unwrap();
    let fields: Vec<String> = row.split('\t').nth(4).unwrap().split('|').map(str::to_owned).collect();
    let mut document = conforming_blatt_dataset(27);
    document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId("710.32".into()), fields: fields.clone(), extensions: Default::default() });
    document.catalog.file.record_count += 1;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 27 headpiece");
    assert_eq!(restored.products[0].records.iter().find(|record| record.family.0 == "710.32").unwrap().fields, fields);
    assert_eq!(serialize_native_text(&restored), native);
}

#[test]
fn part21_technical_records_survive_title_edits_and_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_blatt_dataset, sync_titles_into_records, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(21);
    let product = &mut document.catalog.products[0];
    let mut fields = vec![String::new(); 50];
    for (index, value) in [(0, "700"), (1, "123"), (10, "2"), (17, "2"), (27, "5"), (48, "0.25"), (49, "1")] { fields[index] = value.into(); }
    product.records.iter_mut().find(|r| r.family.0 == "700").unwrap().fields = fields.clone();
    let wall = vec!["200".into(), "5".into()];
    product.records.push(NativeRecord { family: RecordFamilyId("200".into()), fields: wall.clone(), extensions: Default::default() });
    product.title = bilingual("Geänderter Titel", "Changed title");
    sync_titles_into_records(product);
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    document.catalog.file.record_count += 1;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 21 technical records");
    let product = &restored.products[0];
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, fields);
    assert_eq!(product.records.iter().find(|r| r.family.0 == "200").unwrap().fields, wall);
    assert_eq!(serialize_native_text(&restored), native);
}

#[test]
fn part4_hybrid_record_survives_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(4);
    let fields = ["710.11", "2147483647", "3", "7", "2", "1"].map(str::to_owned).to_vec();
    document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId("710.11".into()), fields: fields.clone(), extensions: Default::default() });
    document.catalog.file.record_count += 1;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 4 hybrid record");
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.11").unwrap().fields, fields);
    assert_eq!(serialize_native_text(&restored), native);
}

#[test]
fn part4_shaft_and_lifting_records_survive_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(4);
    let mut shaft = vec![String::new(); 21];
    for (i, value) in [(0, "710.04"), (1, "123"), (4, "99"), (5, "Steel"), (15, "50"), (19, "1"), (20, "35")] { shaft[i] = value.into(); }
    let mut lifting = vec![String::new(); 30];
    for (i, value) in [(0, "710.01"), (1, "4"), (3, "100"), (6, "S9"), (28, "80"), (29, "60")] { lifting[i] = value.into(); }
    for fields in [&shaft, &lifting] { document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId(fields[0].clone()), fields: fields.to_vec(), extensions: Default::default() }); }
    document.catalog.file.record_count += 2;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 4 records");
    for fields in [&shaft, &lifting] { assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == fields[0]).unwrap().fields, *fields); }
    assert_eq!(serialize_native_text(&restored), native);
}

#[test]
fn part4_pump_cover_survives_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(4);
    let fields = ["710.41", "1", "7", "4", "Tile", "99", "Brass", "2", "3", "12.5"].map(str::to_owned).to_vec();
    document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId("710.41".into()), fields: fields.clone(), extensions: Default::default() });
    document.catalog.file.record_count += 1;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 4 pump cover");
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.41").unwrap().fields, fields);
    assert_eq!(serialize_native_text(&restored), native);
}

#[test]
fn part18_native_records_survive_title_edits_and_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_blatt_dataset, sync_titles_into_records, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(18);
    let product = &mut document.catalog.products[0];
    let mut basic = vec![String::new(); 19];
    for (index, value) in [(0, "700"), (1, "42"), (15, "2"), (16, "1"), (17, "0"), (18, "1")] { basic[index] = value.into(); }
    product.records.iter_mut().find(|r| r.family.0 == "700").unwrap().fields = basic.clone();
    let direction = ["710.52", "7", "3", "2"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("710.52".into()), fields: direction.clone(), extensions: Default::default() });
    let spacing = ["710.02", "1", "", "", "", "0.85", "42", "1", "0"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("710.02".into()), fields: spacing.clone(), extensions: Default::default() });
    let fitting = ["710.12", "1", "42", "NIPP", "2999", "DN", "25"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("710.12".into()), fields: fitting.clone(), extensions: Default::default() });
    let material = ["710.51", "1", "10", "20", "0.25", "42", "30", "0.1", "1", "1"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("710.51".into()), fields: material.clone(), extensions: Default::default() });
    let floor = ["710.82", "1", "", "999", "0.12", "10", "Cork"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("710.82".into()), fields: floor.clone(), extensions: Default::default() });
    let mut performance = vec![String::new(); 23];
    for (index, value) in [(0, "710.21"), (1, "1"), (21, "42"), (22, "43")] { performance[index] = value.into(); }
    product.records.push(NativeRecord { family: RecordFamilyId("710.21".into()), fields: performance.clone(), extensions: Default::default() });
    let mut wall_mat = vec![String::new(); 13];
    for (index, value) in [(0, "710.09"), (1, "99999"), (10, "25"), (11, "0"), (12, "1")] { wall_mat[index] = value.into(); }
    product.records.push(NativeRecord { family: RecordFamilyId("710.09".into()), fields: wall_mat.clone(), extensions: Default::default() });
    let mode = ["400", "2"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("400".into()), fields: mode.clone(), extensions: Default::default() });
    let mut register = vec![String::new(); 18];
    for (index, value) in [(0, "710.07"), (1, "1"), (13, "0.85"), (16, "0"), (17, "42")] { register[index] = value.into(); }
    product.records.push(NativeRecord { family: RecordFamilyId("710.07".into()), fields: register.clone(), extensions: Default::default() });
    let tga = ["800", "example"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("800".into()), fields: tga.clone(), extensions: Default::default() });
    product.title = bilingual("Geänderter Titel", "Changed title");
    sync_titles_into_records(product);
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, basic);
    document.catalog.file.record_count += 10;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 18 records");
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "700").unwrap().fields, basic);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.52").unwrap().fields, direction);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.02").unwrap().fields, spacing);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.12").unwrap().fields, fitting);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.51").unwrap().fields, material);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.82").unwrap().fields, floor);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.21").unwrap().fields, performance);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.09").unwrap().fields, wall_mat);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "400").unwrap().fields, mode);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.07").unwrap().fields, register);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "800").unwrap().fields, tga);
    assert_eq!(serialize_native_text(&restored), native);
}

#[test]
fn part20_technical_records_survive_title_edits_and_native_round_trip() {
    use semio_s_artifact_norm_vdi3805_model::{bilingual, conforming_blatt_dataset, sync_titles_into_records, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(20);
    let product = &mut document.catalog.products[0];
    let basic = ["700", "42", "technical"].map(str::to_owned).to_vec();
    product.records.iter_mut().find(|r| r.family.0 == "700").unwrap().fields = basic.clone();
    let insulation = ["710.15", "4", "99", "Custom", "foam", "20", "0.03", "", "", "1"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("710.15".into()), fields: insulation.clone(), extensions: Default::default() });
    let heater = ["710.04", "5", "25", "2", "30", "", "25", "2.5", "3", "50", "3/N/PE400V", "1", "3"].map(str::to_owned).to_vec();
    product.records.push(NativeRecord { family: RecordFamilyId("710.04".into()), fields: heater.clone(), extensions: Default::default() });
    let installation = ["300", "4"].map(str::to_owned).to_vec();
    let construction = ["400", "3"].map(str::to_owned).to_vec();
    let connection = ["970.01", "opaque"].map(str::to_owned).to_vec();
    for fields in [&installation, &construction, &connection] { product.records.push(NativeRecord { family: RecordFamilyId(fields[0].clone()), fields: fields.to_vec(), extensions: Default::default() }); }
    product.title = bilingual("Geänderter Titel", "Changed title");
    sync_titles_into_records(product);
    assert_eq!(product.records.iter().find(|r| r.family.0 == "700").unwrap().fields, basic);
    document.catalog.file.record_count += 5;
    let native = serialize_native_text(&document.catalog);
    let restored = parse_native_text(&native, document.limits).expect("read Part 20 records");
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "700").unwrap().fields, basic);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.15").unwrap().fields, insulation);
    assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == "710.04").unwrap().fields, heater);
    for fields in [&installation, &construction, &connection] { assert_eq!(restored.products[0].records.iter().find(|r| r.family.0 == fields[0]).unwrap().fields, *fields); }
    assert_eq!(serialize_native_text(&restored), native);
}

#[semio_framework_async_macros::async_test]
async fn native_text_checks_every_field_byte_limit() {
    use semio_s_artifact_norm_vdi3805_model::SecurityLimits;
    use semio_s_plugin_norm_compliance::NormError;
    let corpus: serde_json::Value = serde_json::from_str(include_str!("native-field-length.json")).expect("field limits corpus");
    let max_field_length = corpus["maxBytes"].as_u64().expect("byte length") as usize;
    for case in corpus["cases"].as_array().expect("cases") {
        let limits = SecurityLimits { max_field_length, ..SecurityLimits::default() };
        let text = case["text"].as_str().expect("native text");
        let result = parse_native_text(text, limits);
        if case["accept"].as_bool().expect("expected outcome") {
            assert!(result.is_ok(), "{}", case["id"]);
        } else {
            assert!(matches!(result, Err(NormError::InvalidValue { field, .. }) if field == "field_length"), "{}", case["id"]);
        }
    }
}

#[test]
fn an_import_with_an_unaddressable_geometry_or_curve_id_is_refused_in_both_languages() {
    use crate::snapshot::{decode_vdi3805_dsl, decode_vdi3805_snapshot_json, encode_vdi3805_dsl, encode_vdi3805_snapshot_json};
    for key in ["", "g.1", "g]1", "g=1"] {
        let mut document = semio_s_artifact_norm_vdi3805_model::reference_fixture();
        let mut geometry = document.geometry.get("geom-valve-50").expect("geometry").clone();
        geometry.id = key.into();
        document.geometry.cold_insert(key.into(), geometry);
        for refusal in [decode_vdi3805_snapshot_json(&encode_vdi3805_snapshot_json(&document)), decode_vdi3805_dsl(&encode_vdi3805_dsl(&document))] {
            let refusal = refusal.expect_err("refused");
            assert!(refusal.contains("must not") && refusal.contains("darf nicht"), "{key:?}: {refusal}");
        }
    }
}
