use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::energy_envelope::{Boundary, SurfaceKind};
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::Note;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_curtain_walls::standards::v1::subsets::any::io::export::holders::{holder_of, layers_of, Holder};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::energy_envelope::EnvelopeSpace;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::gbxml::codec::{attr, element, leaf, number, quantity};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_curtain_walls::standards::v1::subsets::any::io::export::gbxml::geometry::{area as polygon_area, offset_in, rect_in, round9, turned, Frame, Rect, P3};
#[allow(unused_imports)]
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
#[allow(unused_imports)]
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
#[allow(unused_imports)]
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
#[allow(unused_imports)]
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
#[allow(unused_imports)]
use std::collections::{BTreeMap, BTreeSet};
use semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml::{Plan, plan_of, Names, surface_type, exposed_to_sun, export_gbxml, OpeningRow, SurfaceRow, StagedGbxml, export_table};
use semio_s_artifact_bim_model_curtain_walls::standards::v1::subsets::any::io::export::gbxml::geometry;
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::energy_envelope::EnvelopeSurface;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

static BOX: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🌡️energy-envelope/🏠️box/📸️snapshot/🔣️.json"));
static ZONING: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🌡️energy-envelope/🏘️zoning/📸️snapshot/🔣️.json"));
static ROOFED: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🚪️energy/🏠️room/📸️snapshot/🔣️.json"));
static STACK: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🌡️energy-envelope/🧱️stack/📸️snapshot/🔣️.json"));
static CONTROL: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🌡️energy-envelope/🏠️box/🎚️io-control/🔣️.json"));

fn expected() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../../../🚪️io/📤️export/🌿️gbxml/🧫️fixtures/🔣️.json")).expect("the expected notes")
}

fn expected_notes(case: &str) -> Vec<Note> {
    let rows: Vec<(String, String)> = serde_json::from_value(expected()["notes"][case].clone()).expect("the notes of the case");
    rows.into_iter().map(|(code, subject)| Note::new(&code).arg(subject)).collect()
}

fn load(text: &str) -> ModelSnapshot {
    from_json_str(text, JsonMemberPolicy::Reject).expect("the committed fixture decodes")
}

fn plan_for(model: &ModelSnapshot) -> Plan {
    semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference(None, model, |inferred| plan_of(model, inferred)).expect("infers").expect("a plan")
}

fn count(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}

fn near(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-6 * right.abs().max(1.0)
}

#[test]
fn ids_are_xs_ids_unique_and_made_of_the_prefix_and_the_model_id() {
    let mut names = Names::default();
    assert_eq!(names.id("space", "sp-b1"), "space-sp-b1");
    assert_eq!(names.id("space", "sp/b1"), "space-sp_b1");
    assert_eq!(names.id("space", "sp_b1"), "space-sp_b1-2", "a clash is numbered");
    assert_eq!(names.id("space", "sp_b1-3"), "space-sp_b1-3");
    assert_eq!(names.id("space", "sp/b1"), "space-sp_b1-4");
    assert!(names.id("surface", "a b\u{e4}").chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.')));
}

#[test]
fn xml_cursor_matches_the_stdio_writer_at_every_byte_boundary() {
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::gbxml::codec::document_text;
    use semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml::GbxmlTextCursor;
    let long = "München \"<> & \n雪\r\t".repeat(20);
    let root = element("Root", vec![attr("description", &long)], vec![
        leaf("Leaf", vec![attr("name", "short")], &long),
        element("Empty", vec![attr("quote", "'\"")], Vec::new()),
    ]);
    let expected = document_text(root.clone()).unwrap();
    for size in [1, 2, 5, 120, 4096] {
        let mut cursor = GbxmlTextCursor::default();
        let mut page = vec![0; size];
        let mut actual = Vec::new();
        while !cursor.is_complete() {
            let count = cursor.write(&root, &mut page, size).unwrap();
            actual.extend_from_slice(&page[..count]);
        }
        assert_eq!(actual, expected.as_bytes(), "page capacity {size}");
    }
}

#[test]
fn original_gbxml_pages_reproduce_the_reference_and_retire_after_cancel() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    use semio_plugin::app::ArtifactOutputChunks;
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::gbxml::codec::document_text;
    use semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml::GbxmlPages;

    let tree = element("gbXML", Vec::new(), vec![leaf("Name", Vec::new(), &"Räume & 雪 ".repeat(2000))]);
    let expected = document_text(tree.clone()).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1 << 19, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 256 };
    let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 17, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 128 };
    for operation in [1, 2] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(operation), Generation(1), stock, || Some(1), 1000, 1 << 22);
        let mut work = GbxmlPages::default();
        let mut original = None;
        let maximum = ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES;
        assert!(caller.turn(grant, |cx| ArtifactOutputChunks::original_birth_admit(maximum, &mut original, cx)).unwrap());
        assert!(caller.turn(grant, |cx| work.receive(&mut original, cx)).unwrap());
        assert!(original.is_none());
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        assert!(!caller.turn(denied, |cx| work.advance(&tree, cx)).unwrap());
        let mut sealed = false;
        for turn in 0..4096 {
            if operation == 2 && turn == 20 {
                caller.cancel().cancel_now();
                let stopped = caller.turn(grant, |cx| Ok(work.advance(&tree, cx))).unwrap().unwrap_err();
                assert!(stopped.primary_value().is_some_and(|error| error.kind == semio_framework_value::ValueRefusalKind::Canceled));
                break;
            }
            sealed = caller.turn(grant, |cx| work.advance(&tree, cx)).unwrap();
            if sealed { break; }
        }
        assert_eq!(sealed, operation == 1);
        if sealed {
            let chunks = caller.turn(grant, |cx| work.take(cx)).unwrap().unwrap();
            assert!(chunks.chunks_remaining() > 1);
            let mut contents = Vec::new();
            while let Some(page) = chunks.take_chunk().unwrap() { contents.extend(page); }
            assert_eq!(contents, expected.as_bytes());
        }
        for _ in 0..8192 {
            if work.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| work.close_step(cx)).unwrap();
        }
        assert!(work.terminal_is_empty());
        caller.retire(stock);
    }
}

