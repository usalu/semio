import json, os, re
P = "/Users/ueli/Documents/semio/✏️s"
root = P + "/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d"
S = root + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
def read(p): return open(p, encoding="utf-8").read()
def write(p, t): open(p, "w", encoding="utf-8").write(t)
def sub(p, old, new, count=1):
    t = read(p); assert old in t, (p, old)
    write(p, t.replace(old, new) if count == 0 else t.replace(old, new, count))

fx = S + "/🧪️tests/🧫️fixtures/🚪️io/🗿️artifact-surface.json"
sub(fx, '"preparedGeometry": ["stl", "obj", "ply", "gltf", "las", "dwg"]', '"preparedGeometry": ["stl", "obj", "ply", "gltf", "glb", "las", "dwg", "png"]')
sub(fx, '"exportInputs": { "document": ["txt"]', '"exportInputs": { "document": ["json", "txt"]')
sub(fx, '    { "id": "las", "labelEn"', '    { "id": "glb", "labelEn": "GLB Mesh (binary glTF)", "labelDe": "GLB-Netz (binäres glTF)", "kindId": "s.stdio.gltf.standard.2-0.representation.binary", "extension": ".glb", "mime": "model/gltf-binary", "binary": true, "filename": "generation3d.glb", "geometry": true },\n    { "id": "las", "labelEn"')
sub(fx, '    { "id": "txt", "labelEn"', '    { "id": "png", "labelEn": "PNG Image", "labelDe": "PNG-Bild", "kindId": "s.stdio.png.standard.1-2.representation.document", "extension": ".png", "mime": "image/png", "binary": true, "filename": "generation3d.png", "geometry": true },\n    { "id": "json", "labelEn": "Generation JSON", "labelDe": "Generation-JSON", "kindId": "s.stdio.json.standard.rfc8259.representation.document", "extension": ".json", "mime": "application/json", "binary": false, "filename": "generation3d.json", "geometry": false },\n    { "id": "txt", "labelEn"')
sub(fx, '    { "id": "dwg", "extension": ".dwg" },', '    { "id": "glb", "extension": ".glb" },\n    { "id": "dwg", "extension": ".dwg" },')
sub(fx, '".stl,.obj,.ply,.gltf,.dwg,.json,.txt"', '".stl,.obj,.ply,.gltf,.glb,.dwg,.json,.txt"')

t = S + "/🚪️io/🧪️tests/🗿️artifact-surface/🦀️.rs"
sub(t, '''    let mut claimed: Vec<String> = export_stdio_kinds().iter().map(|kind| kind.trim_start_matches("stdio.").to_string()).collect();
    claimed.sort_unstable();
    let mut offered = declared.clone();
    offered.sort_unstable();
    assert_eq!(offered, claimed, "the picker and `export_stdio_kinds` must name the same formats");''', '''    assert_eq!(offered_artifacts(&document_io::EXPORT_FORMATS), claimed_artifacts(export_stdio_kinds()), "the picker and `export_stdio_kinds` must name the same formats");''')
sub(t, '''    let mut offered = declared;
    offered.sort_unstable();
    let mut registry: Vec<String> = import_stdio_kinds().iter().map(|kind| kind.trim_start_matches("stdio.").to_string()).collect();
    registry.sort_unstable();
    assert_eq!(offered, registry, "offered must be exactly `import_stdio_kinds`");''', '''    assert_eq!(offered_artifacts(&document_io::IMPORT_FORMATS), claimed_artifacts(import_stdio_kinds()), "offered must be exactly `import_stdio_kinds`");''')
sub(t, "//#endregion 🧫️Fixture\n", '''
/// 🗂️ The stdio artifacts a picker's rows belong to; several rows (gltf, glb) may share one.
fn offered_artifacts(rows: &[document_io::Generation3dFormatRow]) -> std::collections::BTreeSet<String> {
    rows.iter().map(|row| row.kind_id.split('.').nth(2).expect("a representation id names its artifact").to_string()).collect()
}

fn claimed_artifacts(kinds: &[&str]) -> std::collections::BTreeSet<String> {
    kinds.iter().map(|kind| kind.trim_start_matches("stdio.").to_string()).collect()
}
//#endregion 🧫️Fixture
''')
sub(t, 'export_geometry(&unit_cube_semio_mesh(), "step").expect_err("`step` is not', 'export_geometry(&unit_cube_semio_mesh(), "ifc").expect_err("`ifc` is not')
sub(t, 'assert!(message.contains("step"), "the refusal', 'assert!(message.contains("ifc"), "the refusal')
sub(t, 'import_row_for_name("model.step").expect_err("`.step` is not', 'import_row_for_name("model.ifc").expect_err("`.ifc` is not')
sub(t, 'assert!(error.contains("model.step")', 'assert!(error.contains("model.ifc")')
sub(t, '''        assert!(!bytes.is_empty(), "{id}: an export must write bytes");
        let back''', '''        assert!(!bytes.is_empty(), "{id}: an export must write bytes");
        if id == "png" {
            continue;
        }
        let back''')
