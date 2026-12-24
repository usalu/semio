//! 🔀️ The building model byte API over the shared fixture: IFC judged by the third-party `ruststep` reader, BCF by `zip`.

use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioTransform};
use semio_s_artifact_stdio_semio_model::io::SemioModelFormat;
use semio_s_artifact_stdio_semio_model::schema::snapshot::{ElementClass, GeometryRef, SemioModelElement, SemioModelSnapshot, SpatialKind, SpatialNode, STDIO_SEMIOMODEL_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_model_import::decode_model;

fn fixture() -> SemioModelSnapshot {
    let value: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔀️bytes/🔣️.json")).expect("fixture");
    let text = |value: &serde_json::Value| value.as_str().map(str::to_string);
    let spatial = value["spatial"]
        .as_array()
        .expect("spatial")
        .iter()
        .map(|node| SpatialNode {
            id: text(&node[0]).expect("id"),
            kind: match node[1].as_str().expect("kind") {
                "site" => SpatialKind::Site,
                "building" => SpatialKind::Building,
                _ => SpatialKind::Storey,
            },
            parent_id: text(&node[2]),
            name: text(&node[3]).expect("name"),
            placement: SemioTransform::default(),
        })
        .collect();
    let elements = value["walls"]
        .as_array()
        .expect("walls")
        .iter()
        .map(|wall| SemioModelElement {
            id: text(&wall[0]).expect("id"),
            class: ElementClass::Wall,
            placement: SemioTransform { translation: SemioPoint3 { x: wall[2][0].as_f64().expect("x"), y: wall[2][1].as_f64().expect("y"), z: wall[2][2].as_f64().expect("z") }, ..SemioTransform::default() },
            geometry: GeometryRef::None,
            spatial_id: text(&wall[1]),
            psets: Vec::new(),
        })
        .collect();
    SemioModelSnapshot { schema: STDIO_SEMIOMODEL_DOCUMENT_SCHEMA.into(), spatial, elements, relations: Vec::new() }
}

#[test]
fn ifc_round_trips_the_spatial_tree_and_the_wall_and_ruststep_reads_it() {
    let model = fixture();
    let written = encode_model(&model, SemioModelFormat::Ifc).expect("encode");
    assert!(written.notices.is_empty(), "{:?}", written.notices);
    ruststep::parser::parse(std::str::from_utf8(&written.value).expect("utf-8")).expect("third-party reader accepts the file");
    let read = decode_model(&written.value, SemioModelFormat::Ifc).expect("decode").value;
    assert_eq!(read.spatial.iter().map(|node| (&node.id, &node.name, &node.parent_id)).collect::<Vec<_>>(), model.spatial.iter().map(|node| (&node.id, &node.name, &node.parent_id)).collect::<Vec<_>>());
    assert_eq!(read.elements.len(), 1);
    assert_eq!(read.elements[0].placement.translation, model.elements[0].placement.translation);
    assert_eq!(read.elements[0].spatial_id, model.elements[0].spatial_id);
}

#[test]
fn bcf_reports_what_it_cannot_hold_and_writes_an_archive_zip_opens() {
    let written = encode_model(&fixture(), SemioModelFormat::Bcf).expect("encode");
    assert_eq!(written.notices.iter().map(|notice| notice.params.0.clone()).count(), 2);
    let archive = zip::ZipArchive::new(std::io::Cursor::new(&written.value)).expect("third-party reader opens the archive");
    assert!(archive.file_names().any(|name| name == "bcf.version"));
}