fn mounted_text(model: &ModelSnapshot) -> (String, Vec<Note>) {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    use semio_plugin::app::ArtifactOutputChunks;
    use semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml::{GbxmlNoteScan, OriginalGbxml};

    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 128 };
    let grant = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 128 };
    let close = RetainedCloneGrant { maximum_copy_bytes: 1 << 16, ..stock };
    semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference(None, model, |inferred| {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), stock, || Some(1), 65_536, 1 << 25);
        let mut work = OriginalGbxml::default();
        let mut output = None;
        assert!(caller.turn(grant, |cx| ArtifactOutputChunks::original_birth_admit(ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES, &mut output, cx)).unwrap());
        assert!(caller.turn(grant, |cx| work.receive(&mut output, cx)).unwrap());
        assert!((0..100_000).any(|_| caller.turn(grant, |cx| work.advance(model, inferred, cx)).unwrap()), "the mounted writer finishes");
        let chunks = caller.turn(grant, |cx| work.take(cx)).unwrap().expect("the sealed pages");
        let mut bytes = Vec::new();
        while let Some(page) = chunks.take_chunk().unwrap() { bytes.extend(page); }
        for _ in 0..(1 << 18) {
            if work.terminal_is_empty() { break; }
            caller.retirement_turn(close, |cx| work.close_step(cx)).unwrap();
        }
        assert!(work.terminal_is_empty());
        caller.retire(stock);
        let mut scan = GbxmlNoteScan::default();
        while !scan.advance(model, inferred) {}
        (String::from_utf8(bytes).expect("UTF-8"), scan.take())
    })
    .expect("infers")
}

#[test]
fn the_mounted_writer_writes_the_same_file_and_notes_as_the_serializer() {
    let rate = expected()["airChangeRate"].clone();
    let glass = expected()["visibleTransmittance"].clone();
    let mut snapshot: serde_json::Value = serde_json::from_str(*BOX).expect("the box");
    snapshot["space_conditions"][rate["space"].as_str().expect("a space")]["air_change_rate"] = rate["value"].clone();
    snapshot["window_types"][glass["windowType"].as_str().expect("a window type")]["visible_transmittance"] = glass["value"].clone();
    let model = load(&snapshot.to_string());
    let (text, notes) = mounted_text(&model);
    for element in [&rate["element"], &glass["element"]] {
        assert_eq!(count(&text, element.as_str().expect("an element")), 1);
    }
    assert_eq!((text, notes), export_gbxml(&model).expect("an export"));
}

