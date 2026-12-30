use semio_plugin::SurfaceKind;
use crate::forms_config::FormsConfig;
use crate::schema::definition::FormsDefinition;
use crate::viewer::forms::modes::view::windows::try_wizard::*;
use crate::FormsSnapshot;
use semio_ui_locale::Locale;
use serde_json::Value;

fn form(definition: FormsDefinition) -> FormsSnapshot {
    let mut snapshot = crate::forms_snapshot_with_state(crate::FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), Some("Survey".into()), &definition.steps);
    snapshot.definition = definition;
    snapshot
}

fn every_kind() -> FormsSnapshot {
    form(semio_framework_pack_json::from_json_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/🧱️every-kind.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("every kind"))
}

fn shown(document: &FormsSnapshot, screen: u32, page: u32, locale: Locale) -> String {
    let config = FormsConfig { viewer_screen: screen, viewer_page: page, ..FormsConfig::default() };
    let node = render(document, &config, &semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)).unwrap();
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap()
}

fn nodes(value: &Value) -> usize {
    1 + value["children"].as_array().map_or(0, |children| children.iter().map(nodes).sum())
}

/// 🧩️ Every part of one screen, following the next button until the screen changes.
fn parts(document: &FormsSnapshot, screen: u32, locale: Locale) -> String {
    let first = shown(document, screen, 0, locale);
    let mut all = first.clone();
    let mut previous = first;
    for page in 1..64 {
        let next = shown(document, screen, page, locale);
        if next == previous { return all; }
        all.push_str(&next);
        previous = next;
    }
    panic!("a screen never ends");
}

#[test]
fn definition_declares_a_canvas2d_preview_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.body_key, BODY_KEY);
    assert!(matches!(def.surface_kind, SurfaceKind::Canvas2d));
}

#[test]
fn welcome_shows_the_title_description_and_start_button() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = every_kind();
    let json = shown(&document, 0, 0, Locale::En);
    for text in ["Survey", "About this form.", "Welcome aboard", "Read this first.", "Begin", "goToViewPage"] { assert!(json.contains(text), "{text}"); }
    assert!(!json.contains("Label text"));
}

#[test]
fn every_question_kind_is_drawn_without_answer_actions_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = every_kind();
    for locale in [Locale::En, Locale::De] {
        let all = [parts(&document, 1, locale), parts(&document, 2, locale)].concat();
        for question in document.definition.steps.iter().flat_map(|step| step.blocks.iter()).filter(|question| !matches!(question.kind.as_str(), "note" | "image" | "flow")) {
            assert!(all.contains(&question.label), "{}", question.id);
        }
        for text in ["Just so you know.", "A floor plan", "A missing plan", "Alpha", "Never", "Width", "Your name.", "Ada", "Send it"] { assert!(all.contains(text), "{text}"); }
        assert!(!all.contains("setTryValue"));
    }
}

#[test]
fn conditions_and_empty_questions_are_explained_in_words() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = every_kind();
    let (english, german) = (parts(&document, 2, Locale::En), parts(&document, 2, Locale::De));
    assert!(english.contains("Page shown only when: “Label boolean” is Yes."));
    assert!(english.contains("Shown only when: “Label text” is true."));
    assert!(english.contains("No choices yet."));
    assert!(english.contains("No image chosen."));
    assert!(german.contains("Seite nur sichtbar, wenn „Label boolean“ Ja ist."));
    assert!(german.contains("Noch keine Auswahlmöglichkeiten."));
}

#[test]
fn the_thank_you_page_ends_the_walk() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = every_kind();
    for screen in [3, 99] {
        let json = shown(&document, screen, 0, Locale::En);
        for text in ["All done", "See you.", "Shown after submitting:"] { assert!(json.contains(text), "{text}"); }
    }
}

