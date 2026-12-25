//! ➕️ The extended entities and the preserved objects, against the committed neutral fixture and the
//! independent `acadrust` codec.
use super::*;
use acadrust::entities::EntityType;
use acadrust::types::{DxfVersion, Vector3};
use semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::{decode_dwg, decode_dwg_with_notices};
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgOpaqueReason};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgObjectCategory;

const FIXTURE: &str = include_str!("../🧫️fixtures/➕️extended/🔣️.json");

fn entity(handle: u64, type_code: u16, class_name: &str, owner: Option<u64>, body: DwgEntityBody) -> DwgLogicalObject {
    DwgLogicalObject { handle, type_code, class_name: class_name.into(), category: DwgObjectCategory::Entity, owner_handle: owner, body: Some(DwgLogicalObjectBody::Entity(body)), ..Default::default() }
}

fn parse(case: &serde_json::Value) -> DwgEntityBody {
    semio_framework_pack_json::from_json_str(&case["body"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{}: {error:?}", case["className"]))
}

/// 🏗️ An empty drawing whose model space holds every fixture case; returns the model-space objects.
fn fixture_snapshot() -> (DwgSnapshot, Vec<DwgLogicalObject>) {
    let mut snapshot = DwgSnapshot::from_drawing(&DwgDrawing::default()).expect("empty drawing");
    let layer = snapshot.drawing.layer_zero_handle().expect("layer 0");
    let text_style = snapshot.header.relations.text_style;
    let dimension_style = snapshot.header.relations.dimension_style;
    let block = snapshot.header.relations.paper_space_block_record;
    let mut next = snapshot.drawing.handle_seed().max(snapshot.header.relations.handle_seed);
    let mut allocate = || {
        next += 1;
        next
    };
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    let (mut owned, mut added) = (Vec::new(), Vec::new());
    for case in fixture["cases"].as_array().expect("cases") {
        let mut body = parse(case);
        body.common_mut().layer_handle = layer;
        let handle = allocate();
        let mut children = Vec::new();
        match &mut body {
            DwgEntityBody::Attribute(value) | DwgEntityBody::AttributeDefinition(value) => value.style_handle = text_style,
            DwgEntityBody::MText(value) => value.style_handle = text_style,
            DwgEntityBody::MInsert(value) => value.insert.block_header_handle = block,
            DwgEntityBody::Leader(value) => value.dimension_style_handle = dimension_style,
            DwgEntityBody::DimensionLinear(value) => value.dimension.dimension_style_handle = dimension_style,
            DwgEntityBody::DimensionAligned(value) => value.dimension.dimension_style_handle = dimension_style,
            DwgEntityBody::DimensionAngular3Point(value) => value.dimension.dimension_style_handle = dimension_style,
            DwgEntityBody::DimensionAngular2Line(value) => value.dimension.dimension_style_handle = dimension_style,
            DwgEntityBody::DimensionRadius(value) | DwgEntityBody::DimensionDiameter(value) => value.dimension.dimension_style_handle = dimension_style,
            DwgEntityBody::DimensionOrdinate(value) => value.dimension.dimension_style_handle = dimension_style,
            DwgEntityBody::Polyline2d(value) => {
                for child in case["children"].as_array().expect("vertices") {
                    let mut vertex = parse(child);
                    vertex.common_mut().layer_handle = layer;
                    vertex.common_mut().mode = semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityMode::ExplicitOwner;
                    let child_handle = allocate();
                    value.vertex_handles.push(child_handle);
                    children.push(entity(child_handle, 10, "VERTEX_2D", Some(handle), vertex));
                }
                value.sequence_end_handle = allocate();
                let mut common = value.common.clone();
                common.mode = semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityMode::ExplicitOwner;
                children.push(entity(value.sequence_end_handle, 6, "SEQEND", Some(handle), DwgEntityBody::SequenceEnd(semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgSequenceEndEntity { common })));
            }
            _ => {}
        }
        owned.push(handle);
        added.push(entity(handle, case["typeCode"].as_u64().expect("type") as u16, case["className"].as_str().expect("class"), None, body));
        added.append(&mut children);
    }
    for object in &mut snapshot.drawing.objects {
        if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(header))) = &mut object.body {
            if header.common.name == "*Model_Space" {
                header.owned_entity_handles.extend(&owned);
            }
        }
    }
    snapshot.drawing.objects.extend(added.iter().cloned());
    snapshot.header.relations.handle_seed = next + 1;
    snapshot.auxiliary_header.handle_seed = next + 1;
    (snapshot, added)
}