#[test]
fn surface_types_follow_the_mapping_of_the_contract() {
    let of = |kind, boundary| surface_type(&EnvelopeSurface { kind, boundary, ..EnvelopeSurface::default() });
    assert_eq!(of(SurfaceKind::Wall, Boundary::Exterior), "ExteriorWall");
    assert_eq!(of(SurfaceKind::Wall, Boundary::Ground), "UndergroundWall");
    assert_eq!(of(SurfaceKind::Wall, Boundary::Adjacent), "InteriorWall");
    assert_eq!(of(SurfaceKind::Wall, Boundary::Adiabatic), "InteriorWall");
    assert_eq!(of(SurfaceKind::CurtainWall, Boundary::Exterior), "ExteriorWall");
    assert_eq!(of(SurfaceKind::Floor, Boundary::Ground), "SlabOnGrade");
    assert_eq!(of(SurfaceKind::Floor, Boundary::Exterior), "ExposedFloor");
    assert_eq!(of(SurfaceKind::Floor, Boundary::Adjacent), "InteriorFloor");
    assert_eq!(of(SurfaceKind::Ceiling, Boundary::Exterior), "Roof");
    assert_eq!(of(SurfaceKind::Ceiling, Boundary::Adjacent), "Ceiling");
    assert!(exposed_to_sun("ExteriorWall") && exposed_to_sun("Roof") && exposed_to_sun("ExposedFloor"));
    assert!(!exposed_to_sun("InteriorWall") && !exposed_to_sun("SlabOnGrade") && !exposed_to_sun("UndergroundWall"));
}

#[test]
fn the_box_is_one_space_with_six_surfaces_two_openings_and_its_constructions() {
    let model = load((*BOX));
    let plan = plan_for(&model);
    assert_eq!((plan.spaces.len(), plan.zones.len(), plan.surfaces.len()), (1, 1, 6));
    assert_eq!(plan.surfaces.iter().map(|row| row.openings.len()).sum::<usize>(), 2);
    let kinds: Vec<&str> = plan.surfaces.iter().map(|row| row.kind).collect();
    assert_eq!(kinds.iter().filter(|kind| **kind == "ExteriorWall").count(), 4);
    assert_eq!((kinds.contains(&"SlabOnGrade"), kinds.contains(&"Roof")), (true, true));
    assert_eq!(plan.window_types.len(), 1);
    assert_eq!(plan.door_constructions.len(), 1);
    assert!(plan.constructions.len() >= 2, "a wall and a slab construction");
    let space = &plan.spaces[0];
    assert_eq!((space.condition, space.people.map(|people| near(people, 0.999))), ("HeatedAndCooled", Some(true)));
    assert_eq!((plan.zones[0].heating, plan.zones[0].cooling), (Some(20.0), Some(26.0)));
}

#[test]
fn the_roof_without_thermal_data_references_a_schematic_construction() {
    let plan = plan_for(&load((*BOX)));
    let roof = plan.surfaces.iter().find(|row| row.kind == "Roof").expect("a roof");
    let schematic = plan.constructions.iter().find(|row| row.xml == roof.construction).expect("schematic construction");
    assert_eq!(schematic.u_value, None);
    assert!(plan.surfaces.iter().all(|surface| plan.constructions.iter().any(|row| row.xml == surface.construction)));
}

#[test]
fn a_stated_air_change_rate_is_written_on_its_space_and_an_unstated_one_is_named() {
    let case = expected()["airChangeRate"].clone();
    let element = case["element"].as_str().expect("the element");
    let (unstated, _) = export_gbxml(&load(*BOX)).expect("an export");
    assert_eq!(count(&unstated, "AirChangesPerHour"), 0);
    let mut snapshot: serde_json::Value = serde_json::from_str(*BOX).expect("the box");
    snapshot["space_conditions"][case["space"].as_str().expect("a space")]["air_change_rate"] = case["value"].clone();
    let (text, notes) = export_gbxml(&load(&snapshot.to_string())).expect("an export");
    assert_eq!(count(&text, element), 1);
    assert!(notes.iter().all(|note| note.code != "space-no-air-change"));
}

