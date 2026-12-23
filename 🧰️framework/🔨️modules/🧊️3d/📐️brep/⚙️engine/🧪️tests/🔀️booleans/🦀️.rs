//! 🔀️ Set operations on the direct path and on the retained staged path: the cases, variants and analytic volumes and areas of
//! `booleans-stepped` are shared with the Manifold oracle of the boolean crate.

use super::super::*;
use serde_json::Value;

const LAW: &str = include_str!("../../../🛠️operations/🔀️boolean/🧪️tests/🧫️fixtures/booleans-stepped/🔣️.json");

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn triple(value: &Value) -> [f64; 3] {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

fn analytic(term: &Value) -> f64 {
    number(&term["one"]) + number(&term["pi"]) * std::f64::consts::PI
}

fn shape(kernel: &mut Brep, spec: &Value, variant: &Value) -> GeometryHandle {
    let (scale, offset, at) = (number(&variant["scale"]), triple(&variant["offset"]), triple(&spec["at"]));
    let placed = match spec["kind"].as_str().unwrap() {
        "box" => {
            let [width, depth, height] = triple(&spec["size"]).map(|length| length * scale);
            kernel.box_prim_sync(width, depth, height).unwrap()
        }
        "sphere" => kernel.sphere_prim_sync(number(&spec["radius"]) * scale).unwrap(),
        _ => {
            let along = kernel.cylinder_prim_sync(number(&spec["radius"]) * scale, number(&spec["height"]) * scale).unwrap();
            if spec["axis"] == "x" { kernel.rotate_sync(&along, [0.0, 1.0, 0.0], std::f64::consts::FRAC_PI_2).unwrap() } else { along }
        }
    };
    kernel.translate_sync(&placed, std::array::from_fn(|axis| at[axis] * scale + offset[axis])).unwrap()
}

fn operation(op: &Value, a: GeometryHandle, b: GeometryHandle) -> BrepOperation {
    match op.as_str().unwrap() {
        "fuse" => BrepOperation::Fuse { a, b },
        "cut" => BrepOperation::Cut { a, b },
        _ => BrepOperation::Intersect { a, b },
    }
}

fn direct(kernel: &mut Brep, row: &Value, variant: &Value) -> GeometryHandle {
    let mut result = shape(kernel, &row["start"], variant);
    for step in row["steps"].as_array().unwrap() {
        let tool = shape(kernel, &step["tool"], variant);
        result = match step["op"].as_str().unwrap() {
            "fuse" => kernel.fuse_sync(&result, &tool),
            "cut" => kernel.cut_sync(&result, &tool),
            _ => kernel.intersect_sync(&result, &tool),
        }
        .unwrap_or_else(|error| panic!("{} {}: {error}", row["id"], variant["id"]));
    }
    result
}

fn retained(kernel: &mut Brep, row: &Value, variant: &Value, budget: usize) -> GeometryHandle {
    let mut result = shape(kernel, &row["start"], variant);
    for step in row["steps"].as_array().unwrap() {
        let tool = shape(kernel, &step["tool"], variant);
        let mut job = kernel.staged_operation_sync(operation(&step["op"], result, tool)).unwrap();
        let mut handles = loop {
            match kernel.step_staged_operation_sync(&mut job, budget).unwrap_or_else(|error| panic!("{} {}: {error}", row["id"], variant["id"])) {
                BrepStagedStep::Working(_) => {}
                BrepStagedStep::Ready(handles) => break handles,
            }
        };
        assert_eq!(handles.len(), 1, "{} {}", row["id"], variant["id"]);
        result = handles.remove(0);
    }
    result
}

fn measure(kernel: &Brep, law: &Value, row: &Value, variant: &Value, result: &GeometryHandle) -> [usize; 3] {
    let (name, scale) = (format!("{} {}", row["id"], variant["id"]), number(&variant["scale"]));
    let tolerance = number(if row["planar"] == true { &variant["planarTolerance"] } else { &law["tolerance"]["curved"] });
    let solid = kernel.native.solid_id(result).unwrap();
    let volume = kernel.volume_sync(result).unwrap();
    let area = solid_surface_area(&kernel.native.body, solid, 1e-4 * scale).unwrap();
    for (what, got, want) in [("volume", volume, analytic(&row["volume"]) * scale.powi(3)), ("area", area, analytic(&row["area"]) * scale.powi(2))] {
        assert!((got / want - 1.0).abs() <= tolerance, "{name}: {what} {got} vs {want}");
    }
    let reached = kernel.native.body.reachable_from(&entity_roots(kernel.native.entity(result).unwrap()));
    [reached.faces.len(), reached.edges.len(), reached.vertices.len()]
}

fn census(kernel: &Brep) -> [usize; 10] {
    let body = &kernel.native.body;
    [body.vertices.len(), body.edges.len(), body.coedges.len(), body.loops.len(), body.faces.len(), body.shells.len(), body.solids.len(), body.curves3.len(), body.curves2.len(), body.surfaces.len()]
}

fn each(mut check: impl FnMut(&Value, &Value, &Value)) {
    let law: Value = serde_json::from_str(LAW).unwrap();
    for variant in law["variants"].as_array().unwrap() {
        for row in law["cases"].as_array().unwrap() {
            check(&law, row, variant);
        }
    }
}

#[test]
fn every_direct_boolean_has_its_analytic_volume_and_area() {
    each(|law, row, variant| {
        let mut kernel = Brep::new();
        let result = direct(&mut kernel, row, variant);
        measure(&kernel, law, row, variant, &result);
    });
}

#[test]
fn the_retained_boolean_publishes_what_the_direct_one_does_at_every_budget() {
    each(|law, row, variant| {
        let mut kernel = Brep::new();
        let result = direct(&mut kernel, row, variant);
        let expected = measure(&kernel, law, row, variant, &result);
        for budget in [1, 1 << 20] {
            let mut kernel = Brep::new();
            let result = retained(&mut kernel, row, variant, budget);
            assert_eq!(measure(&kernel, law, row, variant, &result), expected, "{} {} budget {budget}", row["id"], variant["id"]);
        }
    });
}

#[test]
fn a_boolean_cancelled_halfway_to_publication_leaves_the_session_unchanged() {
    each(|_, row, variant| {
        let name = format!("{} {}", row["id"], variant["id"]);
        let admit = |kernel: &mut Brep| {
            let a = shape(kernel, &row["start"], variant);
            let b = shape(kernel, &row["steps"][0]["tool"], variant);
            operation(&row["steps"][0]["op"], a, b)
        };
        let mut kernel = Brep::new();
        let mut job = {
            let operation = admit(&mut kernel);
            kernel.staged_operation_sync(operation).unwrap()
        };
        let mut units = 0;
        while matches!(kernel.step_staged_operation_sync(&mut job, 1).unwrap(), BrepStagedStep::Working(phase) if phase != "result-publication") {
            units += 1;
        }
        kernel.close_staged_operation_sync(&mut job);
        let mut kernel = Brep::new();
        let operation = admit(&mut kernel);
        let before = (kernel.live_handles(), census(&kernel));
        let mut job = kernel.staged_operation_sync(operation.clone()).unwrap();
        for _ in 0..units / 2 {
            assert!(matches!(kernel.step_staged_operation_sync(&mut job, 1).unwrap(), BrepStagedStep::Working(_)), "{name}");
        }
        kernel.close_staged_operation_sync(&mut job);
        assert_eq!((kernel.live_handles(), census(&kernel)), before, "{name}");
        assert!(kernel.step_staged_operation_sync(&mut job, 1).is_err(), "{name}");
        assert_eq!(kernel.run_operation_sync(operation).unwrap().len(), 1, "{name}");
    });
}
