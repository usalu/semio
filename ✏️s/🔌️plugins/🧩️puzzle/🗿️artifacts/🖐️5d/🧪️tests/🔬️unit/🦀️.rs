
use crate::standards::v1::subsets::any::schema::{Puzzle5dAttribute, Puzzle5dAuthor, Puzzle5dCatalogGripKind, Puzzle5dCatalogPartKind, Puzzle5dCompatSpecificity, Puzzle5dFastener, Puzzle5dGripTemplate, Puzzle5dKindCompatibility, Puzzle5dPart, Puzzle5dPartAnchor, Puzzle5dRepresentation};

fn decode<T: semio_framework_value::FromValue>(value: serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("decodes")
}

fn encode<T: semio_framework_value::ToValue>(value: &T) -> serde_json::Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(value)).expect("encodes")
}

#[test]
fn fastener_defaults_include_diagram_xy() {
    let fastener: Puzzle5dFastener = decode(serde_json::json!({
        "id": "f1",
        "source": "p1:g0",
        "target": "p2:g0"
    }));
    assert_eq!(fastener.gap, 0.0);
    assert_eq!(fastener.x, 0.0);
    assert_eq!(fastener.y, 0.0);
    assert_eq!(fastener.rotation, 0.0);
}

#[test]
fn fastener_round_trips_eight_transform_params() {
    let fastener = Puzzle5dFastener { id: "f1".into(), source: "p1:g0".into(), target: "p2:g0".into(), fastener_kind: Some("fk".into()), gap: 1.0, shift: 2.0, rise: 3.0, rotation: 4.0, turn: 5.0, tilt: 6.0, x: 7.0, y: 8.0 };
    let value = encode(&fastener);
    assert_eq!(value["x"], 7.0);
    assert_eq!(value["y"], 8.0);
    let back: Puzzle5dFastener = decode(value);
    assert_eq!(back, fastener);
}

#[test]
fn part_anchor_defaults_to_fixed() {
    let part: Puzzle5dPart = decode(serde_json::json!({ "id": "p1" }));
    assert_eq!(part.anchor, Puzzle5dPartAnchor::Fixed);
    let derived: Puzzle5dPart = decode(serde_json::json!({ "id": "p2", "anchor": "derived" }));
    assert_eq!(derived.anchor, Puzzle5dPartAnchor::Derived);
}

#[test]
fn kind_compatibility_unifies_important_and_specificity() {
    let row: Puzzle5dKindCompatibility = decode(serde_json::json!({
        "source": "a",
        "target": "b",
        "bidirectional": true,
        "important": true,
        "specificity": "grip"
    }));
    assert!(row.important);
    assert_eq!(row.specificity, Puzzle5dCompatSpecificity::Grip);
    let sparse: Puzzle5dKindCompatibility = decode(serde_json::json!({
        "source": "a",
        "target": "b"
    }));
    assert!(!sparse.important);
    assert_eq!(sparse.specificity, Puzzle5dCompatSpecificity::General);
}

#[test]
fn catalog_part_kind_carries_representations_and_grip_templates() {
    let kind = Puzzle5dCatalogPartKind {
        id: "hex".into(),
        name: "Hex".into(),
        label: "Hex".into(),
        description: "cut".into(),
        icon: "hexagon".into(),
        image: "".into(),
        unit: "m".into(),
        is_abstract: false,
        base_kinds: vec!["solid".into()],
        presentation_2d: None,
        presentation_3d: None,
        block_source: None,
        representations: vec![Puzzle5dRepresentation { id: "lod0".into(), name: "mesh".into(), url: "/mesh/hex.glb".into(), mime: "model/gltf-binary".into(), tags: vec!["mesh".into()], lod: Some("0".into()), description: "".into(), attributes: Vec::new() }],
        grips: vec![Puzzle5dGripTemplate {
            id: "g0".into(),
            name: "north".into(),
            label: "N".into(),
            grip_kind: Some("b-l".into()),
            point: [1.0, 2.0, 3.0],
            direction: [0.0, 1.0, 0.0],
            t: Some(0.25),
            mandatory: Some(true),
            radius: Some(0.36),
            ..Default::default()
        }],
        attributes: vec![Puzzle5dAttribute { id: "a1".into(), key: "material".into(), value: "concrete".into(), definition: None }],
        authors: vec![Puzzle5dAuthor { id: "u1".into(), name: "Ada".into(), email: Some("ada@semio.tech".into()), role: Some("author".into()), rank: Some(1) }],
    };
    let value = encode(&kind);
    assert_eq!(value["abstract"], false);
    assert_eq!(value["representations"][0]["url"], "/mesh/hex.glb");
    assert_eq!(value["grips"][0]["point"], serde_json::json!([1.0, 2.0, 3.0]));
    let back: Puzzle5dCatalogPartKind = decode(value);
    assert_eq!(back.grips[0].direction, [0.0, 1.0, 0.0]);
    assert_eq!(back.authors[0].name, "Ada");
}