#[test]
fn a_roof_type_without_layers_is_named_and_gets_no_u_value() {
    let case = expected()["layerlessRoof"].clone();
    let mut snapshot: serde_json::Value = serde_json::from_str(*ROOFED).expect("the roofed room");
    snapshot["roof_types"][case["roofType"].as_str().expect("a roof type")]["layers"] = serde_json::json!([]);
    let model = load(&snapshot.to_string());
    let (_, notes) = export_gbxml(&model).expect("an export");
    let [code, kind, name] = ["code", "kind", "name"].map(|key| case[key].as_str().expect("a part of the note"));
    assert_eq!(notes.last(), Some(&Note::new(code).arg(kind).arg(name)));
    assert_eq!(notes.len(), 2);
    let plan = plan_for(&model);
    let roof = plan.surfaces.iter().find(|row| row.kind == "Roof").expect("a roof");
    assert_eq!(roof.u_value, None);
}

#[test]
fn an_authored_visible_transmittance_is_written_on_the_window_type() {
    let case = expected()["visibleTransmittance"].clone();
    let mut snapshot: serde_json::Value = serde_json::from_str(*ROOFED).expect("the room");
    snapshot["window_types"][case["windowType"].as_str().expect("a window type")]["visible_transmittance"] = case["value"].clone();
    let (text, _) = export_gbxml(&load(&snapshot.to_string())).expect("an export");
    assert!(text.contains(case["element"].as_str().expect("an element")), "{text}");
    assert!(!export_gbxml(&load(*ROOFED)).expect("an export").0.contains("<Transmittance"), "no value is invented");
}

#[test]
fn the_document_is_gbxml_7_03_with_metric_units_and_reads_back() {
    let model = load((*BOX));
    let (text, notes) = export_gbxml(&model).expect("an export");
    assert_eq!(notes, expected_notes("🏠️box"));
    assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gbXML xmlns=\"http://www.gbxml.org/schema\" version=\"7.03\" useSIUnitsForResults=\"true\""), "{}", &text[..200]);
    assert!(text.contains("temperatureUnit=\"C\"") && text.contains("lengthUnit=\"Meters\"") && text.contains("areaUnit=\"SquareMeters\"") && text.contains("volumeUnit=\"CubicMeters\""));
    assert_eq!(count(&text, "<Surface "), 6);
    assert_eq!(count(&text, "<Opening "), 2);
    assert_eq!(count(&text, "surfaceType=\"ExteriorWall\""), 4);
    assert!(text.contains("openingType=\"FixedWindow\"") && text.contains("openingType=\"NonSlidingDoor\""));
    assert_eq!(count(&text, "<AdjacentSpaceId "), 6);
    assert!(xml_document_from_text(&text).is_ok());
}

#[test]
fn the_polygons_of_a_space_are_closed_and_enclose_its_volume() {
    let model = load((*BOX));
    let plan = plan_for(&model);
    let (mut sum, mut volume) = ([0.0; 3], 0.0);
    for row in &plan.surfaces {
        let vector = semio_s_artifact_bim_model_curtain_walls::standards::v1::subsets::any::io::export::gbxml::geometry::area_vector(&row.polygon);
        let centre = [0, 1, 2].map(|axis| row.polygon.iter().map(|point| point[axis]).sum::<f64>() / row.polygon.len() as f64);
        for axis in 0..3 {
            sum[axis] += vector[axis] / 2.0;
        }
        volume += (centre[0] * vector[0] + centre[1] * vector[1] + centre[2] * vector[2]) / 6.0;
    }
    assert!(sum.iter().all(|part| part.abs() < 1e-6), "{sum:?}");
    assert!(near(volume, plan.spaces[0].volume), "{volume} vs {}", plan.spaces[0].volume);
}

#[test]
fn the_window_and_the_door_have_the_areas_of_their_types() {
    let plan = plan_for(&load((*BOX)));
    let openings: Vec<&OpeningRow> = plan.surfaces.iter().flat_map(|row| row.openings.iter()).collect();
    let window = openings.iter().find(|row| row.kind == "FixedWindow").expect("window");
    let door = openings.iter().find(|row| row.kind == "NonSlidingDoor").expect("door");
    assert!(near(window.area, 1.44) && near(door.area, 2.1), "{} {}", window.area, door.area);
    assert_eq!(window.u_value, Some(1.1));
    assert!(window.window_type.is_some() && window.construction.is_none() && door.construction.is_some() && door.window_type.is_none());
}

