use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables;
use semio_s_artifact_stdio_dwg_snapshot_drawing::standards::v_ac1024::subsets::any::schema::snapshot::drawing::DwgLogicalDrawing;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::*;
use serde_json::Value;

use crate::scene::{DwgScene, DwgSceneItem, DwgSpace};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures")
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("numbers").iter().map(|value| value.as_f64().expect("number")).collect()
}

fn close(actual: &[f64], expected: &[f64]) {
    assert!(actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{actual:?} != {expected:?}");
}

fn object(handle: u64, body: DwgLogicalObjectBody) -> DwgLogicalObject {
    DwgLogicalObject { handle, body: Some(body), ..Default::default() }
}

fn entity(handle: u64, owner: Option<u64>, body: DwgEntityBody) -> DwgLogicalObject {
    DwgLogicalObject { owner_handle: owner, ..object(handle, DwgLogicalObjectBody::Entity(body)) }
}

fn layer(handle: u64, name: &str, off: bool, frozen: bool) -> DwgLogicalObject {
    object(handle, DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(DwgLayerTableRecord { common: DwgTableRecordCommon { name: name.into(), ..Default::default() }, off, frozen, plottable: true, lineweight: 31, ..Default::default() })))
}

fn dashed(handle: u64) -> DwgLogicalObject {
    object(handle, DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Linetype(DwgLinetypeTableRecord { dashes: [0.5, -0.25].map(|length| DwgLinetypeDash { length, ..Default::default() }).to_vec(), ..Default::default() })))
}

fn block(handle: u64, name: &str, members: &[u64]) -> DwgLogicalObject {
    object(handle, DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(DwgBlockHeaderTableRecord { common: DwgTableRecordCommon { name: name.into(), ..Default::default() }, owned_entity_handles: members.to_vec(), ..Default::default() })))
}

fn common(layer: u64, mode: DwgEntityMode) -> DwgEntityCommon {
    DwgEntityCommon { mode, color: DwgEntityColor { kind: DwgEntityColorKind::ByLayer, index: 256, ..Default::default() }, linetype_scale: 1.0, lineweight: 29, layer_handle: layer, ..Default::default() }
}

fn scene(objects: Vec<DwgLogicalObject>, header: &DwgHeaderVariables, space: DwgSpace) -> DwgScene {
    DwgScene::build(&DwgLogicalDrawing { objects, ..Default::default() }, header, space)
}

fn model(objects: Vec<DwgLogicalObject>) -> DwgScene {
    scene(objects, &DwgHeaderVariables::default(), DwgSpace::Model)
}

#[test]
fn an_insert_on_an_off_layer_still_passes_its_by_block_properties_on() {
    let expected = &fixture()["insertOnHiddenLayer"];
    for frozen in [false, true] {
        let mut member = common(12, DwgEntityMode::ExplicitOwner);
        (member.color.kind, member.linetype, member.lineweight) = (DwgEntityColorKind::ByBlock, DwgEntityReferenceMode::ByBlock, 30);
        let mut own = common(11, DwgEntityMode::ModelSpace);
        own.color = DwgEntityColor { kind: DwgEntityColorKind::Index, index: 1, ..Default::default() };
        (own.linetype, own.linetype_handle, own.lineweight) = (DwgEntityReferenceMode::Explicit, Some(20), 11);
        let scene = model(vec![
            block(1, "*Model_Space", &[100]),
            block(3, "PART", &[200]),
            layer(11, "hidden", !frozen, frozen),
            layer(12, "seen", false, false),
            dashed(20),
            entity(100, None, DwgEntityBody::Insert(DwgInsertEntity { common: own, insertion: vec![0.0; 3], scale: vec![1.0; 3], extrusion: vec![0.0, 0.0, 1.0], block_header_handle: 3, ..Default::default() })),
            entity(200, Some(3), DwgEntityBody::Line(DwgLineEntity { common: member, start: vec![0.0; 3], end: vec![10.0, 0.0, 0.0], extrusion: vec![0.0, 0.0, 1.0], ..Default::default() })),
        ]);
        if frozen {
            assert!(scene.items().is_empty());
            continue;
        }
        let [item] = scene.items() else { panic!("one item: {:?}", scene.items()) };
        close(&item.color, &numbers(&expected["color"]));
        close(&[item.width], &[expected["width"].as_f64().expect("width")]);
        close(&item.dashes, &numbers(&expected["dashes"]));
    }
}