#[test]
fn grip_template_keeps_asymmetric_planar_and_spatial_fields() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🔨️modules/♻️rewriting/🧪️tests/🔣️grip-geometry.json")).unwrap();
    let template: Puzzle5dGripTemplate = decode(fixture["template"].clone());
    assert_eq!(template.angle_2d, Some(0.25));
    assert_eq!(template.radius_2d, Some(4.0));
    assert_eq!(template.radius, Some(0.75));
    assert_eq!(template.t, Some(0.9));
    let reopened: Puzzle5dGripTemplate = decode(encode(&template));
    assert_eq!(reopened, template);
}

#[test]
fn grip_template_direction_defaults_to_positive_z() {
    let template: Puzzle5dGripTemplate = decode(serde_json::json!({ "id": "g0" }));
    assert_eq!(template.direction, [0.0, 0.0, 1.0]);
}

#[test]
fn catalog_grip_kind_is_port_like() {
    let kind = Puzzle5dCatalogGripKind {
        id: "b-l".into(),
        name: "socket".into(),
        code: Some("BL".into()),
        label: Some("Long".into()),
        order: Some(1),
        compatible_with: vec!["b-l".into(), "b-s".into()],
        description: "long bond".into(),
        icon: "link".into(),
        color: "hsl(206 52% 48%)".into(),
        default_rope_kind: "cable.link".into(),
    };
    let value = encode(&kind);
    assert_eq!(value["compatibleWith"], serde_json::json!(["b-l", "b-s"]));
    let back: Puzzle5dCatalogGripKind = decode(value);
    assert_eq!(back.order, Some(1));
}

#[test]
fn grip_kind_name_survives_typed_catalog_split_and_reopen() {
    use crate::standards::v1::subsets::any::schema::kind_catalogs::{grip_kind_extra_from_grip_kind, grip_kind_from_parts, kit_type_from_grip_kind};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔣️grip-name.json")).unwrap();
    let kind: Puzzle5dCatalogGripKind = decode(fixture["kind"].clone());
    assert_eq!(kind.name, fixture["expectedName"].as_str().unwrap());
    let child = kit_type_from_grip_kind(&kind);
    let extra = grip_kind_extra_from_grip_kind(&kind);
    assert_eq!(child.name, kind.name);
    assert_eq!(grip_kind_from_parts(&child, &extra), kind);
    assert_eq!(decode::<Puzzle5dCatalogGripKind>(encode(&kind)), kind);
}

#[test]
fn editor_and_viewer_share_authored_board_glyphs_and_grip_kinds() {
    use crate::editor::puzzle5d::{config::Puzzle5dRuntime, entities::{Puzzle5dDocument, puzzle5d_document_from_snapshot, puzzle5d_snapshot_from_document}, view::Puzzle5dScene};
    use crate::editor::puzzle5d::modes::edit::windows::board2d::puzzle5d_board_scene;
    use crate::viewer::puzzle5d::modes::view::windows::board2d::board_scene;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("board-view-parity.json")).unwrap();
    let document: Puzzle5dDocument = semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let snapshot = puzzle5d_snapshot_from_document(&document).unwrap();
    let projected = puzzle5d_document_from_snapshot(&snapshot).unwrap();
    let editor = puzzle5d_board_scene(&Puzzle5dScene { document: projected, runtime: Puzzle5dRuntime::default(), active_utility: "select".into(), interaction: Default::default() });
    let viewer = board_scene(&snapshot);
    let editor_rows: serde_json::Value = serde_json::from_str(&editor.snapshot_json).unwrap();
    let viewer_rows: serde_json::Value = serde_json::from_str(&viewer.snapshot_json).unwrap();
    let editor_glyphs: serde_json::Value = serde_json::from_str(&editor.glyph_catalogs_json).unwrap();
    let viewer_glyphs: serde_json::Value = serde_json::from_str(&viewer.glyph_catalogs_json).unwrap();
    assert_eq!(viewer_rows["nodes"][0]["handles"], editor_rows["nodes"][0]["handles"]);
    assert_eq!(viewer_rows["meta"]["kindCatalogs"], editor_rows["meta"]["kindCatalogs"]);
    assert_eq!(viewer_glyphs, editor_glyphs);
    assert_eq!(viewer_rows["nodes"][0]["handles"][0]["handleKind"], fixture["expected"]["handleKinds"][0]);
    assert_eq!(viewer_rows["nodes"][0]["handles"][1]["handleKind"], fixture["expected"]["handleKinds"][1]);
    assert_eq!(viewer_glyphs["nodeKinds"][1]["color"], fixture["expected"]["partColor"]);
    assert_eq!(viewer_glyphs["nodeKinds"][1]["iconKind"], fixture["expected"]["partIcon"]);
    assert_eq!(viewer_glyphs["edgeKinds"][0]["id"], fixture["expected"]["fastenerKind"]);
    assert_eq!(viewer_glyphs["wireKinds"][0]["id"], fixture["expected"]["ropeKind"]);
    assert!(!viewer.interactive && !viewer.selectable_nodes && !viewer.selectable_edges && !viewer.selectable_handles);
    assert!(editor.interactive);
}
