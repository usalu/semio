use crate::editor::forms::support::FORMS_PLAY_WINDOW_TRY;
use crate::FormQuestion;
use semio_framework_pack_json::Object;
use semio_plugin::SurfaceKind;
use crate::editor::forms::modes::blueprint::windows::try_wizard::{render_try_question};
use crate::editor::forms::modes::blueprint::windows::try_wizard::*;
use crate::editor::forms::unit_tests::context::{building_component_contributions, building_component_question, forms_app, render as render_body};
use crate::editor::forms::FORMS_PLAY_BODY_TRY as BODY_TRY;

#[semio_framework_async_macros::async_test]
async fn renders_try_wizard() {
    let mut app = forms_app().await;
    crate::editor::forms::unit_tests::context::dispatch(&mut app, crate::editor::forms::FormsCommand::SetActiveExample(crate::editor::forms::commands::set_active_example::SetActiveExample { example_id: "default".into() })).await;
    let json = render_body(&mut app, BODY_TRY).await;
    assert!(json.contains("forms-try"));
    assert!(json.contains("Step 1"));
}

#[semio_framework_async_macros::async_test]
async fn image_question_with_url_src_emits_image_node() {
    let question = FormQuestion { src: Some("https://example.com/picture.png".into()), ..crate::editor::forms::questions::question_shell("q-image".into(), "Picture".into(), "image".into()) };
    let node = render_try_question(&question, &Object::new(), &[], None, crate::editor::forms::terminology::forms_play_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node.expect("semantic component"))).expect("component JSON");
    assert!(json.contains(r#""type":"image""#));
    assert!(json.contains("https://example.com/picture.png"));
}

#[semio_framework_async_macros::async_test]
async fn extension_question_emits_external_slot_when_contribution_registered() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = semio_plugin::ViewModel {
        window_id: Some("fill-extension".into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: "fill-extension".into(), window_kind_id: FORMS_PLAY_WINDOW_TRY.into() }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let node = render_try_question(&building_component_question(), &Object::new(), &building_component_contributions(), Some("Required"), crate::editor::forms::terminology::forms_play_labels(&view), &view);
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node.expect("semantic component"))).expect("component JSON");
    assert!(json.contains("\"type\":\"extension\""));
    assert!(json.contains("forms-module-procedural"));
    assert!(json.contains("fill-extension"));
    assert!(json.contains("windowKindId"));
    assert!(json.contains("Geometry"));
    assert!(json.contains("Required"));
}

#[semio_framework_async_macros::async_test]
async fn extension_question_falls_back_without_contribution() {
    let view = semio_plugin::ViewModel {
        window_id: Some("fill-extension".into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: "fill-extension".into(), window_kind_id: FORMS_PLAY_WINDOW_TRY.into() }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let node = render_try_question(&building_component_question(), &Object::new(), &[], None, crate::editor::forms::terminology::forms_play_labels(&view), &view);
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node.expect("semantic component"))).expect("component JSON");
    assert!(json.contains("Extension unavailable"));
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_canvas2d_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, FORMS_PLAY_BODY_TRY);
    assert!(matches!(definition.surface_kind, SurfaceKind::Canvas2d));
}

#[semio_framework_async_macros::async_test]
async fn extension_answer_controls_require_a_live_fill_window() {
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let result = render_try_question(&building_component_question(), &Object::new(), &building_component_contributions(), None, crate::editor::forms::terminology::forms_play_labels(&view), &view);
    assert!(result.is_err());
}

#[semio_framework_async_macros::async_test]
async fn long_text_answers_render_paged_scenes_for_exact_fill_windows() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧪️tests/🧫️fixtures/📝️answer.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let recipe = fixture.get("answer").unwrap();
    let answer = recipe.get("unit").unwrap().as_str().unwrap().repeat(recipe.get("repeat").unwrap().as_u64().unwrap() as usize);
    assert_eq!(answer.len(), recipe.get("bytes").unwrap().as_u64().unwrap() as usize);
    assert!(answer.len() > 4096);
    for kind in fixture.get("kinds").unwrap().as_array().unwrap() {
        let question = crate::editor::forms::questions::question_shell("long-answer".into(), "Long Answer".into(), kind.as_str().unwrap().into());
        let filled = [(question.id.clone(), semio_framework_pack_json::Value::String(answer.clone()))].into_iter().collect();
        for values in [Object::new(), filled] {
            for id in fixture.get("windowIds").unwrap().as_array().unwrap() {
                let id = id.as_str().unwrap();
                let view = semio_plugin::ViewModel {
                    window_id: Some(id.into()),
                    window_instances: vec![semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: FORMS_PLAY_WINDOW_TRY.into() }],
                    ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
                };
                let node = render_try_question(&question, &values, &[], None, crate::editor::forms::terminology::forms_play_labels(&view), &view).expect("long answer admits a paged source");
                let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
                assert!(json.contains("framework.scene.text.buffer"));
                let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
                let bytes: Vec<u8> = scene_bytes(&tree).expect("the paged scene carries its document").iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
                let settings = <semio_ui_scene::TextEditorScene as semio_ui_scene::SceneDoc>::decode_pack(&bytes).unwrap().settings_json.unwrap();
                assert!(settings.contains("setTryValue"));
                assert!(settings.contains("valueJsonChunks"));
                assert!(settings.contains(id));
            }
        }
    }
}

fn scene_bytes(value: &serde_json::Value) -> Option<&Vec<serde_json::Value>> {
    value["component"]["doc"]["bytes"].as_array().or_else(|| value["children"].as_array()?.iter().find_map(scene_bytes))
}
