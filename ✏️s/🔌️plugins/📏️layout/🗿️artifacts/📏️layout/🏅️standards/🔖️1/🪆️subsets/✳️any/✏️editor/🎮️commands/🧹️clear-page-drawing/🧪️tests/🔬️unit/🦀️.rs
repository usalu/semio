use semio_plugin::{ArtifactView, ConfigView, HistoryView};
use semio_s_artifact_layout_layout_editor_commands::clear_page_drawing::*;
use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

fn drawing_member() -> semio_s_artifact_layout_layout_model::LayoutDrawingMember {
    let transport: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json")).unwrap();
    semio_framework_pack_json::from_json_str(&transport["cases"][0]["input"]["SetPageBackgroundDrawing"]["drawing"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn run(document: &semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot, page_id: &str) -> Result<Vec<LayoutMutation>, semio_plugin::Fault> {
    let (config, history) = (LayoutConfig::default(), HistoryView::empty());
    handle(&ClearPageDrawing { page_id: page_id.into() }, &ArtifactView::new(document, &history), &ConfigView { snapshot: &config, window: None }).map(|emit| emit.artifact_mutations)
}

#[test]
fn clearing_removes_the_drawing_of_exactly_the_named_page() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.pages[0].background_drawing = Some(drawing_member());
    let page_id = document.pages[0].id.clone();
    let mutations = run(&document, &page_id).unwrap();
    let [LayoutMutation::SetPageBackgroundDrawing(set)] = mutations.as_slice() else { panic!("one SetPageBackgroundDrawing: {mutations:?}") };
    assert_eq!((set.page_id.as_str(), set.drawing.is_none()), (page_id.as_str(), true));
}

#[test]
fn a_page_without_a_drawing_is_already_clear_and_an_unknown_page_is_refused() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    assert!(run(&document, &document.pages[0].id.clone()).unwrap().is_empty());
    assert!(format!("{:?}", run(&document, "no-such-page").unwrap_err()).contains("layout-page-unknown"));
}
