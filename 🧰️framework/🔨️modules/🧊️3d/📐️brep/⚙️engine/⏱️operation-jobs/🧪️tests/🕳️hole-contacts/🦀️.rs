//! 🕳️ Holes that touch, overlap or cross curved faces, each on the direct and the retained path: the result is a closed valid
//! solid with the reference volume of `🧫️fixtures/🕳️hole-contacts`, which the Manifold oracle in `🟦️.test.ts` reproduces.

use super::super::*;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🕳️hole-contacts/🔣️.json");
const STEP_LIMIT: usize = 10_000_000;

#[derive(Clone, Copy, Debug)]
enum Path {
    Direct,
    Retained,
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn triple(value: &Value) -> [f64; 3] {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

fn near(first: [f64; 3], second: [f64; 3]) -> bool {
    first.iter().zip(second).all(|(a, b)| (a - b).abs() < 1e-6)
}

/// 🧊️ The body of a case and the face its holes enter.
fn stock(kernel: &mut Brep, body: &Value, point: [f64; 3]) -> (GeometryHandle, GeometryHandle) {
    let shape = match body["kind"].as_str().unwrap() {
        "sphere" => kernel.sphere_prim_sync(number(&body["radius"])).unwrap(),
        "cylinder" => kernel.cylinder_prim_sync(number(&body["radius"]), number(&body["height"])).unwrap(),
        _ => {
            let size = triple(&body["size"]);
            kernel.box_prim_sync(size[0], size[1], size[2]).unwrap()
        }
    };
    let shape = match body.get("fillet") {
        None => shape,
        Some(fillet) => {
            let (from, to) = (triple(&fillet["edge"][0]), triple(&fillet["edge"][1]));
            let edge = kernel
                .deconstruct_sync(&shape)
                .unwrap()
                .edges
                .into_iter()
                .find(|edge| {
                    let row = kernel.edge_table_sync(edge).unwrap().remove(0);
                    near(row.start, from) && near(row.end, to) || near(row.start, to) && near(row.end, from)
                })
                .expect("the box has the named edge");
            kernel.fillet_edges_sync(&shape, &[edge], number(&fillet["radius"])).unwrap()
        }
    };
    let faces = kernel.deconstruct_sync(&shape).unwrap().faces;
    let kind = body["kind"].as_str().unwrap();
    let face = faces
        .into_iter()
        .find(|face| {
            let row = kernel.face_table_sync(face, 1e-4).unwrap().remove(0);
            match kind {
                "sphere" => true,
                "cylinder" => (row.centroid[2] - point[2]).abs() < 1e-3,
                _ => (row.centroid[2] - point[2]).abs() < 1e-3 && row.normal.is_some_and(|normal| normal[2] > 0.5),
            }
        })
        .expect("the body has the face the holes enter");
    (shape, face)
}

fn drill(kernel: &mut Brep, operation: BrepOperation, path: Path, name: &str) -> (GeometryHandle, Vec<String>) {
    let (handles, notices) = match path {
        Path::Direct => {
            let done = kernel.run_operation_noticed_sync(operation).unwrap_or_else(|error| panic!("{name}: {error}"));
            (done.value, done.notices)
        }
        Path::Retained => {
            let mut job = kernel.staged_operation_sync(operation).unwrap_or_else(|error| panic!("{name}: {error}"));
            let handles = (0..STEP_LIMIT)
                .find_map(|_| match kernel.step_staged_operation_sync(&mut job, 1).unwrap_or_else(|error| panic!("{name}: {error}")) {
                    BrepStagedStep::Working(_) => None,
                    BrepStagedStep::Ready(handles) => Some(handles),
                })
                .unwrap_or_else(|| panic!("{name}: the retained operation does not finish"));
            (handles, job.notices().to_vec())
        }
    };
    assert_eq!(handles.len(), 1, "{name}");
    (handles.into_iter().next().unwrap(), notices.iter().map(|notice| notice.code.to_string()).collect())
}

fn check(name: &str, path: Path) {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let row = law["cases"].as_array().unwrap().iter().find(|row| row["name"] == name).unwrap_or_else(|| panic!("no case {name}"));
    let points: Vec<[f64; 3]> = row["points"].as_array().unwrap().iter().map(triple).collect();
    let mut kernel = Brep::new();
    let (shape, face) = stock(&mut kernel, &row["body"], points[0]);
    let head = match row["head"]["kind"].as_str() {
        Some("counterbore") => HoleHead::Counterbore { diameter: number(&row["head"]["diameter"]), depth: number(&row["head"]["depth"]) },
        _ => HoleHead::Plain,
    };
    let operation = BrepOperation::Holes { shape, face, points, direction: triple(&row["direction"]), diameter: number(&row["diameter"]), depth: number(&row["depth"]), tip_angle: number(&row["tipAngle"]), head };
    let (solid, codes) = drill(&mut kernel, operation, path, name);
    let label = format!("{name} ({path:?}, notices {codes:?})");
    let volume = kernel.volume_sync(&solid).unwrap_or_else(|error| panic!("{label}: {error}"));
    let expected = number(&row["volume"]);
    assert!((volume - expected).abs() <= number(&law["tolerance"]), "{label}: volume {volume}, reference {expected}");
    let watertight = kernel.watertightness_sync(&solid).unwrap();
    assert!(watertight.closed && watertight.manifold && watertight.consistently_oriented, "{label}: {} boundary, {} non-manifold, {} misoriented edges", watertight.boundary_edges, watertight.non_manifold_edges, watertight.misoriented_edges);
    let report: Value = serde_json::from_str(&kernel.validate_sync(&solid).unwrap()).unwrap();
    assert_eq!(report["ok"].as_bool(), Some(true), "{label}: {report}");
}

#[test]
fn two_overlapping_holes_cuts_a_closed_valid_solid_on_the_direct_path() {
    check("two overlapping holes", Path::Direct);
}

#[test]
fn two_overlapping_holes_cuts_a_closed_valid_solid_on_the_retained_path() {
    check("two overlapping holes", Path::Retained);
}

#[test]
fn two_holes_touching_along_a_line_cuts_a_closed_valid_solid_on_the_direct_path() {
    check("two holes touching along a line", Path::Direct);
}

#[test]
fn two_holes_touching_along_a_line_cuts_a_closed_valid_solid_on_the_retained_path() {
    check("two holes touching along a line", Path::Retained);
}

#[test]
fn a_hole_touching_a_side_face_cuts_a_closed_valid_solid_on_the_direct_path() {
    check("hole touching a side face", Path::Direct);
}

#[test]
fn a_hole_touching_a_side_face_cuts_a_closed_valid_solid_on_the_retained_path() {
    check("hole touching a side face", Path::Retained);
}

#[test]
fn a_radial_hole_through_a_cylinder_cuts_a_closed_valid_solid_on_the_direct_path() {
    check("radial hole through a cylinder", Path::Direct);
}

#[test]
fn a_radial_hole_through_a_cylinder_cuts_a_closed_valid_solid_on_the_retained_path() {
    check("radial hole through a cylinder", Path::Retained);
}

#[test]
fn a_hole_through_a_sphere_cuts_a_closed_valid_solid_on_the_direct_path() {
    check("hole through a sphere", Path::Direct);
}

#[test]
fn a_hole_through_a_sphere_cuts_a_closed_valid_solid_on_the_retained_path() {
    check("hole through a sphere", Path::Retained);
}

#[test]
fn a_hole_whose_rim_crosses_a_fillet_cuts_a_closed_valid_solid_on_the_direct_path() {
    check("hole whose rim crosses a fillet", Path::Direct);
}

#[test]
fn a_hole_whose_rim_crosses_a_fillet_cuts_a_closed_valid_solid_on_the_retained_path() {
    check("hole whose rim crosses a fillet", Path::Retained);
}

#[test]
fn a_counterbore_whose_floor_coincides_with_a_face_cuts_a_closed_valid_solid_on_the_direct_path() {
    check("counterbore whose floor coincides with a face", Path::Direct);
}

#[test]
fn a_counterbore_whose_floor_coincides_with_a_face_cuts_a_closed_valid_solid_on_the_retained_path() {
    check("counterbore whose floor coincides with a face", Path::Retained);
}
