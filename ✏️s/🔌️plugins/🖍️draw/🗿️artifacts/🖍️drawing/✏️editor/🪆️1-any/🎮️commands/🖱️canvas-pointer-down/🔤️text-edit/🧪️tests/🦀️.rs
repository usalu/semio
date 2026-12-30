//! 🧫️ The shared in-place text editing corpus.
use super::*;
use semio_s_artifact_draw_drawing_model::default_drawing_document;

fn corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

/// 🔢️ JSON numbers compare by value, so whole floats read as the integers the corpus spells.
fn integral(value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match value {
        Value::Number(number) => number.as_f64().filter(|number| number.fract() == 0.0).map_or(Value::Number(number.clone()), |whole| Value::from(whole as i64)),
        Value::Array(items) => Value::Array(items.into_iter().map(integral).collect()),
        Value::Object(entries) => Value::Object(entries.into_iter().map(|(key, value)| (key, integral(value))).collect()),
        value => value,
    }
}

fn operation() -> AppOperationContext {
    AppOperationContext { app_instance_id: 1, parent_document_id: "text-edit".into(), operation_id: 2, generation: 3, canonical_base_revision: [7; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation, authoring_seed: "text-edit-seed".into() }
}

fn session() -> DrawingSession {
    let mut session = DrawingSession::new("text", "text-edit-seed");
    session.identity_cancel = Some(semio_framework_job::CancelToken::root_now());
    session
}

fn text_layer(content: &str) -> DrawingLayerNode {
    let mut layer = create_drawing_text_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("typed".to_string().into()).expect("nonempty authored identity"), "Text");
    if let DrawingLayerNode::Text(text) = &mut layer {
        text.content = content.into();
    }
    layer
}

#[test]
fn text_edit_overlays_match_the_shared_corpus() {
    let document = default_drawing_document("text-edit", None);
    for case in corpus()["overlays"].as_array().unwrap() {
        let edit = DrawingTextEdit::read(&case["draft"].to_string()).unwrap_or_else(|| panic!("draft {}", case["name"]));
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&edit.overlay(&document, None))).unwrap();
        assert_eq!(integral(actual), case["expected"], "{}", case["name"]);
        let lines = edit.layout().unwrap().lines;
        assert_eq!(lines.last().and_then(|line| line.stops.last()).map(|stop| stop.offset as usize), Some(edit.value.encode_utf16().count()), "{}", case["name"]);
        assert_eq!(DrawingTextEdit::read(&edit.write()), Some(edit));
    }
}

#[test]
fn text_edit_commits_match_the_shared_corpus() {
    for case in corpus()["commits"].as_array().unwrap() {
        let mut document = default_drawing_document("text-edit", None);
        let mut session = session();
        if let Some(content) = case["layer"]["content"].as_str() {
            document.layers.push(text_layer(content));
            assert!(session.begin_text_edit(&document, "typed", &operation()).unwrap(), "{}", case["name"]);
        } else {
            session.place_text([40.0, 60.0], None, &operation());
        }
        if let Some(lose) = case["lose"].as_str() {
            document.layers.clear();
            if lose == "lock" {
                let mut layer = text_layer("old");
                semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).locked = true;
                document.layers.push(layer);
            }
        }
        let id = session.text_edit().unwrap().id;
        let typed = case["typed"].as_str().unwrap();
        session.input_text_edit(&id, typed).unwrap();
        let emit = session.commit_text_edit(&document, Some(&operation()), &id, typed).unwrap();
        assert!(session.text_edit().is_none());
        match case["expected"]["mutation"].as_str() {
            None => assert!(emit.artifact_mutations.is_empty(), "{}", case["name"]),
            Some(kind) => {
                let [mutation] = emit.artifact_mutations.as_slice() else { panic!("one edit: {}", case["name"]) };
                let content = match mutation {
                    DrawingMutation::UpdateText(update) if kind == "updateText" => update.content.to_string_owner(),
                    DrawingMutation::CreateLayer(create) if kind == "createLayer" => match create.layer.as_ref() {
                        DrawingLayerNode::Text(text) => text.content.to_string_owner(),
                        _ => panic!("a text layer: {}", case["name"]),
                    },
                    other => panic!("unexpected {other:?}: {}", case["name"]),
                };
                assert_eq!(content, case["expected"]["content"].as_str().unwrap(), "{}", case["name"]);
            }
        }
        assert!(session.commit_text_edit(&document, Some(&operation()), &id, "again").unwrap().artifact_mutations.is_empty(), "a session commits once: {}", case["name"]);
    }
}

