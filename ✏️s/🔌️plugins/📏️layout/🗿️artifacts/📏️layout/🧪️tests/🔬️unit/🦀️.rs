use semio_s_artifact_layout_layout_model::{Frame, LAYOUT_DOCUMENT_SCHEMA, LayoutBounds, LayoutRect, artifact_kind};
use semio_s_artifact_layout_layout_diff::LayoutDiff;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

#[test]
fn layout_declaration_registers_schema_children() {
    let declaration = crate::declaration().expect("Layout declaration");
    assert!(declaration.child_slots.iter().any(|slot| slot.name == "pages"));
    assert!(declaration.child_slots.iter().any(|slot| slot.name == "backgroundDrawing"));
}

/// 🛂️ The plugin refuses to assemble when a registered conversion of this artifact has no declared route.
#[test]
fn every_registered_conversion_is_declared() {
    let definition = crate::definition().expect("Layout definition");
    let declared: Vec<&str> = definition.capabilities().flat_map(|capability| capability.claims()).map(|claim| claim.value()).collect();
    for entry in semio_s_artifact_layout_layout_io::io_registry::entries() {
        for source in entry.reads.iter().filter(|source| source.artifact_kind == "s.layout.layout" && entry.writes.artifact_kind != "s.layout.layout") {
            let dialect = |dialect: &semio_framework_artifact_reference::Dialect| format!("{}@{}/{}", dialect.artifact_kind, dialect.standard.0, dialect.subset.0);
            let (from, into) = (dialect(source), dialect(&entry.writes));
            let route = format!("{}:{from}{}:{into}", from.len(), into.len());
            assert!(declared.contains(&route.as_str()), "undeclared conversion {route}");
        }
    }
}

