import json, os, re
P = "/Users/ueli/Documents/semio/✏️s"
root = P + "/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d"
S = root + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
def read(p): return open(p, encoding="utf-8").read()
def write(p, t):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf-8").write(t)
def sub(p, old, new, count=1):
    t = read(p); assert old in t, (p, old)
    write(p, t.replace(old, new, count))

def lines(*pairs):
    return "".join(f"{code}\n{value}\n" for code, value in pairs)
face = [(0, "3DFACE"), (8, "floor"), (10, 0), (20, 0), (30, 0), (11, 1), (21, 0), (31, 0), (12, 1), (22, 1), (32, 0), (13, 0), (23, 1), (33, 0)]
line = [(0, "LINE"), (8, "floor"), (10, 0), (20, 0), (30, 0), (11, 2), (21, 2), (31, 0)]
drawing = lines((0, "SECTION"), (2, "ENTITIES"), *face, *line, (0, "ENDSEC"), (0, "EOF"))
write(S + "/🚪️io/🧪️tests/🧫️fixtures/📐️cad-exchange/🔣️.json", json.dumps({
    "dxf": {"name": "plan.dxf", "text": drawing, "triangles": 2, "area": 1.0, "skipped": [["LINE", 1]], "notice": {"en": "DXF entities without a surface were not imported: 1× LINE.", "de": "DXF-Objekte ohne Fläche wurden nicht importiert: 1× LINE."}},
    "step": {"metreUnit": "$,.METRE.", "millimetreUnit": ".MILLI.,.METRE.", "openTriangles": 11, "secondPartOffset": 3.0},
}, ensure_ascii=False, indent=2) + "\n")

write(S + "/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🧪️tests/🔁️round-trip/🦀️.rs", '''//! 🖋️ dxf round trip: the committed cube out as `3DFACE`s read by the third-party `dxf` crate, back through the import leaf, and a hand-written drawing with a surface and a line.

use crate::{assert_imported_polygon_is_unit_cube, unit_cube_semio_mesh, CAD_EXCHANGE_JSON};
use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_io_export::serializers::artifacts::dxf::v_r12::any as export;
use semio_s_artifact_procedural_3d_io_import::deserializers::artifacts::dxf::v_r12::any as import;

#[test]
fn dxf_export_is_twelve_faces_the_third_party_reader_measures_as_the_cube() {
    let bytes = export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as dxf");
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(&bytes)).expect("the dxf crate reads our drawing");
    let triangles: Vec<[[f64; 3]; 3]> = drawing
        .entities()
        .filter_map(|entity| match &entity.specific {
            dxf::entities::EntityType::Face3D(face) => Some([&face.first_corner, &face.second_corner, &face.third_corner].map(|point| [point.x, point.y, point.z])),
            _ => None,
        })
        .collect();
    assert_eq!(triangles.len(), 12);
    let (volume, min, max) = crate::oracle_volume_and_bounds(&triangles);
    crate::assert_close("dxf: volume", volume, 1.0);
    for axis in 0..3 {
        crate::assert_close("dxf: min", min[axis], 0.0);
        crate::assert_close("dxf: max", max[axis], 1.0);
    }
    assert_imported_polygon_is_unit_cube("dxf", import::deserialize_bytes(&bytes).expect("our dxf re-imports"));
}

#[test]
fn dxf_import_reports_the_entities_without_a_surface_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(CAD_EXCHANGE_JSON).expect("fixture");
    let case = &fixture["dxf"];
    let bytes = case["text"].as_str().expect("drawing").as_bytes();
    let drawing = dxf::Drawing::load(&mut std::io::Cursor::new(bytes)).expect("the dxf crate reads the fixture");
    assert_eq!(drawing.entities().count(), 2);
    assert_eq!(crate::triangles_of(&import::mesh_from_bytes(bytes).expect("the face imports")).len() as u64, case["triangles"].as_u64().expect("triangles"));
    let skipped: Vec<(String, usize)> = case["skipped"].as_array().expect("skipped").iter().map(|row| (row[0].as_str().expect("kind").to_string(), row[1].as_u64().expect("count") as usize)).collect();
    assert_eq!(import::skipped_entities(bytes).expect("the fixture parses"), skipped);
    let diagnostics = document_io::import_diagnostics("dxf", bytes).expect("diagnostics");
    assert_eq!(diagnostics.len(), 1);
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        assert_eq!(diagnostics[0].label.resolve(semio_ui_locale::Terminology::Native, locale).to_string(), case["notice"][language].as_str().expect("notice"));
    }
}

#[test]
fn a_drawing_without_any_surface_is_refused_and_names_what_it_holds() {
    let text = "0\\nSECTION\\n2\\nENTITIES\\n0\\nLINE\\n8\\n0\\n10\\n0\\n20\\n0\\n30\\n0\\n11\\n1\\n21\\n1\\n31\\n0\\n0\\nENDSEC\\n0\\nEOF\\n";
    let error = import::deserialize_bytes(text.as_bytes()).err().expect("no surface, no document").to_string();
    assert!(error.contains("1 LINE"), "{error}");
}
''')

