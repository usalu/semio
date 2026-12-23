//! ⚖️ The language-neutral blend law of `🧫️fixtures/🎨️blend-law`: closed-form volumes and typed
//! refusals of selected-edge blends, shared with the Manifold oracle in `🟦️.test.ts`.

use super::super::*;
use super::*;
use semio_framework_3d_brep_construction::staged::drive_solid;
use semio_framework_3d_brep_offset::blend::{BlendJob, BlendRefusal};
use semio_framework_3d_brep_representation::topology::EntityRef;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🎨️blend-law/🔣️.json");

/// 🧭️ The law, parsed once per test.
fn law() -> Value {
    serde_json::from_str(LAW).unwrap()
}

/// 🧭️ A fixture number, `"nan"` included.
fn number(value: &Value) -> f64 {
    if value.as_str() == Some("nan") { f64::NAN } else { value.as_f64().unwrap() }
}

/// 🧱️ The box of a row with its bores cut.
fn solid(kernel: &mut Brep, row: &Value) -> GeometryHandle {
    let size = &row["size"];
    let mut shape = kernel.box_prim_sync(number(&size[0]), number(&size[1]), number(&size[2])).unwrap();
    for bore in row["bores"].as_array().unwrap() {
        let (from, to) = (number(&bore["from"]), number(&bore["to"]));
        let cylinder = kernel.cylinder_prim_sync(number(&bore["radius"]), to - from).unwrap();
        let tool = kernel.translate_sync(&cylinder, [number(&bore["center"][0]), number(&bore["center"][1]), from]).unwrap();
        shape = kernel.cut_sync(&shape, &tool).unwrap();
    }
    if let Some(cavity) = row.get("cavity") {
        let [width, depth, height] = [0, 1, 2].map(|axis| number(&cavity["size"][axis]));
        let inner = kernel.box_prim_sync(width, depth, height).unwrap();
        let tool = kernel.translate_sync(&inner, [0, 1, 2].map(|axis| number(&cavity["origin"][axis]))).unwrap();
        shape = kernel.cut_sync(&shape, &tool).unwrap();
    }
    shape
}

/// 🎯️ The edges of `shape` a row selects: by the midpoint of a straight edge, the closed rim at a
/// height, or all of them.
fn edges(kernel: &mut Brep, shape: &GeometryHandle, selection: &Value) -> Vec<GeometryHandle> {
    let all = kernel.deconstruct_sync(shape).unwrap().edges;
    if selection.as_str() == Some("all") {
        return all;
    }
    selection
        .as_array()
        .unwrap()
        .iter()
        .map(|selector| {
            all.iter()
                .find(|handle| {
                    let body = &kernel.native.body;
                    let edge = body.edges.get(kernel.native.edge_id(handle).unwrap()).unwrap();
                    let (start, end) = (body.vertices.get(edge.v0).unwrap().position, body.vertices.get(edge.v1).unwrap().position);
                    match selector["rimAt"].as_f64() {
                        Some(height) => edge.v0 == edge.v1 && (start.z - height).abs() < 1e-9,
                        None => {
                            let middle = [0.5 * (start.x + end.x), 0.5 * (start.y + end.y), 0.5 * (start.z + end.z)];
                            edge.v0 != edge.v1 && (0..3).all(|axis| (middle[axis] - number(&selector["midpoint"][axis])).abs() < 1e-9)
                        }
                    }
                })
                .unwrap_or_else(|| panic!("no edge matches {selector}"))
                .clone()
        })
        .collect()
}

/// 🎨️ Runs a row's blend on its selected edges and returns what it says it adjusted.
fn blend(kernel: &mut Brep, row: &Value) -> Result<(GeometryHandle, Vec<String>), BrepError> {
    let shape = solid(kernel, &row["solid"]);
    let selected = edges(kernel, &shape, &row["edges"]);
    let operation = &row["operation"];
    let solid = kernel.native.solid_id(&shape)?;
    let ids = kernel.scoped_solid_edges(solid, &selected)?;
    let mut x = kernel.extraction(&[&shape])?;
    let (solid, ids) = (x.solid(solid)?, x.edges(&ids)?);
    let mut job = match operation["kind"].as_str().unwrap() {
        "fillet" => BlendJob::fillet(&x.body, solid, &ids, number(&operation["radius"])),
        "filletVariable" => BlendJob::variable_fillet(&x.body, solid, &ids, number(&operation["radiusStart"]), number(&operation["radiusEnd"])),
        _ => BlendJob::chamfer(&x.body, solid, &ids, number(&operation["first"]), number(&operation["second"])),
    }
    .map_err(|error| map_err(&error))?;
    let out = drive_solid(&mut job, &mut x.body, &mut OpRecorder::new()).map_err(|error| map_err(&error))?;
    let map = kernel.native.body.absorb(&x.body, &[EntityRef::Solid(out)], x.base);
    Ok((kernel.native.register_solid(map.solids[&out]), job.adjustments().iter().map(ToString::to_string).collect()))
}

#[test]
fn every_accepted_blend_has_its_analytic_volume() {
    let law = law();
    for row in law["accepted"].as_array().unwrap().iter().chain(law["adjusted"].as_array().unwrap()) {
        let mut kernel = Brep::new();
        let (out, adjustments) = blend(&mut kernel, row).unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
        let expected = number(&row["volume"]);
        let volume = kernel.volume_sync(&out).unwrap();
        assert!((volume - expected).abs() < 1e-3 * expected, "{}: {volume} vs {expected}", row["id"]);
        let report: Value = serde_json::from_str(&kernel.validate_sync(&out).unwrap()).unwrap();
        assert_eq!(report["ok"].as_bool(), Some(true), "{}: {report}", row["id"]);
        let expected: Vec<&str> = row["adjustments"].as_array().map_or_else(Vec::new, |lines| lines.iter().map(|line| line.as_str().unwrap()).collect());
        assert_eq!(adjustments, expected, "{}", row["id"]);
    }
}

#[test]
fn impossible_blends_return_the_typed_refusal() {
    for row in law()["refused"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let error = blend(&mut kernel, row).expect_err(row["id"].as_str().unwrap());
        assert!(error.to_string().contains(row["refusal"].as_str().unwrap()), "{}: {error}", row["id"]);
    }
}

#[test]
fn every_blend_refusal_speaks_english_and_german() {
    let texts = &law()["texts"];
    assert_eq!(texts.as_object().unwrap().len(), BlendRefusal::ALL.len());
    for refusal in BlendRefusal::ALL {
        let (english, german) = refusal.text();
        assert_eq!(texts[refusal.code()]["en"].as_str(), Some(english));
        assert_eq!(texts[refusal.code()]["de"].as_str(), Some(german));
    }
}
