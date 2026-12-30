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
    crate::editor::forms::unit_tests::context::dispatch(&mut app, crate::editor::forms::FormsCommand::SetActiveExample(crate::editor::forms::commands::set_active_example::SetActiveExample { example_id: "contact".into(), language: Some("en".into()), replace: None })).await;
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
    assert!(json.contains("This question cannot be answered here and is skipped."));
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
async fn long_text_answers_render_native_inputs_with_a_paged_value() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧪️tests/🧫️fixtures/📝️answer.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let recipe = fixture.get("answer").unwrap();
    let answer = recipe.get("unit").unwrap().as_str().unwrap().repeat(recipe.get("repeat").unwrap().as_u64().unwrap() as usize);
    for kind in fixture.get("kinds").unwrap().as_array().unwrap() {
        let question = crate::editor::forms::questions::question_shell("long-answer".into(), "Long Answer".into(), kind.as_str().unwrap().into());
        let values = [(question.id.clone(), semio_framework_pack_json::Value::String(answer.clone()))].into_iter().collect();
        for id in fixture.get("windowIds").unwrap().as_array().unwrap() {
            let id = id.as_str().unwrap();
            let view = semio_plugin::ViewModel {
                window_id: Some(id.into()),
                window_instances: vec![semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: FORMS_PLAY_WINDOW_TRY.into() }],
                ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            };
            let node = render_try_question(&question, &values, &[], None, crate::editor::forms::terminology::forms_play_labels(&view), &view).expect("long answer admits a paged value");
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
            assert!(json.contains("blurRetainedBody"));
            assert!(json.contains("framework.input.value."));
            assert!(json.contains(id));
        }
    }
}

#[test]
fn restored_answers_only_discard_unkept_files() {
    let source = include_str!("../🧫️fixtures/🔣️controls.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let answers = serde_json::to_string(&fixture["restore"]["answers"]).unwrap();
    let definition = crate::schema::definition::FormsDefinition { steps: serde_json::from_value(fixture["restore"]["steps"].clone()).unwrap(), ..Default::default() };
    let actual = persisted_answers(&definition, &answers);
    let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Object(actual))).unwrap();
    assert_eq!(actual, fixture["restore"]["expected"]);
}

#[test]
fn overlong_question_id_is_explained_without_a_truncated_action() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let question = crate::editor::forms::questions::question_shell("q".repeat(513), "Long ID".into(), "text".into());
    for (locale, message) in [(semio_ui_locale::Locale::En, "identifier is too long"), (semio_ui_locale::Locale::De, "Kennung zu lang")] {
        let view = semio_plugin::ViewModel { window_id: Some("fill".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "fill".into(), window_kind_id: FORMS_PLAY_WINDOW_TRY.into() }], ..semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
        let node = render_try_question(&question, &Object::new(), &[], None, crate::editor::forms::terminology::forms_play_labels(&view), &view).unwrap();
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(json.contains(message));
        assert!(!json.contains("setTryValue"));
    }
}

#[test]
fn large_image_uses_window_resource_and_serves_requested_pages() {
    let recipe = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧪️tests/🧫️fixtures/🖼️resource.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let source = format!("{}{}{}", recipe.get("prefix").unwrap().as_str().unwrap(), "x".repeat(recipe.get("repeat").unwrap().as_u64().unwrap() as usize), recipe.get("suffix").unwrap().as_str().unwrap());
    let question = FormQuestion { src: Some(source.clone()), ..crate::editor::forms::questions::question_shell("resource".into(), "Picture".into(), "image".into()) };
    let mut view = semio_plugin::ViewModel {
        window_id: Some("fill-resource".into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: "fill-resource".into(), window_kind_id: FORMS_PLAY_WINDOW_TRY.into() }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let draw = |view: &semio_plugin::ViewModel| {
        let node = render_try_question(&question, &Object::new(), &[], None, crate::editor::forms::terminology::forms_play_labels(view), view).expect("image");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("bounded page")
    };
    let first = draw(&view);
    let at = first.find("framework.resource.v1.").expect("resource address");
    let end = first[at..].find('"').unwrap() + at;
    let page = &first[at..end];
    let key = page.strip_suffix(".1").expect("first page").to_owned();
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: FORMS_PLAY_BODY_TRY.into(), node_key: key.clone(), offset: 2, rows: 1, open: None });
    let second = draw(&view);
    assert!(second.contains(&format!("{key}.2")));
    assert!(!first.contains(&source));
    view.tree_windows.clear();
    assert!(draw(&view).contains(&format!("{key}.1")));
}
