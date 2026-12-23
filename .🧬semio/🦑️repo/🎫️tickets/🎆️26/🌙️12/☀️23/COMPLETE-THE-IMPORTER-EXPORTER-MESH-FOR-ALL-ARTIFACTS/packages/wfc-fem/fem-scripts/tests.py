"""Writes the language-neutral cantilever fixtures and the exchange tests of both FEM artifacts."""
import json, os
root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
E_, AREA, I, L, P = 2.1e11, 0.00538, 0.0000836, 4.0, -12000.0

def model(dim):
    d3 = dim == "3d"
    material = {"id": "m1", "name": "S235", "e": E_, "nu": 0.3, "rho": 7850.0}
    section = {"id": "s1", "name": "IPE300", "area": AREA, "iy": I}
    nodes = [{"id": "n1", "x": 0.0, "y": 0.0}, {"id": "n2", "x": L, "y": 0.0}]
    element = {"kind": "beam", "id": "e1", "start": "n1", "end": "n2", "materialId": "m1", "sectionId": "s1"}
    fixed, dof = ["Tx", "Ty", "Rz"], "Ty"
    if d3:
        material["g"] = 8.1e10
        section.update({"iz": I, "j": 2e-7})
        for node in nodes:
            node["z"] = 0.0
        element.update({"kind": "frame", "roll": 0.0})
        fixed, dof = ["Tx", "Ty", "Tz", "Rx", "Ry", "Rz"], "Tz"
    value = {
        "nodes": nodes, "elements": [element], "materials": [material], "sections": [section],
        "supports": [{"id": "sup1", "nodeId": "n1", "fixed": fixed}],
        "loadCases": [{"id": "lc1", "name": "dead", "selfWeight": False, "loads": [{"kind": "nodal", "id": "l1", "nodeId": "n2", "dof": dof, "value": P}]}],
        "combinations": [{"id": "c1", "name": "ULS", "terms": [{"caseId": "lc1", "factor": 2.0}]}],
        "analysis": {"modalCount": 1, "bucklingCount": 1, "deformationScale": 50.0},
    }
    value["solids" if d3 else "regions"] = []
    return value

