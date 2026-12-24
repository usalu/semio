//! 🔮️ Independent third-party readers open every CAD export of one 2 × 3 × 4 box and find the same solid.

use super::*;
use semio_framework_3d_brep_engine::{Brep, BrepKernel};

fn exported(format: &str) -> Vec<u8> {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(2.0, 3.0, 4.0).expect("box");
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), format, "box").unwrap_or_else(|| panic!("{format} export"));
    let DslValue::String(data) = export.data else { panic!("{format}: string data") };
    match export.encoding.as_deref() {
        Some("base64") => base64_codec::base64_standard_decode(&data).expect("base64"),
        _ => data.into_bytes(),
    }
}

fn extents(points: impl IntoIterator<Item = [f64; 3]>) -> [f64; 3] {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for point in points {
        for axis in 0..3 {
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
    [max[0] - min[0], max[1] - min[1], max[2] - min[2]]
}

fn assert_box(format: &str, points: impl IntoIterator<Item = [f64; 3]>) {
    assert_size(format, points, [2.0, 3.0, 4.0]);
}

fn assert_size(format: &str, points: impl IntoIterator<Item = [f64; 3]>, box_size: [f64; 3]) {
    let size = extents(points);
    for (axis, expected) in box_size.into_iter().enumerate() {
        assert!((size[axis] - expected).abs() < 1e-4, "{format}: extent {axis} is {}, expected {expected}", size[axis]);
    }
}

fn gltf_positions(format: &str) -> Vec<[f64; 3]> {
    let (document, buffers, _) = gltf::import_slice(exported(format)).unwrap_or_else(|error| panic!("{format}: {error}"));
    let mut points = Vec::new();
    for primitive in document.meshes().flat_map(|mesh| mesh.primitives()) {
        let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|data| data.0.as_slice()));
        points.extend(reader.read_positions().expect("positions").map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]));
    }
    points
}

#[test]
fn gltf_rs_reads_both_containers_standing_y_up() {
    assert_size("gltf", gltf_positions("gltf"), [2.0, 4.0, 3.0]);
    assert_size("glb", gltf_positions("glb"), [2.0, 4.0, 3.0]);
}

#[test]
fn stl_io_reads_the_binary_stl_as_twelve_facets() {
    let mesh = stl_io::read_stl(&mut std::io::Cursor::new(exported("stl"))).expect("stl_io");
    assert_eq!(mesh.faces.len(), 12);
    assert_box("stl", mesh.vertices.iter().map(|v| [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]));
}

#[test]
fn tobj_reads_the_obj() {
    let bytes = exported("obj");
    let (models, _) = tobj::load_obj_buf(&mut std::io::Cursor::new(bytes), &tobj::LoadOptions { triangulate: true, ..Default::default() }, |_| Ok((Vec::new(), Default::default()))).expect("tobj");
    assert_eq!(models.iter().map(|model| model.mesh.indices.len() / 3).sum::<usize>(), 12);
    assert_box("obj", models.iter().flat_map(|model| model.mesh.positions.chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])));
}

#[test]
fn ply_rs_reads_the_ply() {
    let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut std::io::Cursor::new(exported("ply"))).expect("ply-rs");
    let number = |property: &ply_rs::ply::Property| match property {
        ply_rs::ply::Property::Float(value) => f64::from(*value),
        ply_rs::ply::Property::Double(value) => *value,
        other => panic!("ply vertex property {other:?}"),
    };
    assert_eq!(ply.payload["face"].len(), 12);
    assert_box("ply", ply.payload["vertex"].iter().map(|vertex| [number(&vertex["x"]), number(&vertex["y"]), number(&vertex["z"])]));
}

#[test]
fn dxf_rs_reads_twelve_3d_faces() {
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(exported("dxf"))).expect("dxf");
    let faces: Vec<_> = drawing
        .entities()
        .filter_map(|entity| match &entity.specific {
            dxf::entities::EntityType::Face3D(face) => Some(face.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(faces.len(), 12);
    assert_box("dxf", faces.iter().flat_map(|face| [&face.first_corner, &face.second_corner, &face.third_corner].map(|p| [p.x, p.y, p.z])));
}

#[test]
fn png_reads_a_non_blank_picture() {
    let decoder = png::Decoder::new(std::io::Cursor::new(exported("png")));
    let mut reader = decoder.read_info().expect("png header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("size")];
    let info = reader.next_frame(&mut buffer).expect("png frame");
    assert_eq!((info.width, info.height), (512, 512));
    let channels = info.color_type.samples();
    assert!(buffer[..info.buffer_size()].chunks_exact(channels).any(|pixel| pixel != &buffer[..channels]), "the box is drawn on the ground");
}

#[test]
fn ruststep_reads_the_step_exchange_with_exact_faces() {
    let text = String::from_utf8(exported("step")).expect("utf8");
    let exchange: ruststep::ast::Exchange = text.parse().expect("ruststep");
    let faces = exchange.data.iter().flat_map(|section| &section.entities).filter(|entity| matches!(entity, ruststep::ast::EntityInstance::Simple { record, .. } if record.name == "ADVANCED_FACE")).count();
    assert_eq!(faces, 6, "a box keeps six exact faces in STEP");
}

#[test]
fn serde_json_reads_the_document_record_and_it_round_trips() {
    let document = semio_s_artifact_cad_cad_inferences::default_document();
    let text = crate::export::serializers::artifacts::json::v_rfc8259::any::serialize_text(&document).expect("json");
    let value: serde_json::Value = serde_json::from_str(&text).expect("serde_json");
    assert_eq!(value["schema"].as_str(), Some(document.schema.as_str()));
    assert_eq!(crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(&text).expect("read back"), document);
}
