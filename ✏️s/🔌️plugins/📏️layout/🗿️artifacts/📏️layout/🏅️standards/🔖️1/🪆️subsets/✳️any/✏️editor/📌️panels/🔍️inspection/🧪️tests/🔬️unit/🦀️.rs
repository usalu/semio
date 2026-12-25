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

const SECTIONS: [&str; 13] = ["document", "create", "stories", "data", "paragraph-style", "character-style", "spreads", "parents", "links", "page", "guides", "layers", "frame"];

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

#[test]
fn links_guides_and_image_frames_expose_their_management_controls() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut spare = snapshot.links[0].clone();
    spare.id = "link-spare".into();
    spare.path = "assets/spare.png".into();
    snapshot.links.push(spare);
    snapshot.pages[0].guides = vec![semio_s_artifact_layout_layout_model::LayoutRect { x: 0.0, y: 10.0, width: 400.0, height: 0.0 }; 2];
    let config = LayoutWindowConfig { active_page_id: "page-1".into(), ..LayoutWindowConfig::default() };
    let interaction = LayoutInteractionSnapshot { ids: vec!["frame-image-1".into()], ..Default::default() };
    for (locale, delete_unused, delete_link) in [(semio_ui_locale::Locale::En, "Delete Unused Links", "Delete Unused Link"), (semio_ui_locale::Locale::De, "Unbenutzte Verknüpfungen löschen", "Unbenutzte Verknüpfung löschen")] {
        let json = every_section(&snapshot, &config, &interaction, locale, &[]);
        for expected in [delete_unused, delete_link, "deleteUnusedLinks", "link.link-spare.delete", "layout-play-inspector.patchFrame.linkId", "assets/spare.png", "guide.0.moveEarlier", "guide.1.moveLater"] {
            assert!(json.contains(expected), "{expected}: {json}");
        }
        assert!(!json.contains("link.link-missing.delete"), "a used link offers no delete: {json}");
    }
}

#[test]
fn snap_to_baseline_is_a_toggle() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutWindowConfig { active_page_id: "page-1".into(), ..LayoutWindowConfig::default() };
    let mut found = 0;
    for node in section_nodes(&snapshot, &config, &LayoutInteractionSnapshot::default(), semio_ui_locale::Locale::En, &[]) {
        let mut pending = vec![&node];
        while let Some(row) = pending.pop() {
            if row.key.as_str() == "layout-play-inspector.patchDocument.snapToBaseline.input" {
                assert!(matches!(row.component, semio_plugin::Component::Toggle(_)), "snap to baseline is edited by a toggle");
                found += 1;
            }
            pending.extend(row.children.iter());
        }
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project inspector section");
    }
    assert!(found > 0);
}

#[test]
fn the_sections_of_the_selection_come_before_the_document_wide_ones() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutWindowConfig { active_page_id: "page-1".into(), ..LayoutWindowConfig::default() };
    let interaction = LayoutInteractionSnapshot { ids: vec!["frame-1".into()], ..Default::default() };
    let node = section_nodes(&snapshot, &config, &interaction, semio_ui_locale::Locale::En, &[]).swap_remove(0);
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project inspector section");
    let at = |id: &str| json.find(&format!("\"layout-play-inspector.{id}\"")).unwrap_or_else(|| panic!("section {id} is absent: {json}"));
    assert!(["frame", "page", "summary", "document", "create"].map(at).is_sorted(), "{json}");
}
