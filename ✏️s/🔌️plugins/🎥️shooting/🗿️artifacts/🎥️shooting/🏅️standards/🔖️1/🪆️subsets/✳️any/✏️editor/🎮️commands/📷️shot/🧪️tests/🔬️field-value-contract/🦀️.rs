use semio_framework_pack_json::json;
use semio_framework_pack_json::Value;
use semio_framework_test_fixtures::fixture_text;
#[allow(unused_imports)]
use crate::{editor::shooting::config::ShootingConfig, editor::shooting::config::ShootingConfigMutation};
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
#[allow(unused_imports)]
use crate::mutations::change_shot_format::ChangeShotFormat;
#[allow(unused_imports)]
use crate::mutations::change_shot_height::ChangeShotHeight;
#[allow(unused_imports)]
use crate::mutations::change_shot_shape::ChangeShotShape;
#[allow(unused_imports)]
use crate::mutations::change_shot_width::ChangeShotWidth;
#[allow(unused_imports)]
use crate::mutations::create_shot::CreateShot;
#[allow(unused_imports)]
use crate::mutations::rename_shot::RenameShot;
#[allow(unused_imports)]
use crate::mutations::set_active_shot::SetActiveShot as SetActiveShotMutation;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use crate::ShootingShot;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::shooting::commands::shot::{shot_mutation_for_field};
use crate::editor::shooting::commands::shot::*;
use semio_plugin::ArtifactEditor;

#[test]
fn shooting_shot_field_values_match_the_json_oracle() {
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json")).expect("neutral input vectors");
    let base = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let id = base.shots[0].id.clone();
    for vector in vectors["cases"].as_array().expect("cases") {
        let field = vector["field"].as_str().expect("field");
        let value = Value::String(vector["value"].as_str().expect("input string").into());
        let mutation = shot_mutation_for_field(id.clone(), field, &value);
        if vector["expected"].is_null() {
            assert!(mutation.is_none(), "invalid dimension must reject without truncation");
        } else {
            let (next, _) = store::apply_mutation(&base, &mutation.expect("valid input")).expect("apply shot field");
            let json: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&next)).expect("independent snapshot oracle");
            assert_eq!(json["shots"][0][field], vector["expected"]);
        }
    }
}

#[test]
fn shooting_camera_near_zero_round_trips_through_the_actor() {
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📷️shot/🧪️tests/🧫️fixtures/camera-coordinate-edits.json")).expect("neutral camera edits");
    for vector in vectors.as_array().expect("camera cases") {
        let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
        snapshot.shots[0].camera_id = None;
        let mut config = ShootingConfig::default();
        config.camera.position[0] = vector["stored"].as_f64().expect("initial position");
        let history = semio_plugin::HistoryView::empty();
        let cfg = ConfigView { snapshot: &config, window: None };
        let payload = patch_shots::PatchShots {
            shot_ids: vec![snapshot.shots[0].id.clone()],
            field: "eyeX".into(),
            value: vector["input"].as_str().expect("entered value").into(),
        };
        let emit = patch_shots::handle(&payload, &ArtifactView::new(&snapshot, &history), &cfg, &mut ShootingDispatchCtx::default()).expect("valid camera edit");
        assert_eq!(emit.artifact_mutations.len(), vector["mutations"].as_u64().expect("mutation count") as usize);
        for mutation in &emit.artifact_mutations {
            snapshot = store::apply_mutation(&snapshot, mutation).expect("apply camera edit").0;
        }
        let camera = crate::shooting_resolve_shot_camera(&snapshot, &snapshot.shots[0], &config.camera);
        assert_eq!(camera.position[0], vector["expected"].as_f64().expect("persisted position"));
    }
}

#[test]
fn shooting_drawing_values_are_applied_or_refused_with_a_localized_notice() {
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json")).expect("neutral input vectors");
    let snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let config = ShootingConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let notice = &vectors["invalidNotice"];
    let code = notice["code"].as_str().expect("notice code");
    for vector in vectors["drawingCases"].as_array().expect("drawing cases") {
        let field = vector["field"].as_str().expect("field");
        let value = vector["value"].as_str().expect("input string");
        let payload = patch_shots::PatchShots { shot_ids: vec![snapshot.shots[0].id.clone()], field: field.into(), value: value.into() };
        let result = patch_shots::handle(&payload, &doc, &cfg, &mut ShootingDispatchCtx::default());
        if vector["accepted"].as_bool().expect("verdict") {
            let emit = result.expect("valid drawing value");
            assert!(matches!(emit.artifact_mutations.as_slice(), [ShootingMutation::SetShotDrawing(_)]), "{field}={value}");
        } else {
            let fault = result.err().expect("invalid drawing value is refused");
            assert_eq!(fault.code.0, code, "{field}={value}");
            assert_eq!(fault.param("value"), Some(value));
        }
    }
    let (_, label) = crate::editor::shooting::ShootingPlayApp::fault_notices().iter().find(|(known, _)| *known == code).expect("declared notice");
    for (locale, key) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, locale), notice[key].as_str().expect("notice text"));
    }
}

