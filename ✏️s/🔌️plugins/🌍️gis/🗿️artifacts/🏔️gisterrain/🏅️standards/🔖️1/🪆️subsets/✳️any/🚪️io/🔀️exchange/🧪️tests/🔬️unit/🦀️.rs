use super::*;
use std::io::Cursor;

#[derive(serde::Deserialize)]
struct Fixture {
    terrain: Terrain,
    cases: Vec<Case>,
    refusals: Vec<Refused>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Terrain {
    exaggeration: f64,
    bounds: [f64; 4],
    rows_millimetres: Vec<Vec<i32>>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    name: String,
    format: String,
    file: String,
    rows_millimetres: Vec<Vec<i32>>,
    missing: Vec<usize>,
    notices: Vec<String>,
}

#[derive(serde::Deserialize)]
struct Refused {
    name: String,
    format: String,
    file: String,
    error: String,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("neutral exchange fixture")
}

fn terrain() -> GisTerrainSnapshot {
    let Terrain { exaggeration, bounds, rows_millimetres } = fixture().terrain;
    GisTerrainSnapshot { exaggeration, elevation_source: Some(ElevationSource { rows_millimetres, bounds, missing_samples: None }), ..Default::default() }
}

fn heights() -> Vec<f64> {
    fixture().terrain.rows_millimetres.iter().flatten().map(|&value| f64::from(value) / 1000.0).collect()
}

/// ⚖️ The heights a third-party reader found are the authored ones, each grid value present and none outside.
fn assert_true_heights(read: &[f64]) {
    for expected in heights() {
        assert!(read.iter().any(|value| (value - expected).abs() < 2e-3), "height {expected} is absent from {read:?}");
    }
    assert!(read.iter().all(|value| heights().iter().any(|expected| (value - expected).abs() < 2e-3)), "{read:?}");
}

fn name_of(notice: &Notice) -> String {
    format!("{notice:?}").split(['(', ' ', '{']).next().unwrap_or_default().to_owned()
}

#[test]
fn fixture_files_are_sampled_into_the_elevation_grid() {
    for case in fixture().cases {
        let (imported, notices) = import_snapshot(&case.format, case.file.as_bytes(), &GisTerrainSnapshot::default()).unwrap_or_else(|error| panic!("{}: {error}", case.name));
        let source = imported.elevation_source.expect("an elevation source");
        assert!(source.is_valid(), "{}", case.name);
        assert_eq!(source.rows_millimetres, case.rows_millimetres, "{}", case.name);
        let mut missing = MissingSamples::new(source.rows_millimetres.iter().map(Vec::len).sum()).expect("mask");
        case.missing.iter().for_each(|&node| missing.mark_missing(node));
        assert_eq!(source.missing_samples, missing.encode(), "{}", case.name);
        assert_eq!(notices.iter().map(name_of).collect::<Vec<_>>(), case.notices, "{}", case.name);
    }
}

#[test]
fn unreadable_files_are_refused() {
    for case in fixture().refusals {
        let error = import_snapshot(&case.format, case.file.as_bytes(), &GisTerrainSnapshot::default()).expect_err(&case.name);
        assert!(format!("{error:?}").starts_with(&case.error), "{}: {error:?}", case.name);
    }
}

#[test]
fn every_format_round_trips_the_authored_grid() {
    let original = terrain();
    for format in ["gltf", "glb", "obj", "stl", "ply", "las", "dwg", "dxf", "json", "txt"] {
        let file = export_file(&original, format).unwrap_or_else(|error| panic!("{format}: {error}"));
        let (imported, _) = import_snapshot(format, &file.bytes, &original).unwrap_or_else(|error| panic!("{format}: {error}"));
        assert_eq!(imported.elevation_source, original.elevation_source, "{format}");
        assert_eq!(imported.exaggeration, original.exaggeration, "{format}");
    }
}

#[test]
fn a_mesh_export_says_what_it_leaves_out() {
    let names = |format| export_file(&terrain(), format).expect(format).notices.iter().map(name_of).collect::<Vec<_>>();
    assert_eq!(names("obj"), ["ExaggerationNotApplied", "NoReferenceSystem"]);
    assert!(names("png").is_empty());
    assert!(names("json").is_empty());
}

#[test]
fn the_gltf_crate_reads_gltf_and_glb() {
    for format in ["gltf", "glb"] {
        let (document, buffers, _) = gltf::import_slice(export_bytes(&terrain(), format).expect(format)).expect(format);
        let primitive = document.meshes().next().expect("mesh").primitives().next().expect("primitive");
        let positions: Vec<[f32; 3]> = primitive.reader(|buffer| Some(&buffers[buffer.index()])).read_positions().expect("positions").collect();
        assert_true_heights(&positions.iter().map(|point| f64::from(point[1])).collect::<Vec<_>>());
    }
}

#[test]
fn tobj_reads_the_obj() {
    let bytes = export_bytes(&terrain(), "obj").expect("obj");
    let (models, _) = tobj::load_obj_buf(&mut Cursor::new(bytes), &tobj::LoadOptions::default(), |_| Ok((Vec::new(), Default::default()))).expect("tobj reads");
    assert_true_heights(&models.iter().flat_map(|model| model.mesh.positions.chunks_exact(3).map(|point| f64::from(point[2]))).collect::<Vec<_>>());
}

#[test]
fn stl_io_reads_the_stl_and_its_binary_form_imports() {
    let bytes = export_bytes(&terrain(), "stl").expect("stl");
    let mesh = stl_io::read_stl(&mut Cursor::new(bytes)).expect("stl_io reads");
    assert_eq!(mesh.faces.len(), 8);
    assert_true_heights(&mesh.vertices.iter().map(|vertex| f64::from(vertex[2])).collect::<Vec<_>>());
    let triangles: Vec<stl_io::Triangle> = mesh.faces.iter().map(|face| stl_io::Triangle { normal: face.normal, vertices: face.vertices.map(|vertex| mesh.vertices[vertex]) }).collect();
    let mut binary = Vec::new();
    stl_io::write_stl(&mut binary, triangles.iter()).expect("binary stl");
    let (imported, _) = import_snapshot("stl", &binary, &terrain()).expect("binary stl imports");
    assert_eq!(imported.elevation_source, terrain().elevation_source);
}

#[test]
fn ply_rs_reads_the_ply() {
    let bytes = export_bytes(&terrain(), "ply").expect("ply");
    let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut Cursor::new(bytes)).expect("ply-rs reads");
    let height = |vertex: &ply_rs::ply::DefaultElement| match vertex["z"] {
        ply_rs::ply::Property::Float(value) => f64::from(value),
        ply_rs::ply::Property::Double(value) => value,
        ref other => panic!("unexpected z {other:?}"),
    };
    assert_true_heights(&ply.payload["vertex"].iter().map(height).collect::<Vec<_>>());
}