sub(t, '"gltf" => import_leaves::gltf::v2_0::any::mesh_from_bytes(&bytes),', '"gltf" | "glb" => import_leaves::gltf::v2_0::any::mesh_from_bytes(&bytes),')
sub(t, 'assert_eq!(exports, vec!["s.stdio.txt"]);', 'assert_eq!(exports, vec!["s.stdio.txt", "s.stdio.json"]);')
sub(t, 'document_io::export_document(&document).expect', 'document_io::export_document(&document, "txt").expect')

unit = S + "/✏️editor/🧪️tests/🔬️unit"
for f in os.listdir(unit):
    p = os.path.join(unit, f)
    p = p + "/🦀️.rs" if os.path.isdir(p) else p
    if p.endswith(".rs") and os.path.exists(p):
        s = read(p)
        n = re.sub(r'(document_io::export_document\(&\w+)\)', r'\1,"txt")', s)
        if n != s: write(p, n)

rt = S + "/🚪️io/🧪️tests/🔁️round-trip/🦀️.rs"
sub(rt, "// 📄️ The user-facing surface those", '''#[path = "../../📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🧪️tests/🔁️round-trip/🦀️.rs"]
mod png;
#[path = "../../📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔁️round-trip/🦀️.rs"]
mod json;
// 📄️ The user-facing surface those''')

gltf = S + "/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🧪️tests/🔁️round-trip/🦀️.rs"
if "glb_export" not in read(gltf):
    write(gltf, read(gltf) + '''
#[test]
fn glb_export_is_a_binary_container_the_third_party_gltf_reader_opens_as_the_cube() {
    let bytes = export::serialize_mesh_glb_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as glb");
    assert_eq!(&bytes[..4], b"glTF", "a .glb starts with the container magic");
    let (document, buffers, _) = gltf::import_slice(&bytes).expect("the gltf crate opens our glb");
    let primitive = document.meshes().next().expect("one mesh").primitives().next().expect("one primitive");
    let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
    let points: Vec<_> = reader.read_positions().expect("positions").collect();
    let indices: Vec<_> = reader.read_indices().expect("indices").into_u32().collect();
    let triangles: Vec<[[f64; 3]; 3]> = indices.chunks_exact(3).map(|face| [0, 1, 2].map(|corner| points[face[corner] as usize].map(f64::from))).collect();
    let (volume, min, max) = crate::oracle_volume_and_bounds(&triangles);
    crate::assert_close("glb: volume", volume, 1.0);
    for axis in 0..3 {
        crate::assert_close("glb: min", min[axis], 0.0);
        crate::assert_close("glb: max", max[axis], 1.0);
    }
}

#[test]
fn glb_round_trip_preserves_the_unit_cube_as_editable_polygon_geometry() {
    let bytes = export::serialize_mesh_glb_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as glb");
    let document = import::deserialize_bytes(&bytes).expect("glb imports into an editable document");
    assert_imported_polygon_is_unit_cube("glb editable import", document);
}
''')

d = S + "/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🧪️tests/🔁️round-trip"
os.makedirs(d, exist_ok=True)
write(d + "/🦀️.rs", '''//! 📷️ png export: the committed unit cube as an isometric picture, read back by the third-party `png` crate.

use crate::unit_cube_semio_mesh;
use semio_s_artifact_procedural_3d_io_export::serializers::artifacts::png::v1_2::any as export;

#[test]
fn png_export_is_a_picture_of_the_cube_the_third_party_reader_decodes() {
    let bytes = export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().expect("the png crate reads our header");
    let mut pixels = vec![0; reader.output_buffer_size().expect("bounded picture")];
    let info = reader.next_frame(&mut pixels).expect("the png crate decodes our picture");
    let (width, height) = (info.width as usize, info.height as usize);
    assert_eq!((width, height), (512, 512));
    let channels = info.line_size / width;
    let pixel = |x: usize, y: usize| pixels[y * info.line_size + x * channels..][..3].to_vec();
    assert_eq!(pixel(0, 0), vec![255, 255, 255], "the ground is white");
    assert_ne!(pixel(width / 2, height / 2), vec![255, 255, 255], "the cube covers the centre");
}
''')

