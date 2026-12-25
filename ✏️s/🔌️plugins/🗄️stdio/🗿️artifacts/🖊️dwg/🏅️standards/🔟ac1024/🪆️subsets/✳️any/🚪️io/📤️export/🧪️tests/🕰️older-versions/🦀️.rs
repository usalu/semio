//! 🕰️ AC1015, AC1018 and AC1021 files written by the independent `acadrust` codec load their symbol
//! tables, header relations, dictionaries and entities, as the committed neutral fixture lists them.
use super::*;
use acadrust::entities::{Circle, EntityType, Line, MText, Ray, Solid, XLine};
use acadrust::types::{DxfVersion, Vector3};
use semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::{decode_dwg, decode_dwg_with_notices};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::io::binary::snapshot::dwg_code_page_text;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;

const FIXTURE: &str = include_str!("../🧫️fixtures/🕰️older-versions/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture")
}

fn names(value: &serde_json::Value) -> Vec<&str> {
    value.as_array().expect("list").iter().map(|name| name.as_str().expect("name")).collect()
}

fn written(version: &str) -> Vec<u8> {
    let mut document = acadrust::CadDocument::new();
    document.version = match version {
        "AC1015" => DxfVersion::AC1015,
        "AC1018" => DxfVersion::AC1018,
        "AC1021" => DxfVersion::AC1021,
        other => panic!("no writer for {other}"),
    };
    let v3 = |x, y, z| Vector3 { x, y, z };
    document.add_entity(EntityType::Line(Line::from_points(v3(1.0, 2.0, 0.0), v3(30.5, -4.25, 0.0)))).expect("line");
    let mut circle = Circle::new();
    circle.center = v3(7.0, 8.0, 0.0);
    circle.radius = 2.5;
    document.add_entity(EntityType::Circle(circle)).expect("circle");
    let mut mtext = MText::new();
    mtext.value = "Schnitt A-A".into();
    mtext.insertion_point = v3(1.0, 2.0, 0.0);
    mtext.height = 3.5;
    document.add_entity(EntityType::MText(mtext)).expect("mtext");
    document.add_entity(EntityType::Solid(Solid::new(v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(1.0, 1.0, 0.0)))).expect("solid");
    document.add_entity(EntityType::Ray(Ray::new(v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0)))).expect("ray");
    document.add_entity(EntityType::XLine(XLine::new(v3(0.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)))).expect("xline");
    acadrust::DwgWriter::write_to_vec(&document).unwrap_or_else(|error| panic!("{version}: acadrust writes the DWG: {error}"))
}

fn object(snapshot: &DwgSnapshot, handle: u64) -> &DwgLogicalObject {
    snapshot.drawing.objects.iter().find(|object| object.handle == handle).unwrap_or_else(|| panic!("object {handle:#x} is loaded"))
}

#[test]
fn older_files_load_their_tables_header_relations_and_entities() {
    let fixture = fixture();
    for version in names(&fixture["versions"]) {
        let (snapshot, notices) = decode_dwg_with_notices(&written(version)).unwrap_or_else(|error| panic!("{version}: {error}"));
        let lost: Vec<_> = notices.iter().filter(|notice| notice.not_loaded).collect();
        for class in names(&fixture["loadedClasses"]).into_iter().chain(names(&fixture["entities"])) {
            assert!(snapshot.drawing.objects.iter().any(|object| object.class_name == class), "{version}: {class} is loaded: {lost:?}");
            assert!(lost.iter().all(|notice| notice.class_name != class), "{version}: {class}: {lost:?}");
        }
        let relations = &snapshot.header.relations;
        for (handle, class) in [(relations.current_layer, "LAYER"), (relations.text_style, "STYLE"), (relations.named_objects_dictionary, "DICTIONARY"), (relations.block_control, "BLOCK_CONTROL"), (relations.layer_control, "LAYER_CONTROL")] {
            assert_eq!(object(&snapshot, handle).class_name, class, "{version}");
        }
        let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(model))) = &object(&snapshot, relations.model_space_block_record).body else { panic!("{version}: model space is a block header") };
        assert!(model.common.name.eq_ignore_ascii_case("*model_space"), "{version}: {}", model.common.name);
        assert_eq!(model.owned_entity_handles.len(), names(&fixture["entities"]).len(), "{version}: {lost:?}");
    }
}

#[test]
fn what_an_older_file_loads_is_written_and_read_again() {
    for version in names(&fixture()["versions"]) {
        let snapshot = decode_dwg(&written(version)).unwrap_or_else(|error| panic!("{version}: {error}"));
        let reread = decode_dwg(&encode_dwg(&snapshot).unwrap_or_else(|error| panic!("{version}: {error}"))).unwrap_or_else(|error| panic!("{version}: {error}"));
        for object in &snapshot.drawing.objects {
            assert!(reread.drawing.objects.iter().any(|other| other.handle == object.handle && other.body == object.body), "{version}: {} {:#x}", object.class_name, object.handle);
        }
    }
}

#[test]
fn code_page_strings_decode_like_the_fixture() {
    for case in fixture()["codePages"].as_array().expect("code pages") {
        let bytes: Vec<u8> = case["bytes"].as_array().expect("bytes").iter().map(|byte| byte.as_u64().expect("byte") as u8).collect();
        let code_page = case["codePage"].as_u64().expect("code page") as u16;
        assert_eq!(dwg_code_page_text(code_page, &bytes), case["text"].as_str().expect("text"), "code page {code_page}");
    }
}

#[test]
fn damaged_older_input_never_panics() {
    for version in names(&fixture()["versions"]) {
        let bytes = written(version);
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut random = move |bound: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % bound.max(1) as u64) as usize
        };
        for length in (0..bytes.len()).step_by(bytes.len() / 29 + 1) {
            let _ = decode_dwg(&bytes[..length]);
        }
        for _ in 0..100 {
            let mut damaged = bytes.clone();
            for _ in 0..1 + random(8) {
                let at = random(damaged.len());
                damaged[at] ^= 1 << random(8);
            }
            let _ = decode_dwg(&damaged);
        }
    }
}