#[test]
fn page_edge_reads_only_the_paid_original_member() {
    use semio_s_artifact_layout_layout_model::drawing_member::source::page_drawing_edge_at;
    use semio_framework_value::RetainedCloneGrant;
    let input = include_str!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📐update-page-margins/📐️sets/📸️snapshot/⬅️before/🔣️.json");
    let mut snapshot: LayoutSnapshot = semio_framework_pack_json::from_json_str(input, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let child = semio_os_kernel::os_store::artifact_child::ArtifactChild::new("child".into(), semio_framework_artifact_reference::ArtifactRef { artifact_id: "drawing".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.draw.drawing".into(), standard: "1".into(), subset: "*".into() } });
    snapshot.pages[0].background_drawing = Some(semio_s_artifact_layout_layout_model::LayoutDrawingMember { handle: child });
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let found = page_drawing_edge_at(&snapshot, 0, "page-1", grant, 100).result.unwrap();
    let edge = found.edge.unwrap();
    assert_eq!((edge.slot, edge.entry_id, edge.child.child_id, edge.child.artifact_id, edge.child.artifact_kind), ("pages", "page-1", "child", "drawing", "s.draw.drawing"));
    assert!(page_drawing_edge_at(&snapshot, 0, "foreign", grant, 100).result.unwrap().edge.is_none());
    assert!(page_drawing_edge_at(&snapshot, 1, "page-1", grant, 100).result.unwrap().edge.is_none());
    assert!(!page_drawing_edge_at(&snapshot, 0, "page-1", grant, 0).result.unwrap().done);
}

fn rect_frame(id: &str, visible: Option<bool>) -> Frame {
    Frame::Rect { id: id.into(), layer_id: "layer-1".into(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: 10.0, height: 10.0, rotation: 0.0 }, locked: None, visible, fill: None, stroke: None }
}

#[semio_framework_async_macros::async_test]
async fn frame_helpers_report_id_bounds_kind_and_visibility() {
    let rect = rect_frame("frame-1", Some(false));
    assert_eq!(rect.id(), "frame-1");
    assert_eq!(rect.kind_str(), "rect");
    assert!(!rect.visible());

    let default_visible = rect_frame("frame-2", None);
    assert!(default_visible.visible());
    assert_eq!(default_visible.bounds().width, 10.0);

    let text = Frame::Text {
        id: "frame-3".into(),
        layer_id: "layer-1".into(),
        bounds: LayoutBounds { x: 0.0, y: 0.0, width: 1.0, height: 1.0, rotation: 0.0 },
        locked: None,
        visible: None,
        story_id: "story-1".into(),
        thread_next: None,
        columns: 1,
        inset: LayoutRect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 },
        wrap_mode: "box".into(),
        vertical_align: None,
    };
    assert_eq!(text.kind_str(), "text");

    let image = Frame::Image { id: "frame-4".into(), layer_id: "layer-1".into(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: 1.0, height: 1.0, rotation: 0.0 }, locked: None, visible: Some(true), link_id: "link-1".into() };
    assert_eq!(image.kind_str(), "image");
    assert!(image.visible());
}

/// 🗂️ The manifest-facing `ArtifactKindSpec.schema` matches the store envelope schema for layout
/// (unlike e.g. flow, layout uses the same string for both).
#[semio_framework_async_macros::async_test]
async fn artifact_kind_uses_the_fixture_schema() {
    assert_eq!(artifact_kind().schema, LAYOUT_DOCUMENT_SCHEMA);
    assert_eq!(artifact_kind().source_format, LAYOUT_DOCUMENT_SCHEMA);
}


#[test]
fn layout_document_contract_json_text_pack_projection_and_identity() {
    let source = include_str!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔬️contract/🪪️document/🔣️.json");
    let fixture: serde_json::Value = serde_json::from_str(source).expect("language-neutral Layout document fixture");
    let document_json = serde_json::to_string(&fixture["document"]).expect("Layout document JSON");
    let snapshot: LayoutSnapshot = semio_framework_pack_json::from_json_str(&document_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native Layout JSON decoder");
    let canonical: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).expect("native Layout canonical JSON");
    assert_eq!(canonical, fixture["document"], "native JSON codec must preserve the exact Layout document");

    let child = snapshot.background_drawing.as_ref().expect("background drawing child");
    assert_eq!(child.handle.child_id, "background-member-canonical-fixture");
    assert_eq!(child.handle.target.artifact_id, "background-drawing-canonical-fixture");
    assert_eq!(child.handle.target.dialect.artifact_kind, "s.draw.drawing");
    assert_eq!(child.handle.target.dialect.standard, "1");
    assert_eq!(child.handle.target.dialect.subset, "*");
    let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&snapshot).expect("canonical Layout child projection");
    assert_eq!(projection.len(), 1);
    let (_, member) = projection.get(0).expect("projected Drawing reference");
    assert_eq!(member.child_id, child.handle.child_id);
    assert_eq!(member.artifact_id, child.handle.target.artifact_id);

    let artifact = semio_s_artifact_layout_layout_model::LayoutArtifact::from_snapshot(snapshot.clone());
    assert_eq!(artifact.to_snapshot(), snapshot, "artifact/snapshot projection must preserve every Layout document field");
    semio_os_store_test_support::assert_dsl_round_trip(&snapshot);
    semio_os_store_test_support::assert_pack_round_trip(&snapshot);

    let diff_json = serde_json::to_string(&fixture["diff"]).expect("Layout diff JSON");
    let diff: LayoutDiff = semio_framework_pack_json::from_json_str(&diff_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native Layout diff decoder");
    let canonical_diff: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&diff)).expect("native Layout canonical diff JSON");
    assert_eq!(canonical_diff, fixture["diff"], "native JSON codec must preserve the exact Layout diff");

    let mut foreign_parent = fixture["document"].clone();
    foreign_parent.as_object_mut().expect("Layout document object").insert("foreign".into(), serde_json::Value::Bool(true));
    assert!(semio_framework_pack_json::from_json_str::<LayoutSnapshot>(&serde_json::to_string(&foreign_parent).expect("foreign parent JSON"), semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());

    let mut foreign_grid = fixture["document"].clone();
    foreign_grid["grid"].as_object_mut().expect("Layout grid object").insert("foreign".into(), serde_json::Value::Bool(true));
    assert!(semio_framework_pack_json::from_json_str::<LayoutSnapshot>(&serde_json::to_string(&foreign_grid).expect("foreign grid JSON"), semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());

    let mut wrong_dialect = snapshot.clone();
    wrong_dialect.background_drawing.as_mut().expect("background drawing child").handle.target.dialect.artifact_kind = "s.stdio.semio".into();
    assert!(semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&wrong_dialect).is_err());

    let mut inline_child = fixture["document"].clone();
    inline_child["backgroundDrawing"]["content"] = serde_json::json!({});
    assert!(semio_framework_pack_json::from_json_str::<LayoutSnapshot>(&inline_child.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());
}