d = S + "/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔁️round-trip"
os.makedirs(d, exist_ok=True)
write(d + "/🦀️.rs", '''//! 🔣️ json round trip: an imported cube document out as JSON, read by `serde_json`, and back through the import leaf.

use crate::retire_document;
use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_mesh_bridge as mesh_bridge;

#[test]
fn json_export_is_read_by_serde_json_and_round_trips_the_whole_document() {
    let document = mesh_bridge::import_mesh_data(&crate::unit_cube_mesh_data()).expect("a cube document");
    let expected = semio_framework_value::ToValue::to_value(&document);
    let export = document_io::export_document(&document, "json").expect("json export");
    retire_document(document);
    assert_eq!(export.filename, "generation3d.json");
    let independent: serde_json::Value = serde_json::from_str(&export.data).expect("serde_json reads our export");
    assert_eq!(independent["hostSnapshot"]["widgets"].as_array().expect("widgets").len(), 3);
    let back = document_io::import_document(&export.filename, &export.data).expect("our json re-imports");
    let actual = semio_framework_value::ToValue::to_value(&back);
    retire_document(back);
    assert_eq!(actual, expected);
}
''')

su = S + "/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json"
sub(su, '''  "diagnostics": [
''', '''  "diagnostics": [
    { "case": 0, "format": "glb", "codes": [] },
    { "case": 0, "format": "png", "codes": ["normal", "uv", "picture"] },
    { "case": 1, "format": "json", "codes": [] },
''')

sch = S + "/🧬️schema/🔣️.json"
t = read(sch)
a = t.index('"Generation3dExportRequest"'); b = t.index('"widgetId"', a)
seg = t[a:b].replace('"gltf",', '"gltf",\n            "glb",', 1).replace('"dwg",', '"dwg",\n            "png",\n            "json",', 1)
write(sch, t[:a] + seg + t[b:])
aw = S + "/✏️editor/🎮️commands/🧩️add-widget"
for p in (aw + "/🧬️schema/🔣️.json", aw + "/🧪️tests/🧫️fixtures/🔣️.json"):
    t = read(p)
    t, n1 = re.subn(r'("gltf",\n(\s+))("las",)', r'\1"glb",\n\2\3', t, 1)
    t, n2 = re.subn(r'("dwg",\n(\s+))("txt")', r'\1"png",\n\2"json",\n\2\3', t, 1)
    assert n1 == 1 and n2 == 1, p
    write(p, t)
sub(S + "/✏️editor/🎮️commands/🎚️set-widget-input/🧪️tests/🔬️unit/🟦️.ts", '["stl","obj","ply","gltf","las","dwg","txt"]', '["stl","obj","ply","gltf","glb","las","dwg","png","json","txt"]')

ts = P + "/🧪️tests/🏘️plugin-composition/🌀️procedural-formats/🟦️.ts"
sub(ts, 'gltf: ["normal", "uv", "color", "material", "texture", "custom"], obj:', 'gltf: ["normal", "uv", "color", "material", "texture", "custom"], glb: ["normal", "uv", "color", "material", "texture", "custom"], png: ["color", "material"], json: ["normal", "uv", "color", "material", "texture", "custom"], obj:')
sub(ts, 'if (format === "txt") return [];', 'if (format === "txt" || format === "json") return [];')
sub(ts, 'if (format !== "gltf" && supported.includes', 'if (format !== "gltf" && format !== "glb" && supported.includes')
sub(ts, '  const levels = format === "ply"', '  if (format === "png" && meshes.length) add("picture", "PNG holds one fixed isometric picture of the surfaces and cannot be imported back as geometry.", "PNG enthält ein festes isometrisches Bild der Flächen und kann nicht wieder als Geometrie importiert werden.");\n  const levels = format === "ply"')

cargo = root + "/📦️packages/🦀️rust/Cargo.toml"
sub(cargo, 'parry3d = "0.17"\n', 'parry3d = "0.17"\ngltf = { version = "1.4", default-features = false, features = ["import", "utils"] }\npng = "0.18.1"\n')

m = P + "/🔌️plugins/🧪️tests/🔀️io-mesh/🧫️fixtures/🔣️.json"