fn by_handle<'a>(snapshot: &'a DwgSnapshot, handle: u64) -> &'a DwgLogicalObject {
    snapshot.drawing.objects.iter().find(|object| object.handle == handle).unwrap_or_else(|| panic!("object {handle:#x} survives"))
}

#[test]
fn every_extended_entity_round_trips_typed() {
    let (snapshot, added) = fixture_snapshot();
    let bytes = encode_dwg(&snapshot).expect("write");
    let (read, notices) = decode_dwg_with_notices(&bytes).expect("read");
    assert_eq!(notices, Vec::new());
    for object in &added {
        assert_eq!(by_handle(&read, object.handle).body, object.body, "{}", object.class_name);
    }
    assert_eq!(encode_dwg(&read).expect("rewrite"), encode_dwg(&decode_dwg(&encode_dwg(&read).expect("rewrite")).expect("reread")).expect("again"), "writing is stable");
}

fn acadrust_read(bytes: &[u8]) -> acadrust::CadDocument {
    acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes.to_vec())).read().expect("acadrust reads the DWG")
}

#[test]
fn acadrust_reads_the_extended_entities_this_subset_writes() {
    let (snapshot, _) = fixture_snapshot();
    let document = acadrust_read(&encode_dwg(&snapshot).expect("write"));
    let mut seen = std::collections::BTreeMap::<&str, usize>::new();
    for entity in document.entities() {
        let kind = match entity {
            EntityType::MText(value) => {
                assert_eq!((value.value.as_str(), value.height, value.rectangle_width), ("{\\fArial;Grundriss}\\PErdgeschoss", 2.5, 40.0));
                "mtext"
            }
            EntityType::Solid(_) => "solid",
            EntityType::Hatch(value) => {
                assert!(!value.paths.is_empty());
                assert_eq!(value.seed_points.len(), 1);
                "hatch"
            }
            EntityType::Polyline2D(value) => {
                assert_eq!(value.vertices.len(), 3);
                "polyline2d"
            }
            EntityType::AttributeDefinition(value) => {
                assert_eq!((value.tag.as_str(), value.prompt.as_str()), ("ROOM", "Raum"));
                "attdef"
            }
            EntityType::AttributeEntity(value) => {
                assert_eq!((value.tag.as_str(), value.value.as_str()), ("ROOM", "R-101"));
                "attrib"
            }
            EntityType::Dimension(_) => "dimension",
            EntityType::Leader(value) => {
                assert_eq!(value.vertices.len(), 3);
                "leader"
            }
            EntityType::Ray(value) => {
                assert_eq!(value.direction.y, 1.0);
                "ray"
            }
            EntityType::XLine(_) => "xline",
            EntityType::Insert(value) => {
                assert_eq!((value.column_count, value.row_count, value.column_spacing), (3, 2, 5.0));
                "minsert"
            }
            _ => "other",
        };
        *seen.entry(kind).or_default() += 1;
    }
    seen.remove("other");
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![("attdef", 1), ("attrib", 1), ("dimension", 7), ("hatch", 3), ("leader", 1), ("minsert", 1), ("mtext", 1), ("polyline2d", 1), ("ray", 1), ("solid", 2), ("xline", 1)]);
}