#[test]
fn long_lists_are_complete_and_every_part_fits_one_document() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = every_kind();
    let options: Vec<Value> = (0..70).map(|index| serde_json::json!({ "value": format!("v{index}"), "label": format!("Choice {index}") })).collect();
    let steps = serde_json::json!({ "steps": [{ "id": "s", "title": "Long", "blocks": [
        { "id": "one", "label": "One", "kind": "single", "appearance": "list", "options": options },
        { "id": "table", "label": "Table", "kind": "matrix", "options": options[..2], "rows": options[..40] },
    ] }] });
    document.definition = semio_framework_pack_json::from_json_str(&steps.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let all = parts(&document, 0, Locale::En);
    for text in ["Choice 0", "Choice 39", "Choice 69", "Part 1 of"] { assert!(all.contains(text), "{text}"); }
    for page in 0..8 {
        let value: Value = serde_json::from_str(&shown(&document, 0, page, Locale::En)).unwrap();
        assert!(nodes(&value) <= 128, "part {page}: {}", nodes(&value));
    }
}

#[test]
fn wide_matrix_columns_are_visible_in_both_languages_with_bounded_parts() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let rows: Vec<Value> = (0..33).map(|index| serde_json::json!({"value":format!("r{index}"),"label":format!("Row {index}")})).collect();
    let columns: Vec<Value> = (0..61).map(|index| serde_json::json!({"value":format!("c{index}"),"label":format!("Column {index}")})).collect();
    let raw = serde_json::json!({"steps":[{"id":"s","title":"Page","blocks":[{"id":"q","kind":"matrix","label":"Table","rows":rows,"options":columns}]}]});
    let definition = semio_framework_pack_json::from_json_str(&raw.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let document = form(definition);
    for (locale, heading) in [(Locale::En, "Columns"), (Locale::De, "Spalten")] {
        let all = parts(&document, 0, locale);
        assert!(all.contains(heading));
        for index in 0..61 { assert!(all.contains(&format!("Column {index}\"")), "column {index}"); }
        assert!(!all.contains("setTryValue"));
        for page in 0..8 {
            let value: Value = serde_json::from_str(&shown(&document, 0, page, locale)).unwrap();
            assert!(nodes(&value) <= 128, "part {page}: {}", nodes(&value));
        }
    }
}

#[test]
fn a_form_without_pages_says_so() {
    let document = form(FormsDefinition::default());
    assert!(shown(&document, 0, 0, Locale::En).contains("This form has no pages yet."));
    assert!(shown(&document, 0, 0, Locale::De).contains("Dieses Formular hat noch keine Seiten."));
}

#[test]
fn preview_image_uses_owned_resource_pages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let recipe = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧪️tests/🧫️fixtures/🖼️resource.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let source = format!("{}{}{}", recipe.get("prefix").unwrap().as_str().unwrap(), "x".repeat(recipe.get("repeat").unwrap().as_u64().unwrap() as usize), recipe.get("suffix").unwrap().as_str().unwrap());
    let raw = serde_json::json!({"steps":[{"id":"s","title":"Page","blocks":[{"id":"picture","kind":"image","label":"Picture","src":source}]}]});
    let definition = semio_framework_pack_json::from_json_str(&raw.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let document = form(definition);
    let mut view = semio_plugin::ViewModel { window_id: Some("view-resource".into()), ..semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
    let config = FormsConfig::default();
    let draw = |view: &semio_plugin::ViewModel| {
        let node = render(&document, &config, view).expect("image");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("bounded page")
    };
    let first = draw(&view);
    let at = first.find("framework.resource.v1.").expect("resource address");
    let end = first[at..].find('"').unwrap() + at;
    let key = first[at..end].strip_suffix(".1").expect("first page").to_owned();
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: key.clone(), offset: 2, rows: 1, open: None });
    assert!(draw(&view).contains(&format!("{key}.2")));
    view.tree_windows.clear();
    assert!(draw(&view).contains(&format!("{key}.1")));
}
