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