#[test]
fn this_subset_reads_what_acadrust_writes_and_keeps_what_it_does_not_model() {
    use acadrust::entities::{MText, Ray, Solid, Tolerance, XLine};
    let v3 = |x, y, z| Vector3 { x, y, z };
    for version in [DxfVersion::AC1024, DxfVersion::AC1027, DxfVersion::AC1032] {
        let mut document = acadrust::CadDocument::new();
        document.version = version;
        let mut mtext = MText::new();
        mtext.value = "Schnitt A-A".into();
        mtext.insertion_point = v3(1.0, 2.0, 0.0);
        mtext.height = 3.5;
        document.add_entity(EntityType::MText(mtext)).expect("mtext");
        document.add_entity(EntityType::Solid(Solid::new(v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(1.0, 1.0, 0.0)))).expect("solid");
        document.add_entity(EntityType::Ray(Ray::new(v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0)))).expect("ray");
        document.add_entity(EntityType::XLine(XLine::new(v3(0.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)))).expect("xline");
        document.add_entity(EntityType::Tolerance(Tolerance::new())).expect("tolerance");
        let bytes = acadrust::DwgWriter::write_to_vec(&document).expect("acadrust writes the DWG");
        let (snapshot, notices) = decode_dwg_with_notices(&bytes).unwrap_or_else(|error| panic!("{version:?}: {error}"));
        let bodies: Vec<&DwgEntityBody> = snapshot.drawing.objects.iter().filter_map(|object| match object.body.as_ref()? {
            DwgLogicalObjectBody::Entity(body) => Some(body),
            _ => None,
        }).collect();
        let text = bodies.iter().find_map(|body| match body {
            DwgEntityBody::MText(value) => Some(value),
            _ => None,
        });
        assert_eq!(text.map(|value| (value.value.as_str(), value.height)), Some(("Schnitt A-A", 3.5)), "{version:?}: {notices:?}");
        for (name, present) in [("solid", bodies.iter().any(|body| matches!(body, DwgEntityBody::Solid(_)))), ("ray", bodies.iter().any(|body| matches!(body, DwgEntityBody::Ray(_)))), ("xline", bodies.iter().any(|body| matches!(body, DwgEntityBody::XLine(_))))] {
            assert!(present, "{version:?}: {name}: {notices:?}");
        }
        let tolerance = notices.iter().find(|notice| notice.class_name == "TOLERANCE").unwrap_or_else(|| panic!("{version:?}: TOLERANCE is reported: {notices:?}"));
        assert_eq!(tolerance.reason, DwgOpaqueReason::UnsupportedContent);
        let preserved = version == DxfVersion::AC1024;
        assert_eq!(tolerance.not_loaded, !preserved, "{version:?}: only AC1024 bits fit the written layout");
        let written = encode_dwg(&snapshot).unwrap_or_else(|error| panic!("{version:?}: {error}"));
        let (reread, again) = decode_dwg_with_notices(&written).expect("reread");
        if preserved {
            let common = bodies.iter().find_map(|body| match body {
                DwgEntityBody::Opaque(value) => Some(&value.common),
                _ => None,
            }).expect("preserved entity keeps its common data");
            assert_eq!(common.layer_handle, snapshot.drawing.layer_zero_handle().expect("layer 0"));
            assert!(again.iter().any(|notice| notice.handle == tolerance.handle), "{again:?}");
            assert_eq!(by_handle(&reread, tolerance.handle), by_handle(&snapshot, tolerance.handle));
            assert!(acadrust_read(&written).entities().any(|entity| matches!(entity, EntityType::Tolerance(_))), "acadrust still finds the preserved tolerance");
        } else {
            assert!(semio_s_artifact_stdio_dwg_snapshot_objects::dwg_notices(&snapshot.drawing.objects).is_empty(), "{version:?}: no foreign bits are kept");
            assert!(reread.drawing.objects.iter().all(|object| object.handle != tolerance.handle), "{version:?}");
            assert!(!reread.not_loaded().is_empty(), "{version:?}: the copy stays marked");
        }
    }
}

#[test]
fn damaged_input_never_panics() {
    let (snapshot, _) = fixture_snapshot();
    let bytes = encode_dwg(&snapshot).expect("write");
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut random = move |bound: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % bound.max(1) as u64) as usize
    };
    for length in (0..bytes.len()).step_by(bytes.len() / 37 + 1) {
        let _ = decode_dwg(&bytes[..length]);
    }
    for _ in 0..200 {
        let mut damaged = bytes.clone();
        for _ in 0..1 + random(8) {
            let at = random(damaged.len());
            damaged[at] ^= 1 << random(8);
        }
        let _ = decode_dwg(&damaged);
    }
}

#[test]
fn a_damaged_object_record_leaves_the_rest_of_the_file_intact() {
    use semio_s_artifact_stdio_dwg_write_objects::standards::v_ac1024::subsets::any::io::export::objects::materialize_r2010_objects;
    let (snapshot, added) = fixture_snapshot();
    let (mut section, pairs) = materialize_r2010_objects(&snapshot.drawing.objects).expect("objects");
    let victim = added[0].handle;
    let address = pairs.iter().find(|(handle, _)| *handle == victim).expect("victim").1;
    section[address + 12] ^= 0xff;
    let layout = semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DwgObjectLayout::R2010;
    assert!(semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::DwgObjectRecordFrame::open(layout, &section, victim, address).is_err());
}
