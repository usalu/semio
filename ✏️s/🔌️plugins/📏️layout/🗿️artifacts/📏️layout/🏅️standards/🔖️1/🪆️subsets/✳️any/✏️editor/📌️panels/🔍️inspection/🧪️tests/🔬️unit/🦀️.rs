use super::*;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{layout_app, render as render_body};

#[semio_framework_async_macros::async_test]
async fn the_inspector_always_summarises_the_document() {
    let mut app = layout_app().await;
    let json = render_body(&mut app, LAYOUT_PLAY_BODY_INSPECTION).await;
    assert!(json.contains(LAYOUT_DOCUMENT_SCHEMA));
    assert!(json.contains("page-1"));
    assert!(json.contains("\"type\":\"tree\""), "inspection body must be a tree: {json}");
}

const SECTIONS: [&str; 12] = ["document", "create", "stories", "data", "paragraph-style", "character-style", "spreads", "parents", "page", "guides", "layers", "frame"];

pub(super) fn section_nodes(snapshot: &LayoutSnapshot, config: &LayoutWindowConfig, interaction: &LayoutInteractionSnapshot, locale: semio_ui_locale::Locale, extra: &[semio_plugin::TreeWindowRequest]) -> Vec<BuiltNode> {
    let labels = crate::terminology::layout_labels(&semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native));
    SECTIONS.iter().map(|open| {
        let mut tree_windows: Vec<_> = SECTIONS.iter().map(|id| semio_plugin::TreeWindowRequest { body_key: LAYOUT_PLAY_BODY_INSPECTION.into(), node_key: format!("layout-play-inspector.{id}"), open: Some(id == open), offset: 0, rows: 128 }).collect();
        tree_windows.extend(extra.iter().cloned());
        let view = semio_plugin::ViewModel { tree_windows, ..semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
        render(snapshot, config, interaction, labels, &semio_plugin::TreeWindows::for_body(&view, LAYOUT_PLAY_BODY_INSPECTION)).expect("inspector section")
    }).collect()
}

pub(super) fn every_section(snapshot: &LayoutSnapshot, config: &LayoutWindowConfig, interaction: &LayoutInteractionSnapshot, locale: semio_ui_locale::Locale, extra: &[semio_plugin::TreeWindowRequest]) -> String {
    section_nodes(snapshot, config, interaction, locale, extra).into_iter().map(|node| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project inspector section")).collect()
}

#[test]
fn selected_frame_page_and_document_expose_edit_inputs() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutWindowConfig { active_page_id: "page-1".into(), ..LayoutWindowConfig::default() };
    let interaction = LayoutInteractionSnapshot { ids: vec!["frame-1".into()], ..Default::default() };
    let json = every_section(&snapshot, &config, &interaction, semio_ui_locale::Locale::En, &[]);
    assert!(json.contains("patchFrame"), "{json}");
    assert!(json.contains("patchPage"), "{json}");
    assert!(json.contains("patchDocument"), "{json}");
    assert!(json.contains("layout-play-inspector.patchFrame.x"), "{json}");
    assert!(json.contains("layout-play-inspector.patchDocument.baselineGrid"), "{json}");
    assert!(json.contains("layout-play-inspector.patchDocument.paragraph.body.fontSize"), "{json}");
    assert!(json.contains("layout-play-inspector.patchFrame.locked"), "{json}");
    assert!(json.contains("layout-play-inspector.patchPage.delete"), "{json}");
    assert!(json.contains("layout-play-inspector.patchPage.layer-1.name"), "{json}");
    assert!(json.contains("layout-play-inspector.patchDocument.addCharacterStyle"), "{json}");
    assert!(json.contains("layout-play-inspector.patchDocument.spread-1.name"), "{json}");
    assert!(json.contains("layout-play-inspector.patchPage.parentPageId"), "{json}");
    assert!(json.contains("\"type\":\"input\""), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_inspection_tab_to_this_body_key() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    assert_eq!(definition.body_key.as_deref(), Some(LAYOUT_PLAY_BODY_INSPECTION));
}

fn built_nodes(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(built_nodes).sum::<usize>()
}

fn selection_nodes(snapshot: &LayoutSnapshot, ids: Vec<String>) -> usize {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let config = LayoutWindowConfig { active_page_id: snapshot.pages[0].id.clone(), ..LayoutWindowConfig::default() };
    let interaction = LayoutInteractionSnapshot { ids, ..Default::default() };
    let node = render(snapshot, &config, &interaction, crate::terminology::layout_labels(&view), &semio_plugin::TreeWindows::for_body(&view, LAYOUT_PLAY_BODY_INSPECTION)).expect("inspector");
    let nodes = built_nodes(&node);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project inspector");
    nodes
}

#[test]
fn every_demo_frame_selection_stays_within_the_surface_node_limit() {
    let snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::build_demo_layout_snapshot();
    let frames: Vec<String> = snapshot.pages[0].frames.iter().map(|frame| frame.id().to_owned()).collect();
    assert!(frames.len() >= 3, "the demo page has several frames");
    for count in 0..=frames.len() {
        let nodes = selection_nodes(&snapshot, frames[..count].to_vec());
        assert!(nodes <= ui::UI_DOCUMENT_NODES, "{count} selected demo frames build {nodes} nodes of {}", ui::UI_DOCUMENT_NODES);
    }
}

#[test]
fn a_large_synthetic_selection_stays_within_the_surface_node_limit() {
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::build_demo_layout_snapshot();
    let template = snapshot.pages[0].frames.clone();
    snapshot.pages[0].frames = (0..400).map(|index| { let mut frame = template[index % template.len()].clone(); let name = format!("synthetic-{index}"); match &mut frame { Frame::Rect { id, .. } | Frame::Text { id, .. } | Frame::Image { id, .. } | Frame::Card { id, .. } => *id = name }; frame }).collect();
    let stories = snapshot.stories.clone();
    snapshot.stories = (0..120).map(|index| { let mut story = stories[index % stories.len()].clone(); story.id = format!("synthetic-story-{index}"); story }).collect();
    let layers = snapshot.pages[0].layers.clone();
    snapshot.pages[0].layers = (0..120).map(|index| { let mut layer = layers[index % layers.len()].clone(); layer.id = format!("synthetic-layer-{index}"); layer }).collect();
    let ids: Vec<String> = snapshot.pages[0].frames.iter().map(|frame| frame.id().to_owned()).collect();
    for count in [1, 3, 50, ids.len()] {
        let nodes = selection_nodes(&snapshot, ids[..count].to_vec());
        assert!(nodes <= ui::UI_DOCUMENT_NODES, "{count} selected synthetic frames build {nodes} nodes of {}", ui::UI_DOCUMENT_NODES);
    }
}