fn gesture(start: [f64; 2], end: [f64; 2]) -> (DrawingSession, Option<Emit<DrawingMutation, NoConfigMutation>>) {
    let mut session = session();
    let pointer = |world| DrawingPointer { utility: "text".into(), world, shift: false, alt: false, ctrl: false, meta: false };
    let base = DrawingToolBase { document: std::sync::Arc::new(default_drawing_document("text-edit", None)), operation: Some(operation()) };
    session.press(pointer(start)).unwrap();
    let emit = session.release("canvasPointerUp", pointer(end), base).unwrap();
    (session, emit)
}

#[test]
fn dragging_the_text_tool_opens_a_box_without_a_document_edit() {
    let (session, emit) = gesture([200.0, 100.0], [40.0, 160.0]);
    assert!(emit.expect("a finished drag").artifact_mutations.is_empty());
    let edit = session.text_edit().expect("an open draft");
    assert_eq!(edit.transform, [1.0, 0.0, 0.0, 1.0, 40.0, 100.0]);
    assert_eq!(edit.typography.and_then(|typography| typography.box_width), Some(160.0));
}

#[test]
fn clicking_the_text_tool_first_asks_what_was_hit() {
    let (session, emit) = gesture([40.0, 60.0], [40.0, 60.0]);
    assert!(emit.is_none() && session.text_edit().is_none());
    assert_eq!(session.point_query.and_then(|query| query.text_at), Some([40.0, 60.0]));
}

#[test]
fn enter_on_a_selected_text_opens_it_in_place() {
    let mut document = default_drawing_document("text-edit", None);
    document.layers.push(text_layer("old"));
    let mut session = session();
    session.active_utility_id = "selectDirect".into();
    session.interaction.ids = vec!["typed".into()];
    let base = DrawingToolBase { document: std::sync::Arc::new(document), operation: Some(operation()) };
    assert!(session.finish_draft_or_edit_text(base).unwrap().artifact_mutations.is_empty());
    let edit = session.text_edit().expect("an open draft");
    assert_eq!((edit.layer_id.as_deref(), edit.value.as_str()), (Some("typed"), "old"));
}

#[test]
fn a_double_click_on_a_selected_path_addresses_its_window() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("window-target.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut session = session();
        session.active_utility_id = row["utility"].as_str().unwrap().into();
        session.window_id = row["window"].as_str().map(str::to_string);
        session.interaction.ids = vec!["initial-layer".into()];
        let base = DrawingToolBase { document: std::sync::Arc::new(default_drawing_document("text-edit", None)), operation: Some(operation()) };
        match row["expected"].as_str() {
            Some(expected) => {
                let emit = session.finish_draft_or_edit_text(base).unwrap();
                assert!(emit.artifact_mutations.is_empty());
                assert!(matches!(emit.effects.as_slice(), [Effect::SetActiveUtility { window_id, utility_id }] if window_id == expected && utility_id == "editNodes"));
            }
            None => assert!(session.finish_draft_or_edit_text(base).is_err()),
        }
    }
}

#[test]
fn text_edit_refuses_a_draft_it_cannot_lay_out_and_keeps_the_last_one() {
    let mut session = session();
    session.place_text([40.0, 60.0], None, &operation());
    let id = session.text_edit().unwrap().id;
    session.input_text_edit(&id, "kept").unwrap();
    assert!(session.input_text_edit(&id, &"a".repeat(semio_s_artifact_draw_drawing_scene::text::DRAFT_TEXT_BYTES + 1)).is_err());
    assert_eq!(session.text_edit().unwrap().value, "kept");
}

#[test]
fn text_edit_commit_beyond_the_limit_is_refused_and_keeps_the_draft() {
    let document = default_drawing_document("text-edit", None);
    let mut session = session();
    session.place_text([40.0, 60.0], None, &operation());
    let id = session.text_edit().unwrap().id;
    session.input_text_edit(&id, "kept").unwrap();
    let long = "a".repeat(semio_s_artifact_draw_drawing_scene::text::DRAFT_TEXT_BYTES + 1);
    assert!(session.commit_text_edit(&document, Some(&operation()), &id, &long).is_err());
    assert_eq!(session.text_edit().unwrap().value, "kept");
}