write(S + "/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🧪️tests/🔁️round-trip/🦀️.rs", '''//! 📐️ step round trip: the committed cube out as a faceted solid parsed by the third-party `ruststep` crate and back through the import leaf, plus the open, two-part and millimetre cases.

use crate::{assert_imported_polygon_is_unit_cube, unit_cube_mesh_data, unit_cube_semio_mesh, CAD_EXCHANGE_JSON};
use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_io_export::serializers::artifacts::step::v_ap214::any as export;
use semio_s_artifact_procedural_3d_io_import::deserializers::artifacts::step::v_ap214::any as import;

fn records(bytes: &[u8], name: &str) -> usize {
    let exchange: ruststep::ast::Exchange = std::str::from_utf8(bytes).expect("utf8").parse().expect("ruststep reads our exchange");
    exchange.data.iter().flat_map(|section| &section.entities).filter(|entity| matches!(entity, ruststep::ast::EntityInstance::Simple { record, .. } if record.name == name)).count()
}

fn fixture() -> serde_json::Value {
    serde_json::from_str::<serde_json::Value>(CAD_EXCHANGE_JSON).expect("fixture")["step"].clone()
}

#[test]
fn step_export_is_one_faceted_solid_and_round_trips_as_the_cube() {
    let bytes = export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("the unit cube exports as step");
    assert_eq!(records(&bytes, "MANIFOLD_SOLID_BREP"), 1);
    assert_eq!(records(&bytes, "ADVANCED_FACE"), 12);
    let mesh = import::mesh_from_bytes(&bytes).expect("our step re-imports");
    assert_eq!(crate::triangles_of(&mesh).len(), 12);
    crate::assert_oracle_agrees_on_unit_cube("step", &mesh);
    assert_imported_polygon_is_unit_cube("step", import::deserialize_bytes(&bytes).expect("our step imports into a document"));
}

#[test]
fn step_coordinates_follow_the_declared_length_unit() {
    let fixture = fixture();
    let metres = String::from_utf8(export::serialize_mesh_bytes(&unit_cube_semio_mesh()).expect("export")).expect("utf8");
    let millimetres = metres.replace(fixture["metreUnit"].as_str().expect("unit"), fixture["millimetreUnit"].as_str().expect("unit"));
    assert_ne!(metres, millimetres, "the export declares metres");
    let mesh = import::mesh_from_bytes(millimetres.as_bytes()).expect("millimetre file imports");
    let largest = crate::triangles_of(&mesh).iter().flatten().flatten().fold(0.0_f64, |largest, value| largest.max(value.abs()));
    assert!((largest - 0.001).abs() < 1.0e-9, "{largest}");
}

#[test]
fn every_disjoint_part_stays_its_own_solid() {
    let offset = fixture()["secondPartOffset"].as_f64().expect("offset") as f32;
    let mut second = unit_cube_mesh_data();
    second.positions.iter_mut().step_by(3).for_each(|x| *x += offset);
    let meshes = [unit_cube_mesh_data(), second];
    let export = document_io::export_prepared_geometry(&meshes, "step").expect("two solids export");
    assert_eq!(export.filename, "generation3d.step");
    assert_eq!(records(export.data.as_bytes(), "MANIFOLD_SOLID_BREP"), 2);
    let mesh = import::mesh_from_bytes(export.data.as_bytes()).expect("both solids re-import");
    let triangles = crate::triangles_of(&mesh);
    assert_eq!(triangles.len(), 24);
    let (volume, _, max) = crate::oracle_volume_and_bounds(&triangles);
    crate::assert_close("two cubes: volume", volume, 2.0);
    crate::assert_close("two cubes: extent", max[0], 1.0 + f64::from(offset));
}

#[test]
fn an_open_surface_is_refused_and_diagnosed_instead_of_written() {
    let mut open = unit_cube_mesh_data();
    open.indices.truncate(fixture()["openTriangles"].as_u64().expect("count") as usize * 3);
    let meshes = [open];
    let error = document_io::export_prepared_geometry(&meshes, "step").expect_err("an open surface cannot be a solid").to_string();
    assert!(error.contains("open"), "{error}");
    assert!(document_io::format_diagnostics(&meshes, "step").iter().any(|diagnostic| diagnostic.code == "open-surface"));
    assert!(!document_io::format_diagnostics(&[unit_cube_mesh_data()], "step").iter().any(|diagnostic| diagnostic.code == "open-surface"));
}
''')

