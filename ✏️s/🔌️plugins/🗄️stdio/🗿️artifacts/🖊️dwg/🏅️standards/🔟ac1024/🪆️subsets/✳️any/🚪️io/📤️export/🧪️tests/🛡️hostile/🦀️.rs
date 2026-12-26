//! 🛡️ Malformed lengths, unusual but valid object states and lost records, with the committed neutral
//! fixture: errors instead of panics, and nothing changed silently on save.
use super::*;
use semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg_with_notices;
use semio_s_artifact_stdio_dwg_read_objects::standards::v_ac1024::subsets::any::io::import::objects::prune::prune_dropped_references;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::DwgBitReader;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody, DwgNotice};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgEntityColorKind, DwgEntityCommon, DwgEntityMode, DwgInsertEntity, DwgMInsertEntity, DwgOpaqueReason, DwgVertex2dEntity};
use semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::{DwgExtendedEntityData, DwgObjectCategory, DwgXRecordValue};

const FIXTURE: &str = include_str!("../🧫️fixtures/🛡️hostile/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture")
}

fn empty() -> DwgSnapshot {
    DwgSnapshot::from_drawing(&DwgDrawing::default()).expect("empty drawing")
}

fn read(snapshot: &DwgSnapshot) -> DwgSnapshot {
    let (read, notices) = decode_dwg_with_notices(&encode_dwg(snapshot).expect("write")).expect("read");
    assert_eq!(notices, Vec::new());
    read
}

fn by_handle(snapshot: &DwgSnapshot, handle: u64) -> &DwgLogicalObject {
    snapshot.drawing.objects.iter().find(|object| object.handle == handle).unwrap_or_else(|| panic!("object {handle:#x}"))
}

/// ➕️ Appends a model-space entity and returns its handle.
fn add(snapshot: &mut DwgSnapshot, type_code: u16, class_name: &str, mut body: DwgEntityBody) -> u64 {
    let handle = snapshot.drawing.handle_seed().max(snapshot.header.relations.handle_seed);
    let layer = snapshot.drawing.layer_zero_handle().expect("layer 0");
    let common = body.common_mut();
    (common.mode, common.layer_handle) = (DwgEntityMode::ModelSpace, layer);
    snapshot.drawing.objects.push(DwgLogicalObject { handle, type_code, class_name: class_name.into(), category: DwgObjectCategory::Entity, body: Some(DwgLogicalObjectBody::Entity(body)), ..Default::default() });
    snapshot.header.relations.handle_seed = handle + 2;
    snapshot.auxiliary_header.handle_seed = handle + 2;
    handle
}

fn insert(block: u64, sequence_end: Option<u64>) -> DwgInsertEntity {
    DwgInsertEntity { common: DwgEntityCommon::default(), insertion: vec![0.0; 3], scale: vec![1.0; 3], rotation: 0.0, extrusion: vec![0.0, 0.0, 1.0], block_header_handle: block, attribute_handles: Vec::new(), sequence_end_handle: sequence_end }
}

#[test]
fn overlong_variable_length_values_are_errors() {
    let fixture = fixture();
    let bytes = |case: &serde_json::Value| case["bytes"].as_array().expect("bytes").iter().map(|byte| byte.as_u64().expect("byte") as u8).collect::<Vec<_>>();
    for case in fixture["modularShorts"].as_array().expect("shorts") {
        assert_eq!(DwgBitReader::new(&bytes(case)).read_ms().ok().map(u64::from), case["value"].as_u64(), "{case}");
    }
    for case in fixture["handles"].as_array().expect("handles") {
        assert_eq!(DwgBitReader::new(&bytes(case)).read_handle().ok().map(|handle| handle.1), case["value"].as_u64(), "{case}");
    }
}