#[test]
fn shooting_layer_mappings_are_added_edited_and_removed_as_the_json_oracle_lists() {
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json")).expect("neutral input vectors");
    for vector in vectors["layerMappingKeys"].as_array().expect("keys") {
        let mapping = crate::ShootingLayerMapping::new(vector["source"].as_str().expect("source"));
        assert_eq!(mapping.key(), vector["key"].as_str().expect("key"));
    }
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let history = semio_plugin::HistoryView::empty();
    let config = ShootingConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    for vector in vectors["layerMappingCases"].as_array().expect("mapping cases") {
        let field = vector["field"].as_str().expect("field");
        let value = vector["value"].as_str().expect("input string");
        let payload = patch_shots::PatchShots { shot_ids: vec![snapshot.shots[0].id.clone()], field: field.into(), value: value.into() };
        let result = patch_shots::handle(&payload, &ArtifactView::new(&snapshot, &history), &cfg, &mut ShootingDispatchCtx::default());
        if !vector["accepted"].as_bool().expect("verdict") {
            assert_eq!(result.err().expect("refused mapping edit").code.0, "shooting.shot.value-invalid", "{field}={value}");
            continue;
        }
        let emit = result.expect("accepted mapping edit");
        for mutation in &emit.artifact_mutations {
            snapshot = store::apply_mutation(&snapshot, mutation).expect("apply mapping edit").0;
        }
        let json: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).expect("independent snapshot oracle");
        assert_eq!(json["shots"][0]["drawing"]["layerMappings"], vector["expected"], "{field}={value}");
    }
}

#[test]
fn shooting_sheet_sizes_and_shown_numbers_match_the_json_oracle() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧫️shot-commands/🔣️.json")).expect("neutral shot command cases");
    let number = |value: &serde_json::Value| u32::try_from(value.as_u64().expect("number")).expect("pixels");
    let base = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot().shots[0].clone();
    for row in cases["sheetSizes"]["choose"].as_array().expect("choices") {
        let shot = ShootingShot { resolution: row["resolution"].as_f64(), ..base.clone() };
        let sheet = row["sheet"].as_str().expect("sheet");
        let mutations = sheet_mutations(&shot, "sheetSize", sheet).expect("sheet field").expect("known sheet");
        assert!(matches!(mutations.as_slice(), [ShootingMutation::ChangeShotWidth(width), ShootingMutation::ChangeShotHeight(height)] if width.new_width == number(&row["width"]) && height.new_height == number(&row["height"])), "{row}");
    }
    for row in cases["sheetSizes"]["match"].as_array().expect("matches") {
        let shot = ShootingShot { width: number(&row["width"]), height: number(&row["height"]), resolution: row["resolution"].as_f64(), ..base.clone() };
        assert_eq!(crate::editor::shooting::ui_helpers_and_io::sheet_of(&shot), row["sheet"].as_str().expect("sheet"), "{row}");
    }
    for row in cases["sheetSizes"]["refused"].as_array().expect("refusals") {
        let shot = ShootingShot { resolution: row["resolution"].as_f64(), ..base.clone() };
        assert!(sheet_mutations(&shot, "sheetSize", row["sheet"].as_str().expect("sheet")).expect("sheet field").is_err(), "{row}");
    }
    assert!(sheet_mutations(&base, "sheetSize", "custom").expect("sheet field").expect("no paper size").is_empty());
    for row in cases["shownNumbers"].as_array().expect("numbers") {
        assert_eq!(crate::editor::shooting::ui_helpers_and_io::rounded_text(row["value"].as_f64().expect("value")), row["shown"].as_str().expect("shown"));
    }
}

#[test]
fn shooting_source_controls_preserve_order_transparency_and_explicit_empty_selection() {
    let steps: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📷️shot/🧪️tests/🧫️fixtures/source-edits.json")).expect("source edit vectors");
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let seed = snapshot.assets[0].clone();
    snapshot.assets = vec![crate::ShootingAsset { id: "base".into(), ..seed.clone() }, crate::ShootingAsset { id: "other".into(), url: "/mesh/other.glb".into(), ..seed }];
    snapshot.active_asset_id = "base".into();
    let history = semio_plugin::HistoryView::empty();
    let config = ShootingConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    for step in steps.as_array().unwrap() {
        let payload = patch_shots::PatchShots {
            shot_ids: vec![snapshot.shots[0].id.clone()],
            field: step["field"].as_str().unwrap().into(),
            value: step["value"].as_str().unwrap().into(),
        };
        let result = patch_shots::handle(&payload, &ArtifactView::new(&snapshot, &history), &cfg, &mut ShootingDispatchCtx::default());
        if step["refused"].as_bool() == Some(true) {
            assert!(result.is_err(), "{}", payload.field);
            continue;
        }
        let output = result.expect("source edit accepted");
        if step["noop"].as_bool() == Some(true) {
            assert!(output.artifact_mutations.is_empty(), "{}", payload.field);
            continue;
        }
        assert_eq!(output.artifact_mutations.len(), 1);
        assert!(matches!(output.artifact_mutations[0], ShootingMutation::SetShotSources(_)));
        (snapshot, _) = store::apply_mutation(&snapshot, &output.artifact_mutations[0]).expect("apply source edit");
        let value: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).expect("independent snapshot oracle");
        assert_eq!(value["shots"][0].get("sources"), step.get("sources"), "{}", payload.field);
    }
}