rt = S + "/🚪️io/🧪️tests/🔁️round-trip/🦀️.rs"
sub(rt, "// 📄️ The user-facing surface those", '''#[path = "../../📤️export/🧵️serializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🧪️tests/🔁️round-trip/🦀️.rs"]
mod dxf_exchange;
#[path = "../../📤️export/🧵️serializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🧪️tests/🔁️round-trip/🦀️.rs"]
mod step_exchange;
// 📄️ The user-facing surface those''')
sub(rt, "//#endregion 🧊️Fixture", '''/// 📐️ The drawing and STEP cases shared by the CAD exchange tests.
pub const CAD_EXCHANGE_JSON: &str = include_str!("../../../🧪️tests/🧫️fixtures/📐️cad-exchange/🔣️.json");
//#endregion 🧊️Fixture''')

cargo = root + "/📦️packages/🦀️rust/Cargo.toml"
text = read(cargo)
add = ""
if "\ndxf = " not in text: add += 'dxf = "0.6"\n'
if "\nruststep = " not in text: add += 'ruststep = "0.4"\n'
if "semio-ui-locale" not in text.split("[dev-dependencies]")[1] and "semio-ui-locale" not in text: add += "semio-ui-locale = { workspace = true }\n"
sub(cargo, 'png = "0.18.1"\n', 'png = "0.18.1"\n' + add)

fx = S + "/🧪️tests/🧫️fixtures/🚪️io/🗿️artifact-surface.json"
sub(fx, '"glb", "las", "dwg", "png"]', '"glb", "las", "dwg", "png", "dxf", "step"]')
marker = '    { "id": "json", "labelEn"'
rows = '    { "id": "dxf", "labelEn": "DXF Drawing", "labelDe": "DXF-Zeichnung", "kindId": "s.stdio.dxf.standard.r12.representation.document", "extension": ".dxf", "mime": "image/vnd.dxf", "binary": false, "filename": "generation3d.dxf", "geometry": true },\n    { "id": "step", "labelEn": "STEP Solids", "labelDe": "STEP-Volumenkörper", "kindId": "s.stdio.step.standard.ap214.representation.document", "extension": ".step", "mime": "model/step", "binary": false, "filename": "generation3d.step", "geometry": true },\n'
sub(fx, marker, rows + marker)
sub(fx, '    { "id": "dwg", "extension": ".dwg" },', '    { "id": "dwg", "extension": ".dwg" },\n    { "id": "dxf", "extension": ".dxf" },\n    { "id": "step", "extension": ".step" },')
sub(fx, '".stl,.obj,.ply,.gltf,.glb,.dwg,.json,.txt"', '".stl,.obj,.ply,.gltf,.glb,.dwg,.dxf,.step,.stp,.json,.txt"')