for artifact, dim, name, D in [("◻️2d", "2d", "Fem2d", "2d"), ("🧊️3d", "3d", "Fem3d", "3d")]:
    base = f"{root}/{artifact}/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/🔀️exchange"
    os.makedirs(f"{base}/🧫️fixtures", exist_ok=True)
    os.makedirs(f"{base}/🧪️tests/🔬️unit", exist_ok=True)
    fixture = {
        "model": model(dim),
        "expected": {
            "tables": {"nodes": 2, "elements": 1, "materials": 1, "sections": 1, "supports": 1, "loadCases": 1, "loads": 1, "combinations": 1},
            "results": {"displacementRows": 4, "tipDisplacement": P * L**3 / (3 * E_ * I), "supportForce": {"lc1": -P, "c1": -2 * P}, "dof": "Tz" if dim == "3d" else "Ty"},
            "lines": [[[0.0, 0.0, 0.0], [L, 0.0, 0.0]], [[L, 0.0, 0.0], [L, 3.0, 0.0]]],
        },
    }
    with open(f"{base}/🧫️fixtures/🔣️.json", "w") as handle:
        json.dump(fixture, handle, indent=2)
        handle.write("\n")
    mesh_formats = """
    let glb: serde_json::Value = serde_json::from_slice(&export_file(&snapshot, "gltf").expect("gltf").bytes).expect("gltf is JSON");
    assert_eq!(glb["asset"]["version"], "2.0");
    assert!(export_file(&snapshot, "ply").expect("ply").bytes.starts_with(b"ply"));""" if dim == "3d" else """
    let svg = String::from_utf8(export_file(&snapshot, "svg").expect("svg").bytes).expect("svg is text");
    assert!(svg.contains("<svg"));
    assert!(export_file(&snapshot, "pdf").expect("pdf").bytes.starts_with(b"%PDF"));"""
    line_formats = '["dxf", "dwg", "ifc"]' if dim == "3d" else '["dxf"]'
    test = f'''use super::*;
use calamine::Reader;
use std::io::{{Cursor, Read}};

const FIXTURE: &str = include_str!("../../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {{
    serde_json::from_str(FIXTURE).expect("fixture")
}}

fn model() -> {name}SnapshotRetiring {{
    let text = fixture()["model"].to_string();
    {name}SnapshotRetiring::new(crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::from_json_text(&text).expect("fixture model"))
}}

fn empty() -> {name}SnapshotRetiring {{
    {name}SnapshotRetiring::new(semio_s_artifact_fem_{D}_model::standards::v1::subsets::any::io::text::snapshot::empty_fem{D}_snapshot())
}}

fn imported(name: &str, bytes: &[u8]) -> {name}SnapshotRetiring {{
    {name}SnapshotRetiring::new(import_file(&empty(), name, bytes).unwrap_or_else(|notice| panic!("{{name}}: {{}}", notice.text.en)).0)
}}

#[test]
fn xlsx_tables_are_read_by_a_third_party_reader_and_read_back() {{
    let snapshot = model();
    let bytes = export_file(&snapshot, "xlsx").expect("xlsx").bytes;
    let mut workbook = calamine::Xlsx::new(Cursor::new(bytes.clone())).expect("calamine opens the workbook");
    for (table, rows) in fixture()["expected"]["tables"].as_object().expect("tables") {{
        let range = workbook.worksheet_range(table).unwrap_or_else(|error| panic!("{{table}}: {{error}}"));
        assert_eq!(range.rows().count() as u64, rows.as_u64().expect("count") + 1, "{{table}}");
    }}
    assert_eq!(ToValue::to_value(&*imported("model.xlsx", &bytes)), ToValue::to_value(&*snapshot));
}}

#[test]
fn zipped_csv_tables_are_read_by_third_party_readers_and_read_back() {{
    let snapshot = model();
    let bytes = export_file(&snapshot, "csv").expect("csv").bytes;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.clone())).expect("zip opens");
    for (table, rows) in fixture()["expected"]["tables"].as_object().expect("tables") {{
        let mut text = String::new();
        archive.by_name(&format!("{{table}}.csv")).expect("table entry").read_to_string(&mut text).expect("utf-8");
        let mut reader = csv::Reader::from_reader(text.as_bytes());
        assert_eq!(reader.records().map(|record| record.expect("record")).count() as u64, rows.as_u64().expect("count"), "{{table}}");
    }}
    assert_eq!(ToValue::to_value(&*imported("model.zip", &bytes)), ToValue::to_value(&*snapshot));
}}

#[test]
fn result_tables_hold_the_cantilever_solution() {{
    let expected = fixture()["expected"]["results"].clone();
    let bytes = export_file(&model(), "results-xlsx").expect("results").bytes;
    let mut workbook = calamine::Xlsx::new(Cursor::new(bytes)).expect("calamine opens the results");
    let displacements = workbook.worksheet_range("displacements").expect("displacements");
    assert_eq!(displacements.rows().count() as u64, expected["displacementRows"].as_u64().expect("rows") + 1);
    let header: Vec<String> = displacements.rows().next().expect("header").iter().map(ToString::to_string).collect();
    let column = |name: &str| header.iter().position(|title| title == name).unwrap_or_else(|| panic!("column {{name}}"));
    let dof = expected["dof"].as_str().expect("dof");
    let tip = displacements.rows().find(|row| row[column("case")].to_string() == "lc1" && row[column("node")].to_string() == "n2").expect("tip row");
    let value: f64 = tip[column(if dof == "Tz" {{ "uz" }} else {{ "uy" }})].to_string().parse().expect("number");
    let analytic = expected["tipDisplacement"].as_f64().expect("analytic");
    assert!((value - analytic).abs() < analytic.abs() * 1e-6, "{{value}} vs {{analytic}}");
    let reactions = workbook.worksheet_range("reactions").expect("reactions");
    let header: Vec<String> = reactions.rows().next().expect("header").iter().map(ToString::to_string).collect();
    let column = |name: &str| header.iter().position(|title| title == name).unwrap_or_else(|| panic!("column {{name}}"));
    for (case, force) in expected["supportForce"].as_object().expect("forces") {{
        let row = reactions.rows().find(|row| row[column("case")].to_string() == *case && row[column("dof")].to_string() == dof).expect("reaction row");
        let value: f64 = row[column("value")].to_string().parse().expect("number");
        assert!((value - force.as_f64().expect("force")).abs() < 1e-3, "{{case}}: {{value}}");
    }}
}}

#[test]
fn a_third_party_dxf_becomes_members() {{
    let mut drawing = dxf::Drawing::new();
    drawing.header.version = dxf::enums::AcadVersion::R12;
    let point = |value: &serde_json::Value| dxf::Point::new(value[0].as_f64().expect("x"), value[1].as_f64().expect("y"), value[2].as_f64().expect("z"));
    for line in fixture()["expected"]["lines"].as_array().expect("lines") {{
        drawing.add_entity(dxf::entities::Entity::new(dxf::entities::EntityType::Line(dxf::entities::Line::new(point(&line[0]), point(&line[1])))));
    }}
    let mut bytes = Vec::new();
    drawing.save(&mut bytes).expect("dxf writes");
    let snapshot = imported("lines.dxf", &bytes);
    assert_eq!((snapshot.nodes.len(), snapshot.elements.len()), (3, 2));
}}

#[test]
fn exported_lines_are_read_back_as_the_same_members() {{
    let snapshot = model();
    for format in {line_formats} {{
        let file = export_file(&snapshot, format).unwrap_or_else(|notice| panic!("{{format}}: {{}}", notice.text.en));
        let back = imported(&file.name, &file.bytes);
        assert_eq!((back.nodes.len(), back.elements.len()), (snapshot.nodes.len(), snapshot.elements.len()), "{{format}}");
    }}
    let dxf = export_file(&snapshot, "dxf").expect("dxf");
    dxf::Drawing::load(&mut Cursor::new(dxf.bytes)).expect("the dxf crate reads the export");
}}

#[test]
fn every_export_format_writes_a_file() {{
    let snapshot = model();
    for format in EXPORT_FORMATS {{
        let file = export_file(&snapshot, format).unwrap_or_else(|notice| panic!("{{format}}: {{}}", notice.text.en));
        assert!(!file.bytes.is_empty(), "{{format}}");
    }}
    assert!(export_file(&snapshot, "png").expect("png").bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    assert!(export_file(&snapshot, "stl").expect("stl").bytes.starts_with(b"solid"));{mesh_formats}
}}

#[test]
fn an_unreadable_file_is_refused_in_both_languages() {{
    let notice = import_file(&empty(), "model.xyz", b"?").err().expect("refusal");
    assert!(!notice.text.en.is_empty() && !notice.text.de.is_empty() && notice.text.en != notice.text.de);
}}
'''
    test = test.replace("use super::*;\n", f"use super::*;\nuse semio_s_artifact_fem_{D}_model::standards::v1::subsets::any::schema::snapshot::{name}SnapshotRetiring;\n", 1)
    with open(f"{base}/🧪️tests/🔬️unit/🦀️.rs", "w") as handle:
        handle.write(test)
