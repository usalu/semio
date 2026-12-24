//! 🔀️ The B-rep byte API over the shared box fixture: STEP judged by the third-party `ruststep` reader, DWG by round trip.

use super::*;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{DwgColor, DwgDrawing, DwgEntity, DwgGeometry};
use semio_s_artifact_stdio_semio_brep::io::SemioBrepFormat;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_brep_import::{decode_brep, deserializers::artifacts::dwg::v_ac1024::any::brep_from_dwg_drawing};

fn fixture() -> SemioBrepSnapshot {
    let value: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔀️bytes/🔣️.json")).expect("fixture");
    let vertex = |index: &serde_json::Value| std::array::from_fn(|axis| value["vertices"][index.as_u64().expect("index") as usize][axis].as_f64().expect("coordinate"));
    let mut drawing = DwgDrawing::default();
    let layer = drawing.ensure_layer("0");
    for face in value["faces"].as_array().expect("faces") {
        drawing.entities.push(DwgEntity { layer, color: DwgColor::ByLayer, geometry: DwgGeometry::Face3d { corners: std::array::from_fn(|corner| vertex(&face[corner])) } });
    }
    brep_from_dwg_drawing(&drawing).0
}

fn counts(brep: &SemioBrepSnapshot) -> (usize, usize, usize) {
    (brep.vertices.len(), brep.edges.len(), brep.faces.len())
}

#[test]
fn a_box_round_trips_through_dwg_with_shared_edges() {
    let brep = fixture();
    assert_eq!(counts(&brep), (8, 12, 6));
    let written = encode_brep(&brep, SemioBrepFormat::Dwg).expect("encode");
    assert!(written.notices.is_empty(), "{:?}", written.notices);
    let read = decode_brep(&written.value, SemioBrepFormat::Dwg).expect("decode");
    assert!(read.notices.is_empty(), "{:?}", read.notices);
    assert_eq!(counts(&read.value), (8, 12, 6));
}

#[test]
fn a_box_is_written_as_step_that_ruststep_and_this_codec_read() {
    let written = encode_brep(&fixture(), SemioBrepFormat::Step).expect("encode").value;
    ruststep::parser::parse(std::str::from_utf8(&written).expect("utf-8")).expect("third-party reader accepts the file");
    let read = decode_brep(&written, SemioBrepFormat::Step).expect("decode").value;
    assert_eq!(read.vertices.len(), 8);
    assert_eq!(read.edges.len(), 12);
}