#[test]
fn any_reactors_and_extension_dictionary_are_written_and_read_again() {
    let mut snapshot = empty();
    let dictionary = snapshot.header.relations.named_objects_dictionary;
    for object in &mut snapshot.drawing.objects {
        object.reactor_handles = vec![0, object.handle];
        object.extension_dictionary_handle = object.extension_dictionary_handle.is_none().then_some(dictionary);
    }
    let read = read(&snapshot);
    for object in &snapshot.drawing.objects {
        let other = by_handle(&read, object.handle);
        assert_eq!((&other.reactor_handles, other.extension_dictionary_handle, &other.body), (&object.reactor_handles, object.extension_dictionary_handle, &object.body), "{} {:#x}", object.class_name, object.handle);
    }
}

#[test]
fn values_the_format_cannot_hold_are_refused_and_long_sections_grow() {
    let fixture = fixture();
    let mut snapshot = empty();
    snapshot.summary.title = "T".repeat(fixture["longSummaryTitleLength"].as_u64().expect("length") as usize);
    assert_eq!(read(&snapshot).summary, snapshot.summary);
    let length = fixture["overlongExtendedBinaryBytes"].as_u64().expect("length") as usize;
    snapshot.drawing.objects[0].extended_data = vec![DwgExtendedEntityData { application_handle: 1, values: vec![DwgXRecordValue::Binary { group_code: 1004, octets: vec![0; length] }] }];
    assert!(encode_dwg(&snapshot).is_err());
}

#[test]
fn a_sequence_end_without_attributes_and_a_true_colour_without_rgb_survive() {
    let mut snapshot = empty();
    let block = snapshot.header.relations.paper_space_block_record;
    let end = snapshot.drawing.handle_seed().max(snapshot.header.relations.handle_seed) + 100;
    let mut plain = insert(block, Some(end));
    (plain.common.color.kind, plain.common.color.index) = (DwgEntityColorKind::TrueColor, 7);
    let single = add(&mut snapshot, 7, "INSERT", DwgEntityBody::Insert(plain));
    let array = add(&mut snapshot, 8, "MINSERT", DwgEntityBody::MInsert(DwgMInsertEntity { insert: insert(block, Some(end)), columns: 2, rows: 2, column_spacing: 1.0, row_spacing: 1.0 }));
    let read = read(&snapshot);
    for handle in [single, array] {
        assert_eq!(by_handle(&read, handle).body, by_handle(&snapshot, handle).body);
    }
}

#[test]
fn a_negative_vertex_width_is_refused() {
    let mut snapshot = empty();
    add(&mut snapshot, 10, "VERTEX_2D", DwgEntityBody::Vertex2d(DwgVertex2dEntity { point: vec![0.0; 3], start_width: -1.0, end_width: 2.0, ..Default::default() }));
    assert!(encode_dwg(&snapshot).is_err());
}

#[test]
fn lost_records_leave_no_reference_behind() {
    let mut snapshot = empty();
    let block = snapshot.header.relations.paper_space_block_record;
    let dictionary = snapshot.header.relations.multiline_style_dictionary;
    let dependent = add(&mut snapshot, 7, "INSERT", DwgEntityBody::Insert(insert(block, None)));
    let dropped = std::collections::BTreeSet::from([block, dictionary]);
    snapshot.drawing.objects.retain(|object| !dropped.contains(&object.handle));
    let mut lost: Vec<DwgNotice> = dropped.iter().map(|handle| DwgNotice { handle: *handle, class_name: String::new(), reason: DwgOpaqueReason::Damaged, detail: String::new(), not_loaded: true }).collect();
    prune_dropped_references(&mut snapshot.drawing.objects, dropped.clone(), &mut lost);
    assert!(lost.iter().any(|notice| notice.handle == dependent && notice.not_loaded));
    for object in &snapshot.drawing.objects {
        assert_ne!(object.handle, dependent);
        assert!(object.owner_handle.is_none_or(|owner| !dropped.contains(&owner)));
        if let Some(DwgLogicalObjectBody::Dictionary(body)) = &object.body {
            assert!(body.entries.iter().all(|entry| !dropped.contains(&entry.handle)));
        }
    }
    encode_dwg(&snapshot).expect("write");
}