#[test]
fn two_rooms_share_their_partition_once() {
    let plan = plan_for(&load((*ZONING)));
    assert_eq!((plan.spaces.len(), plan.zones.len()), (2, 2));
    let shared: Vec<&SurfaceRow> = plan.surfaces.iter().filter(|row| row.spaces.len() == 2).collect();
    assert!(!shared.is_empty(), "the partition between the rooms is shared");
    assert!(shared.iter().all(|row| row.kind == "InteriorWall" && row.cad.len() == 2 && !row.exposed));
    assert_eq!(plan.surfaces.iter().filter(|row| row.kind == "InteriorWall" && row.spaces.len() == 1).count(), 0, "no partition without its partner");
    assert!(shared.iter().any(|row| !row.openings.is_empty()), "the door of the partition is written once");
}

#[test]
fn a_stack_has_underground_walls_a_shared_interior_floor_and_a_roof() {
    let plan = plan_for(&load((*STACK)));
    let kinds: Vec<&str> = plan.surfaces.iter().map(|row| row.kind).collect();
    for wanted in ["UndergroundWall", "SlabOnGrade", "InteriorFloor", "Roof", "ExteriorWall"] {
        assert!(kinds.contains(&wanted), "{wanted} in {kinds:?}");
    }
    assert!(plan.surfaces.iter().filter(|row| row.kind == "InteriorFloor").all(|row| row.spaces.len() == 2));
}

#[test]
fn a_model_without_conditions_has_no_envelope_and_is_refused() {
    let message = export_gbxml(&ModelSnapshot::default()).expect_err("refused");
    assert!(message.contains("no space states thermal conditions"), "{message}");
}

#[semio_framework_async_macros::async_test]
async fn registered_serializer_checks_its_caller_and_preserves_canonical_xml() {
    use semio_framework_value::{NativeDecodeControl, NativeDecodeProgress, ValueRefusalKind};
    use semio_os_kernel::io::io_mechanism::IoRunControl;
    use semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml::serializer::ModelIntoGbxml;
    let model = load(*BOX);
    let cases: serde_json::Value = serde_json::from_str(*CONTROL).expect("IO control cases");
    for row in cases.as_array().unwrap() {
        let stop = row["stopAtCheckpoint"].as_u64().map(|count| count as usize);
        let mut checkpoints = 0;
        let mut milestones = Vec::new();
        let mut progress = |status: NativeDecodeProgress| {
            checkpoints += 1;
            if status.total != 0 && milestones.last() != Some(&status.completed) {
                milestones.push(status.completed);
            }
            stop != Some(checkpoints)
        };
        let mut native = NativeDecodeControl::new(1 << 20, &mut progress);
        let mut control = IoRunControl::decoding(&mut native, Default::default());
        let result = ModelIntoGbxml::serialize(&model, &ArchiveChildren::default(), &mut control).await;
        drop(control);
        drop(native);
        if let Some(stop) = stop {
            assert_eq!(checkpoints, stop);
            assert_eq!(result.expect_err("cancelled serializer").cause.kind(), ValueRefusalKind::Canceled);
        } else {
            assert!(checkpoints >= row["minimumCheckpoints"].as_u64().unwrap() as usize);
            let complete: Vec<usize> = serde_json::from_value(row["writingMilestones"].clone()).unwrap();
            assert_eq!(milestones, complete);
            let export = result.expect("box export");
            let IoPayload::Text(xml) = export.value else { panic!("expected XML text") };
            assert_eq!(xml, export_gbxml(&model).expect("canonical box XML").0);
            let mut reader = quick_xml::Reader::from_str(&xml);
            let mut surfaces = 0;
            loop {
                match reader.read_event().expect("quick-xml parses the export") {
                    quick_xml::events::Event::Start(node) if node.name().as_ref() == b"Surface" => surfaces += 1,
                    quick_xml::events::Event::Eof => break,
                    _ => (),
                }
            }
            assert_eq!(surfaces, row["surfaces"].as_u64().unwrap());
        }
    }
}

#[test]
fn the_export_is_deterministic() {
    let model = load((*ZONING));
    assert_eq!(export_gbxml(&model).expect("first"), export_gbxml(&model).expect("second"));
}

#[test]
fn the_staged_export_ends_with_the_same_document_and_reports_its_progress() {
    let model = load((*ZONING));
    let one_shot = export_gbxml(&model).expect("an export").0;
    let staged = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference(None, &model, |inferred| {
        let mut job = StagedGbxml::new();
        let mut seen = vec![job.stage()];
        let mut last = job.fraction();
        loop {
            let done = job.step(&model, inferred);
            assert!(job.fraction() >= last);
            last = job.fraction();
            if let Some(result) = done {
                return (seen, result);
            }
            seen.push(job.stage());
        }
    })
    .expect("infers");
    assert_eq!(staged.0.first(), Some(&Some("zones")));
    assert_eq!(staged.0.last(), Some(&Some("document")));
    assert_eq!(staged.1.expect("a document").0, one_shot);
}

