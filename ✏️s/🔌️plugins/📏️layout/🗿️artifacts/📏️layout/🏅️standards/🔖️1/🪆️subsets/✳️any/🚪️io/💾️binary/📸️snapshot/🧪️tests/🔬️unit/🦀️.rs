use crate::io::binary::snapshot::*;
use crate::io::text::snapshot as dsl;
use crate::{CharacterStyle, Frame, GridSettings, Layer, LayoutBounds, Page, PageColumns, PageMargins, PageOverride, LAYOUT_DOCUMENT_SCHEMA, LayoutSnapshot};

#[semio_framework_async_macros::async_test]
async fn pack_round_trips_and_agrees_with_dsl() {
    let document = dsl::parse_dsl(dsl::LAYOUT_SAMPLE_TEXT).expect("parse sample layout fixture");
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
    semio_os_store_test_support::assert_pack_schema_identity(&document);
    let bytes = encode(&document);
    assert_eq!(decode(&bytes).expect("decode"), document);
}

#[semio_framework_async_macros::async_test]
async fn pack_round_trips_minimal_document_with_character_style() {
    let document = LayoutSnapshot {
        schema: LAYOUT_DOCUMENT_SCHEMA.into(),
        name: "Empty".into(),
        grid: GridSettings { baseline_grid: 12.0, baseline_offset: 0.0, snap_to_baseline: false },
        paragraph_styles: Vec::new(),
        character_styles: vec![CharacterStyle { id: "char.emph".into(), name: None, font_family: None, font_size: None, font_weight: None, italic: Some(true), color: None, tracking: None }],
        stories: Vec::new(),
        links: Vec::new(),
        parent_pages: Vec::new(),
        spreads: Vec::new(),
        pages: Vec::new(),
        print_target: None,
        data_fields: None,
        background_drawing: None,
        referenced_model: None,
    };
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
}

#[semio_framework_async_macros::async_test]
async fn pack_round_trips_overrides_frame_flags_and_absent_print_target() {
    let document = LayoutSnapshot {
        schema: LAYOUT_DOCUMENT_SCHEMA.into(),
        name: "Flags".into(),
        grid: GridSettings { baseline_grid: 12.0, baseline_offset: 0.0, snap_to_baseline: false },
        paragraph_styles: Vec::new(),
        character_styles: Vec::new(),
        stories: Vec::new(),
        links: Vec::new(),
        parent_pages: Vec::new(),
        spreads: Vec::new(),
        pages: vec![Page {
            id: "page-1".into(),
            name: "Page".into(),
            spread_id: "spread-1".into(),
            parent_page_id: None,
            width: 100.0,
            height: 100.0,
            margins: PageMargins { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 },
            columns: PageColumns { count: 1, gutter: 0.0 },
            guides: Vec::new(),
            layer_ids: vec!["layer-1".into()],
            layers: vec![Layer { id: "layer-1".into(), name: "Content".into(), visible: true, locked: false, object_ids: vec!["frame-locked".into(), "frame-unlocked".into()] }],
            frames: vec![
                Frame::Rect { id: "frame-locked".into(), layer_id: "layer-1".into(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: 10.0, height: 10.0, rotation: 0.0 }, locked: Some(true), visible: Some(false), fill: None, stroke: None },
                Frame::Rect { id: "frame-unlocked".into(), layer_id: "layer-1".into(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: 10.0, height: 10.0, rotation: 0.0 }, locked: Some(false), visible: Some(true), fill: None, stroke: None },
            ],
            background_drawing: None,
            groups: Vec::new(),
            overrides: vec![
                PageOverride { object_id: "frame-locked".into(), bounds: Some(LayoutBounds { x: 1.0, y: 2.0, width: 3.0, height: 4.0, rotation: 5.0 }), visible: Some(true), locked: Some(false) },
                PageOverride { object_id: "frame-unlocked".into(), bounds: None, visible: None, locked: None },
            ],
        }],
        print_target: None,
        data_fields: None,
        background_drawing: None,
        referenced_model: None,
    };
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
}

#[semio_framework_async_macros::async_test]
async fn pack_schema_identity_carries_the_background_drawing_child_and_model_link() {
use semio_framework_artifact_reference::io::text::artifact_reference::{ArtifactReferenceText as _};

    let mut document = dsl::parse_dsl(dsl::LAYOUT_SAMPLE_TEXT).expect("parse sample layout fixture");
    let initial = String::from("separate original Drawing payload");
    let original = initial.as_ptr();
    let birth = crate::LayoutDrawingBirth {
        source: crate::drawing_member::LayoutDrawingBirthSource::Document,
        member: crate::LayoutDrawingMember { handle: store::os_store::artifact_child::ArtifactChild::new("drawing-child".into(), semio_framework_artifact_reference::ArtifactRef::parse_uri("drawing-1!s.draw.drawing@1/*").expect("Drawing member reference")) },
        initial,
    };
    document.background_drawing = Some(birth.member.clone());
    document.referenced_model = Some(store::ArtifactLink { target: semio_framework_artifact_reference::ArtifactRef::parse_uri("plan-1!s.architect.model@1/*").expect("uri"), pin: store::LinkPin::Checkpoint { id: "cp-1".into() }, role: "model".into() });
    semio_os_store_test_support::assert_pack_schema_identity(&document);
    assert_eq!(birth.initial.as_ptr(), original);
}

#[semio_framework_async_macros::async_test]
async fn pack_and_dsl_round_trip_a_card_frame() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/⚙️semantic/🔣️.json")).expect("corpus");
    let case = corpus["cases"].as_array().expect("cases").iter().find(|case| case["name"] == "update card content and link").expect("card case");
    let document: LayoutSnapshot = semio_framework_pack_json::from_json_str(&case["after"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("card document");
    assert_eq!(dsl::parse_dsl(&dsl::print_dsl(&document)).expect("dsl"), document);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
    assert_eq!(decode(&encode(&document)).expect("decode"), document);
}
