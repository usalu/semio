//! 📌️ Laws of every lowpoly panel for every example document: each control has an accessible name, typed values apply on
//! Enter or blur, and the blend mode is one select.

use semio_plugin::artifact_app_laws::{document_input_commit_findings, observe_and_retire_fixture_tree, project_and_retire_fixture_tree};
use semio_plugin::{ArtifactEditor, BuiltNode, TreeWindows, ViewModel};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyPlayApp;
use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_panels::{catalogue, document, inspection, layers};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels;
use semio_s_artifact_lowpoly_lowpoly_view::{build_doc, LowpolyView};
use semio_ui_contract::{Component, ContainerRole, Label};

/// 📚️ The empty and initial documents and every example the app offers.
fn documents() -> Vec<(String, LowpolySnapshot)> {
    let initial = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let mut documents = vec![("empty".to_string(), LowpolySnapshot::default()), ("initial".to_string(), initial)];
    for example in LowpolyPlayApp::examples() {
        let snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&example.document_json()).unwrap_or_else(|error| panic!("{}: {error:?}", example.id()));
        documents.push((example.id().to_string(), snapshot));
    }
    documents
}

/// 📌️ Every panel of `snapshot` as the host reads it.
fn panels(snapshot: &LowpolySnapshot, locale: semio_ui_locale::Locale) -> Vec<(&'static str, BuiltNode)> {
    let config = LowpolyConfig::default();
    let view_state = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let labels = lowpoly_play_labels(&view_state);
    let view = LowpolyView { snapshot, config: &config };
    let loaded = build_doc(snapshot, &config, &LowpolyScratch::default()).expect("example loads");
    vec![
        ("artifact", document::render(view, &loaded, labels, &TreeWindows::for_body(&view_state, document::LOWPOLY_PLAY_BODY_ARTIFACT)).expect("artifact panel")),
        ("catalogue", catalogue::render(labels, &TreeWindows::for_body(&view_state, catalogue::LOWPOLY_PLAY_BODY_CATALOGUE)).expect("catalogue panel")),
        ("inspection", inspection::render(view, "move", labels, &TreeWindows::for_body(&view_state, inspection::LOWPOLY_PLAY_BODY_INSPECTION)).expect("inspection panel")),
        ("layers", layers::render(view, labels, &TreeWindows::for_body(&view_state, layers::LOWPOLY_PLAY_BODY_LAYERS)).expect("layers panel")),
    ]
}

fn unnamed(node: &BuiltNode, parent: Option<&BuiltNode>, found: &mut Vec<String>) {
    let labelled = |label: &Option<Label>| label.as_ref().is_some_and(|label| !label.0.as_str().trim().is_empty());
    let field = parent.is_some_and(|parent| matches!(&parent.component, Component::Container(props) if props.role == ContainerRole::Field && labelled(&props.label)));
    if semio_ui_contract_validation::component_needs_accessible_name(&node.component) && !labelled(&node.accessibility.label) && !field {
        found.push(node.key.as_str().to_string());
    }
    for child in node.children.iter() {
        unnamed(child, Some(node), found);
    }
}

#[test]
fn every_control_of_every_panel_has_an_accessible_name() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for (id, snapshot) in documents() {
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            for (panel, node) in panels(&snapshot, locale) {
                let found = observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |root| {
                    let mut found = Vec::new();
                    unnamed(root, None, &mut found);
                    found
                });
                assert!(found.is_empty(), "{id}/{panel}: unnamed controls {found:?}");
            }
        }
    }
}

#[test]
fn typed_values_apply_on_enter_or_blur_and_the_blend_mode_is_one_select() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let config = LowpolyConfig::default();
    let (id, snapshot) = documents().into_iter().find(|(_, snapshot)| semio_s_artifact_lowpoly_lowpoly_view::active_object(LowpolyView { snapshot, config: &config }).is_some_and(|object| !object.paint_layers.is_empty())).expect("a document with an active paint layer");
    for (panel, node) in panels(&snapshot, semio_ui_locale::Locale::En) {
        let json = project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("panel projection");
        let projection: serde_json::Value = serde_json::from_str(&json).expect("panel json");
        assert_eq!(document_input_commit_findings(&projection, &|_| true), Vec::<String>::new(), "{id}/{panel}");
        let mut stack = vec![&projection];
        let mut typed = 0;
        while let Some(node) = stack.pop() {
            if node["component"]["type"] == "input" && matches!(node["component"]["kind"].as_str().unwrap_or("text"), "text" | "number") {
                typed += 1;
                assert_eq!(node["component"]["commit"], "blur", "{id}/{panel}: {}", node["key"]);
                assert!(node["bindings"].as_array().is_some_and(|bindings| bindings.iter().any(|binding| binding["trigger"] == "commit")), "{id}/{panel}: {}", node["key"]);
            }
            stack.extend(node["children"].as_array().into_iter().flatten());
        }
        match panel {
            "inspection" => assert!(typed > 1, "the inspector has typed fields"),
            "layers" => {
                assert!(typed > 0, "the layer name is typed");
                assert!(json.contains("lowpoly-layer-field:blend.input"), "the blend mode is a select");
                assert!(!json.contains("lowpoly-layer-op:blend-"), "no row per blend mode");
            }
            _ => {}
        }
    }
}