#[test]
fn polyline_widths_follow_the_fixture_with_and_without_fill() {
    for case in fixture()["polylineWidths"].as_array().expect("cases") {
        for fill in [true, false] {
            let vertices = case["vertices"].as_array().expect("vertices").iter().map(|row| {
                let row = numbers(row);
                DwgLwPolylineVertex { point: row[..2].to_vec(), start_width: Some(row[2]), end_width: Some(row[3]), ..Default::default() }
            });
            let polyline = DwgLwPolylineEntity { common: common(10, DwgEntityMode::ModelSpace), constant_width: case["constant"].as_f64(), extrusion: vec![0.0, 0.0, 1.0], vertices: vertices.collect(), ..Default::default() };
            let mut header = DwgHeaderVariables::default();
            (header.scalars.linetype_scale, header.modes.fill_mode) = (1.0, fill);
            let scene = scene(vec![block(1, "*Model_Space", &[100]), layer(10, "0", false, false), entity(100, None, DwgEntityBody::LwPolyline(polyline))], &header, DwgSpace::Model);
            let [item] = scene.items() else { panic!("one item: {:?}", scene.items()) };
            close(&item.bounds, &numbers(&case["bounds"]));
            assert_eq!((item.fill.is_some(), item.stroke), (fill, !fill), "{case}");
        }
    }
}

#[test]
fn paper_space_linetype_scaling_keeps_dashes_constant_on_paper() {
    for case in fixture()["viewportDashes"].as_array().expect("cases") {
        let mut header = DwgHeaderVariables::default();
        (header.scalars.linetype_scale, header.modes.fill_mode) = (1.0, true);
        header.modes.paper_space_linetype_scale = case["paperSpaceScaling"].as_bool().expect("flag");
        let mut dashed_common = common(10, DwgEntityMode::ModelSpace);
        (dashed_common.linetype, dashed_common.linetype_handle) = (DwgEntityReferenceMode::Explicit, Some(20));
        let viewport = DwgViewportEntity { common: common(10, DwgEntityMode::PaperSpace), center: vec![0.0; 3], width: 20.0, height: 10.0, view_height: 100.0, view_direction: vec![0.0, 0.0, 1.0], view_target: vec![0.0; 3], view_center: vec![0.0; 2], ..Default::default() };
        let objects = vec![
            block(1, "*Model_Space", &[100]),
            block(2, "*Paper_Space", &[299, 300]),
            layer(10, "0", false, false),
            dashed(20),
            entity(100, None, DwgEntityBody::Line(DwgLineEntity { common: dashed_common, start: vec![0.0; 3], end: vec![50.0, 0.0, 0.0], extrusion: vec![0.0, 0.0, 1.0], ..Default::default() })),
            entity(299, None, DwgEntityBody::Viewport(DwgViewportEntity { common: common(10, DwgEntityMode::PaperSpace), ..Default::default() })),
            entity(300, None, DwgEntityBody::Viewport(viewport)),
        ];
        let scene = scene(objects, &header, DwgSpace::Layout(2));
        let line: &DwgSceneItem = scene.items().iter().find(|item| item.source == 100).expect("line through the viewport");
        close(&line.dashes, &numbers(&case["runs"]));
    }
}

#[test]
fn backward_text_keeps_the_slant_of_its_glyphs() {
    for generation in [0, 2, 4, 6] {
        let text = DwgTextEntity { common: common(10, DwgEntityMode::ModelSpace), insertion: vec![0.0; 2], extrusion: vec![0.0, 0.0, 1.0], height: 1.0, width_factor: 1.0, oblique_angle: 0.3, generation, value: "A".into(), ..Default::default() };
        let scene = model(vec![block(1, "*Model_Space", &[100]), layer(10, "0", false, false), entity(100, None, DwgEntityBody::Text(text))]);
        let placed = &scene.items()[0].texts[0];
        assert!((placed.oblique - 0.3).abs() < 1e-9, "generation {generation}: {}", placed.oblique);
        assert_eq!(placed.mirrored, generation == 2 || generation == 4);
    }
}