#[test]
fn the_table_starts_with_the_counts_of_the_plan() {
    let table = export_table(&load((*BOX))).expect("a table");
    assert!(table.starts_with("{\"counts\":{\"campuses\":1,\"buildings\":1,\"storeys\":1,\"spaces\":1,\"zones\":1,\"surfaces\":6,\"openings\":2"), "{}", &table[..120.min(table.len())]);
}

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../🧪️tests/🧫️fixtures/🌿️gbxml");
static HOUSE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🌿️gbxml/🏠️house/📸️snapshot/🔣️.json"));

#[test]
fn the_committed_files_are_the_current_export() {
    for (case, model) in [("🏠️box", load((*BOX))), ("🏘️zoning", load((*ZONING))), ("🧱️stack", load((*STACK))), ("🏠️house", load((*HOUSE)))] {
        let (text, notes) = export_gbxml(&model).expect("the export");
        assert_eq!(notes, expected_notes(case), "{case}");
        let path = format!("{FIXTURES}/{case}/gbxml.xml");
        if std::env::var("BIM_BLESS").is_ok() {
            std::fs::create_dir_all(format!("{FIXTURES}/{case}")).expect("the fixture directory");
            std::fs::write(&path, text.as_bytes()).expect("the file is written");
        }
        let committed = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{case}: {error}. Run the test with BIM_BLESS=1 to write the file, then `python 🐍️.py write` of the export case."));
        assert_eq!(committed, text, "{case}: the committed export drifted: rewrite it with BIM_BLESS=1");
    }
}

#[test]
fn original_names_memo_preserves_global_collisions_and_retires_after_cancel() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    use semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml::{GbxmlNameSource, GbxmlText, GbxmlTextPart, OriginalNames};

    struct Source(Vec<Option<&'static str>>);
    impl GbxmlNameSource for Source {
        fn name_source_identity(&self) -> usize { std::ptr::from_ref(self) as usize }
        fn name_count(&self) -> usize { self.0.len() }
        fn with_name<R>(&self, index: usize, read: impl FnOnce(GbxmlText<'_>) -> R) -> Option<R> {
            let raw = self.0.get(index).copied().flatten()?;
            let parts = [GbxmlTextPart::Text("id-"), GbxmlTextPart::Name(raw)];
            Some(read(GbxmlText::Parts(&parts)))
        }
    }
    let mut inputs = vec![Some("foo"), Some("foo-2"), Some("other"), Some("foo"), Some("foo-3"), Some("foo"), Some("a/b"), None, Some("a_b")];
    inputs.extend(std::iter::repeat_n(Some("repeat"), 64));
    let source = Source(inputs);
    let stock = RetainedCloneGrant { maximum_items: 1 << 19, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 256 };
    let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 17, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 128 };
    for operation in [1, 2] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(operation), Generation(1), stock, || Some(1), 1000, 1 << 22);
        let mut names = OriginalNames::default();
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        for _ in 0..16 { assert!(!caller.turn(denied, |cx| Ok(names.advance(&source, cx).unwrap())).unwrap()); }
        let mut done = false;
        for turn in 0..100_000 {
            if operation == 2 && turn == 150 {
                caller.cancel().cancel_now();
                assert!(caller.turn(grant, |cx| Ok(names.advance(&source, cx).is_err())).unwrap());
                break;
            }
            done = caller.turn(grant, |cx| Ok(names.advance(&source, cx).unwrap())).unwrap();
            if done { break; }
        }
        assert_eq!(done, operation == 1);
        if done {
            for (index, expected) in [Some(1), Some(1), Some(1), Some(3), Some(2), Some(4), Some(1), None, Some(2)].into_iter().enumerate() {
                assert_eq!(names.suffix(index), expected, "name {index}");
            }
            for index in 0..64 { assert_eq!(names.suffix(9 + index), Some(index + 1)); }
        }
        for _ in 0..100_000 {
            if names.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| Ok(names.close_step(cx).unwrap())).unwrap();
        }
        assert!(names.terminal_is_empty());
        caller.retire(stock);
    }
}