#[test]
fn the_las_crate_reads_the_las() {
    let mut reader = las::Reader::new(Cursor::new(export_bytes(&terrain(), "las").expect("las"))).expect("las reads");
    assert_true_heights(&reader.points().map(|point| point.expect("point").z).collect::<Vec<_>>());
}

#[test]
fn the_dxf_crate_reads_the_dxf() {
    let drawing = dxf::Drawing::load(&mut Cursor::new(export_bytes(&terrain(), "dxf").expect("dxf"))).expect("dxf reads");
    let read: Vec<f64> = drawing.entities().filter_map(|entity| match &entity.specific {
        dxf::entities::EntityType::Face3D(face) => Some([face.first_corner.z, face.second_corner.z, face.third_corner.z]),
        _ => None,
    }).flatten().collect();
    assert_true_heights(&read);
}

#[test]
fn the_png_crate_reads_the_picture() {
    let bytes = export_bytes(&terrain(), "png").expect("png");
    let reader = png::Decoder::new(Cursor::new(bytes)).read_info().expect("png reads");
    assert!(reader.info().width > 0 && reader.info().height > 0);
}

#[test]
fn the_heightmap_and_the_geotiff_hold_the_authored_heights() {
    use crate::standards::v1::subsets::any::io::elevation_raster::{ImportOptions, import};
    let original = terrain();
    let source = original.elevation_source.as_ref().expect("grid");
    let lowest = f64::from(*source.rows_millimetres.iter().flatten().min().expect("sample")) / 1000.0;
    let highest = f64::from(*source.rows_millimetres.iter().flatten().max().expect("sample")) / 1000.0;
    let picture = export_file(&original, "heightmap-png").expect("heightmap");
    assert_eq!((picture.name.as_str(), picture.mime), ("terrain-heightmap.png", "image/png"));
    let mut reader = png::Decoder::new(Cursor::new(&picture.bytes)).read_info().expect("png reads");
    let mut greys = vec![0; reader.output_buffer_size().expect("size")];
    let info = reader.next_frame(&mut greys).expect("frame");
    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Grayscale, png::BitDepth::Sixteen));
    let (columns, rows) = source.dimensions().expect("dimensions");
    for (index, grey) in greys.chunks_exact(2).take(columns * rows).enumerate() {
        let metres = lowest + (highest - lowest) * f64::from(u16::from_be_bytes([grey[0], grey[1]])) / 65_535.0;
        let expected = f64::from(source.rows_millimetres[rows - 1 - index / columns][index % columns]) / 1000.0;
        assert!((metres - expected).abs() <= (highest - lowest) / 65_535.0 + 1e-3, "{index}: {metres} != {expected}");
    }
    let texts: Vec<_> = reader.info().uncompressed_latin1_text.iter().map(|entry| (entry.keyword.as_str(), entry.text.as_str())).collect();
    assert_eq!(texts, [("Geographic Bounds", source.bounds.map(|edge| edge.to_string()).join(" ").as_str())]);
    let payload = format!("data:image/png;base64,{}", base64_codec_standard(&picture.bytes));
    let (reopened, _) = import(&payload, ImportOptions { name: "terrain-heightmap.png", lowest, highest, ..Default::default() }, &GisTerrainSnapshot::default()).expect("heightmap reads");
    assert_eq!(reopened.bounds, source.bounds, "the picture keeps its place");
    let raster = export_file(&original, "geotiff").expect("geotiff");
    assert_eq!((raster.name.as_str(), raster.mime), ("terrain.tif", "image/tiff"));
    let payload = format!("data:image/tiff;base64,{}", base64_codec_standard(&raster.bytes));
    let (imported, _) = import(&payload, ImportOptions { name: "terrain.tif", ..Default::default() }, &GisTerrainSnapshot::default()).expect("geotiff reads");
    assert_eq!(imported.rows_millimetres, source.rows_millimetres);
    assert!(imported.bounds.iter().zip(source.bounds).all(|(a, b)| (a - b).abs() < 1e-9));
}

fn base64_codec_standard(bytes: &[u8]) -> String {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let bits = chunk.iter().enumerate().fold(0_u32, |bits, (index, &byte)| bits | u32::from(byte) << (16 - 8 * index));
        for index in 0..4 {
            out.push(if index <= chunk.len() { char::from(alphabet[(bits >> (18 - 6 * index)) as usize & 63]) } else { '=' });
        }
    }
    out
}