t = S + "/🚪️io/🧪️tests/🗿️artifact-surface/🦀️.rs"
sub(t, '"gltf" | "glb" => import_leaves::gltf::v2_0::any::mesh_from_bytes(&bytes),', '"gltf" | "glb" => import_leaves::gltf::v2_0::any::mesh_from_bytes(&bytes),\n            "dxf" => import_leaves::dxf::v_r12::any::mesh_from_bytes(&bytes),\n            "step" => import_leaves::step::v_ap214::any::mesh_from_bytes(&bytes),')

su = S + "/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json"
sub(su, '''    { "case": 1, "format": "json", "codes": [] },
''', '''    { "case": 1, "format": "json", "codes": [] },
    { "case": 0, "format": "dxf", "codes": ["normal", "uv", "color"] },
    { "case": 0, "format": "step", "codes": ["normal", "uv", "color", "facets", "open-surface"] },
''')

sch = S + "/🧬️schema/🔣️.json"
t = read(sch); a = t.index('"Generation3dExportRequest"'); b = t.index('"widgetId"', a)
seg = t[a:b].replace('"png",', '"png",\n            "dxf",\n            "step",', 1)
assert seg != t[a:b]
write(sch, t[:a] + seg + t[b:])
aw = S + "/✏️editor/🎮️commands/🧩️add-widget"
for p in (aw + "/🧬️schema/🔣️.json", aw + "/🧪️tests/🧫️fixtures/🔣️.json"):
    t = read(p)
    t, n = re.subn(r'("png",\n(\s+))("json",)', r'\1"dxf",\n\2"step",\n\2\3', t, count=1)
    assert n == 1, p
    write(p, t)
sub(S + "/✏️editor/🎮️commands/🎚️set-widget-input/🧪️tests/🔬️unit/🟦️.ts", '"png","json","txt"]', '"png","dxf","step","json","txt"]')

ts = P + "/🧪️tests/🏘️plugin-composition/🌀️procedural-formats/🟦️.ts"
sub(ts, 'png: ["color", "material"],', 'png: ["color", "material"], dxf: [], step: [],')
sub(ts, '  const levels = format === "ply"', '''  if (format === "dxf" && meshes.length > 1) add("part-identity", "DXF keeps each surface part as its own layer under a shortened name.", "DXF erhält jedes Oberflächenteil als eigene Ebene mit gekürztem Namen.");
  if (format === "step" && meshes.length) {
    add("facets", "STEP holds one flat face per triangle and no part names.", "STEP enthält eine ebene Fläche je Dreieck und keine Teilenamen.");
    if (meshes.some(isOpenSurface)) add("open-surface", "STEP needs closed surfaces. An open part stops the export; OBJ, STL and PLY keep it.", "STEP braucht geschlossene Oberflächen. Ein offenes Teil verhindert den Export; OBJ, STL und PLY erhalten es.");
  }
  const levels = format === "ply"''')

cmd = S + "/✏️editor/🎮️commands/📥️import-document/🧪️tests/🔬️unit/🦀️.rs"
if "dxf_import_notice" not in read(cmd):
    write(cmd, read(cmd) + '''
#[test]
fn dxf_import_notice_is_localized_and_absent_without_a_view() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📐️cad-exchange/🔣️.json")).expect("fixture");
    let case = &fixture["dxf"];
    let payload = super::ImportDocument { name: case["name"].as_str().expect("name").into(), payload: case["text"].as_str().expect("text").into(), widget_id: None, channel: None, texture_id: None };
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let notices = super::notices(&payload, Some(&view));
        assert!(matches!(notices.as_slice(), [semio_plugin::Effect::Notify { message }] if message == case["notice"][language].as_str().expect("notice")), "{notices:?}");
    }
    assert!(super::notices(&payload, None).is_empty());
}
''')
