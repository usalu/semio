//! 🛰️ The `semio/mesh` and `semio/image` hub hops, run through their registered `IoEntry` rows on the neutral vectors of
//! `🧫️fixtures/🛰️hubs.json`. Textures and frames are written and read back by the third-party `png` crate.

use super::*;
use pack::snapshot::ArtifactPack;
use semio_framework::io_schema::IoPayload;
use semio_framework_artifact_reference::Dialect;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{scene_mesh_data, seed_remodeling_mesh};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, remodeling_asset, RemodelingSnapshot};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMeshSnapshot, SemioTopology};
use serde_json::Value;

const MESH: &str = "s.stdio.semio@v1/mesh";
const IMAGE: &str = "s.stdio.semio@v1/image";
const OWN: &str = "s.remodel.remodeling@1/*";

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🛰️hubs.json")).expect("hub vectors")
}

fn numbers<T: serde::de::DeserializeOwned>(value: &Value) -> Vec<T> {
    serde_json::from_value(value.clone()).expect("numbers")
}

fn coordinate(dialect: Dialect) -> String {
    format!("{}@{}/{}", dialect.artifact_kind, dialect.standard.0, dialect.subset.0)
}

/// 🛤️ Runs one registered hop on a snapshot pack and returns the pack and the diagnostic codes.
fn hop(from: &str, into: &str, pack: Vec<u8>) -> Result<(Vec<u8>, Vec<String>), String> {
    let entry = io().entries.iter().find(|entry| coordinate(entry.from) == from && coordinate(entry.into) == into).expect("registered hop");
    let outcome = semio_framework_test_original_snapshot_owners::with_original_native(|control| (entry.run)(&IoPayload::Binary(pack), control)).map_err(|error| error.cause.message().to_string())?;
    let IoPayload::Binary(bytes) = outcome.value else { panic!("a snapshot pack is binary") };
    Ok((bytes, outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.as_str().to_string()).collect()))
}

fn png_bytes(width: u32, height: u32, rgba8: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(rgba8)).expect("third-party png writes");
    bytes
}

fn png_pixels(bytes: &[u8]) -> Vec<u8> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("third-party png reads the header");
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).expect("third-party png reads the frame");
    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight));
    pixels.truncate(info.buffer_size());
    pixels
}

/// 🔺️ The neutral textured triangle and two coloured points as a `semio/mesh`.
fn source_mesh(vectors: &Value) -> SemioMeshSnapshot {
    let positions: Vec<f64> = numbers(&vectors["positions"]);
    let uvs: Vec<f64> = numbers(&vectors["uvs"]);
    let points: Vec<f64> = numbers(&vectors["points"]);
    let colors: Vec<u8> = numbers(&vectors["pointColors"]);
    let point = |p: &[f64]| serde_json::json!({ "x": p[0], "y": p[1], "z": p[2] });
    let texture = png_bytes(vectors["texture"]["width"].as_u64().unwrap() as u32, vectors["texture"]["height"].as_u64().unwrap() as u32, &numbers::<u8>(&vectors["texture"]["rgba8"]));
    let json = serde_json::json!({
        "schema": "stdio.semio.mesh",
        "meshes": [
            { "id": "surface", "primitives": [{ "id": "t", "topology": "triangles", "positions": positions.chunks(3).map(point).collect::<Vec<_>>(), "normals": [], "uvs": uvs.chunks(2).map(|uv| serde_json::json!({ "u": uv[0], "v": uv[1] })).collect::<Vec<_>>(), "colors": [], "indices": numbers::<u32>(&vectors["indices"]), "materialId": "m" }] },
            { "id": "cloud", "primitives": [{ "id": "p", "topology": "points", "positions": points.chunks(3).map(point).collect::<Vec<_>>(), "normals": [], "uvs": [], "colors": colors.chunks(3).map(|c| serde_json::json!({ "r": f32::from(c[0]) / 255.0, "g": f32::from(c[1]) / 255.0, "b": f32::from(c[2]) / 255.0, "a": 1.0 })).collect::<Vec<_>>(), "indices": [] }] }
        ],
        "materials": [{ "id": "m", "baseColor": { "r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0 }, "metallic": 0.0, "roughness": 1.0, "baseColorTexture": "x" }],
        "textures": []
    });
    let mut mesh: SemioMeshSnapshot = semio_framework_pack_json::from_json_str(&json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mesh vectors");
    mesh.textures.push(semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioTexture { id: "x".into(), mime: "image/png".into(), bytes: texture });
    mesh
}

#[test]
fn the_hub_rows_match_the_neutral_descriptor() {
    let rows: Vec<Value> = io()
        .entries
        .iter()
        .filter(|entry| [entry.from, entry.into].iter().any(|dialect| dialect.artifact_kind == "s.stdio.semio"))
        .map(|entry| serde_json::json!({ "from": coordinate(entry.from), "into": coordinate(entry.into), "fidelity": format!("{:?}", entry.fidelity), "sniffs": entry.sniff.is_some() }))
        .collect();
    assert_eq!(Value::Array(rows), fixture()["entries"]);
}

#[test]
fn a_textured_mesh_and_a_coloured_cloud_survive_the_mesh_hub() {
    let vectors = &fixture()["mesh"];
    let source = source_mesh(vectors);
    let (native, lost_in) = hop(MESH, OWN, source.encode_pack()).expect("imports");
    let (pack, lost_out) = hop(OWN, MESH, native).expect("exports");
    assert_eq!((lost_in, lost_out), (Vec::<String>::new(), Vec::<String>::new()));
    let back = SemioMeshSnapshot::decode_pack(&pack).expect("mesh pack");
    let primitives: Vec<_> = back.meshes.iter().flat_map(|mesh| &mesh.primitives).collect();
    assert_eq!(primitives.len(), 2, "one surface and one cloud");
    let original: Vec<_> = source.meshes.iter().flat_map(|mesh| &mesh.primitives).collect();
    assert_eq!((primitives[0].topology, primitives[1].topology), (SemioTopology::Triangles, SemioTopology::Points));
    assert_eq!(primitives[0].positions, original[0].positions);
    assert_eq!(primitives[0].uvs, original[0].uvs);
    assert_eq!(primitives[0].indices, original[0].indices);
    assert_eq!(primitives[1].positions, original[1].positions);
    assert_eq!(primitives[1].colors, original[1].colors);
    assert_eq!(back.textures.len(), 1);
    assert_eq!(back.textures[0].bytes, source.textures[0].bytes, "the texture file travels unchanged");
    assert_eq!(png_pixels(&back.textures[0].bytes), numbers::<u8>(&vectors["texture"]["rgba8"]));
}

#[test]
fn source_frames_survive_the_image_hub() {
    let vectors = &fixture()["image"];
    let (width, height) = (vectors["width"].as_u64().unwrap() as u32, vectors["height"].as_u64().unwrap() as u32);
    let frames: Vec<SemioImageFrame> = vectors["frames"].as_array().unwrap().iter().map(|frame| SemioImageFrame { delay_ms: frame["delayMs"].as_u64().unwrap() as u32, rgba8: numbers(&frame["rgba8"]) }).collect();
    let source = SemioImageSnapshot { width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: frames.clone(), ..SemioImageSnapshot::default() };
    let (native, lost_in) = hop(IMAGE, OWN, source.encode_pack()).expect("imports");
    let scene = RemodelingSnapshot::decode_pack(&native).expect("native pack");
    for (frame, stored) in frames.iter().zip(&scene.streams[0].frames) {
        let asset = remodeling_asset(&scene, &stored.asset_id).expect("a stored frame");
        assert_eq!(png_pixels(&base64_codec::base64_standard_decode(asset.data.as_bytes()).unwrap()), frame.rgba8);
    }
    let (pack, lost_out) = hop(OWN, IMAGE, native).expect("exports");
    assert_eq!((lost_in, lost_out), (Vec::<String>::new(), Vec::<String>::new()));
    assert_eq!(SemioImageSnapshot::decode_pack(&pack).expect("image pack"), source);
}

#[test]
fn what_a_hub_cannot_hold_is_named_and_a_placeholder_is_never_exported() {
    let empty = default_remodeling_scene().encode_pack();
    assert!(hop(OWN, MESH, empty.clone()).unwrap_err().contains("neither a surface nor a point cloud"));
    assert!(hop(OWN, IMAGE, empty).unwrap_err().contains("no readable source frame"));
    let vectors = fixture();
    let (native, _) = hop(MESH, OWN, source_mesh(&vectors["mesh"]).encode_pack()).expect("imports");
    let mut scene = RemodelingSnapshot::decode_pack(&native).expect("native pack");
    let frame = SemioImageFrame { delay_ms: 0, rgba8: vec![9; 4] };
    let still = SemioImageSnapshot { width: 1, height: 1, colorspace: SemioColorspace::Rgb, bit_depth: 8, frames: vec![frame], ..SemioImageSnapshot::default() };
    let (framed, lost) = hop(IMAGE, OWN, still.encode_pack()).expect("imports");
    assert_eq!(lost, ["remodeling.image.color-layout"]);
    let mut framed = RemodelingSnapshot::decode_pack(&framed).expect("native pack");
    seed_remodeling_mesh(&mut framed, &scene_mesh_data(&scene).expect("surface")).expect("seeds the surface");
    framed.results.sparse = scene.results.sparse.take();
    let scene = framed;
    let (_, lost) = hop(OWN, MESH, scene.encode_pack()).expect("exports the geometry");
    assert_eq!(lost, ["remodeling.mesh.media"]);
    let (_, lost) = hop(OWN, IMAGE, scene.encode_pack()).expect("exports the frames");
    assert_eq!(lost, ["remodeling.image.geometry"]);
    let mut lines = source_mesh(&vectors["mesh"]);
    lines.meshes[1].primitives[0].topology = SemioTopology::Lines;
    let (_, lost) = hop(MESH, OWN, lines.encode_pack()).expect("imports the surface");
    assert_eq!(lost, ["remodeling.mesh.lines"]);
}
