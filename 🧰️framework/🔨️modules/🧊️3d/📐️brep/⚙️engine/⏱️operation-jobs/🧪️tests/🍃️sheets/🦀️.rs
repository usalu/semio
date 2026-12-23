//! 🍃️ Sheets trimmed by solids and split by planes, and compounds split member by member: the areas, volumes, notices and
//! refusals of `🧫️fixtures/🍃️sheets` are shared with the Manifold oracle in `🟦️.test.ts`.

use super::super::*;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🍃️sheets/🔣️.json");

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn triple(value: &Value) -> [f64; 3] {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

fn sheet(kernel: &mut Brep, shape: &Value) -> GeometryHandle {
    if shape["kind"] == "face" {
        let points: Vec<_> = shape["points"].as_array().unwrap().iter().map(triple).collect();
        return kernel.planar_face_from_points_sync(&points).unwrap();
    }
    let wire = kernel.rectangle_wire_sync(number(&shape["size"][0]), number(&shape["size"][1])).unwrap();
    kernel.extrude_wire_sheet_sync(&wire, [0.0, 0.0, number(&shape["height"])]).unwrap()
}

fn solid(kernel: &mut Brep, shape: &Value) -> GeometryHandle {
    let placed = if shape["kind"] == "box" {
        kernel.box_prim_sync(number(&shape["size"][0]), number(&shape["size"][1]), number(&shape["size"][2])).unwrap()
    } else {
        kernel.cylinder_prim_sync(number(&shape["radius"]), number(&shape["height"])).unwrap()
    };
    kernel.translate_sync(&placed, triple(&shape["at"])).unwrap()
}

fn codes(notices: &[semio_framework_diagnostic::notice::Notice]) -> Vec<String> {
    notices.iter().map(|notice| notice.code.to_string()).collect()
}

fn expected(row: &Value) -> Vec<String> {
    row["notices"].as_array().unwrap().iter().map(|code| code.as_str().unwrap().to_string()).collect()
}

fn operation(kernel: &mut Brep, law: &Value, row: &Value) -> BrepOperation {
    let a = sheet(kernel, &law["sheets"][row["sheet"].as_str().unwrap()]);
    match row["op"].as_str().unwrap() {
        "split" => BrepOperation::Split { solid: a, plane_origin: triple(&row["origin"]), plane_normal: triple(&row["normal"]) },
        op => {
            let b = solid(kernel, &row["tool"]);
            if op == "cut" { BrepOperation::Cut { a, b } } else { BrepOperation::Intersect { a, b } }
        }
    }
}

#[test]
fn every_sheet_case_has_its_analytic_areas_and_reports_what_was_adjusted() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut kernel = Brep::new();
        let operation = operation(&mut kernel, &law, row);
        let result = kernel.run_operation_noticed_sync(operation).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(codes(&result.notices), expected(row), "{name}");
        let areas = row["areas"].as_array().unwrap();
        assert_eq!(result.value.len(), areas.len(), "{name}");
        for (handle, area) in result.value.iter().zip(areas) {
            let measured = kernel.area_sync(handle).unwrap();
            assert!((measured - number(area)).abs() < 1e-3, "{name}: {measured} vs {area}");
        }
    }
}

#[test]
fn a_sheet_refuses_the_set_operations_without_a_sensible_answer() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    for row in law["refused"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let [a, b] = [&row[1], &row[2]].map(|role| if role == "sheet" { sheet(&mut kernel, &law["sheets"]["square"]) } else { solid(&mut kernel, &law["compound"]["boxes"][0]) });
        let operation = match row[0].as_str().unwrap() {
            "fuse" => BrepOperation::Fuse { a, b },
            "cut" => BrepOperation::Cut { a, b },
            _ => BrepOperation::Intersect { a, b },
        };
        let error = kernel.run_operation_sync(operation).expect_err("a sheet has no volume").to_string();
        assert!(error.contains(law["refusal"].as_str().unwrap()), "{row}: {error}");
    }
}

#[test]
fn a_compound_is_split_member_by_member() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    for row in law["compound"]["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut kernel = Brep::new();
        let members: Vec<_> = law["compound"]["boxes"].as_array().unwrap().iter().map(|shape| solid(&mut kernel, shape)).collect();
        let compound = kernel.compound_sync(&members).unwrap();
        let result = kernel.run_operation_noticed_sync(BrepOperation::Split { solid: compound, plane_origin: triple(&row["origin"]), plane_normal: triple(&row["normal"]) }).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(codes(&result.notices), expected(row), "{name}");
        for (handle, volume) in result.value.iter().zip(row["volumes"].as_array().unwrap()) {
            let measured = kernel.volume_sync(handle).unwrap();
            assert!((measured - number(volume)).abs() < 1e-6, "{name}: {measured} vs {volume}");
        }
    }
}

#[test]
fn the_retained_operation_publishes_the_same_sheets() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut kernel = Brep::new();
        let operation = operation(&mut kernel, &law, row);
        let mut job = kernel.staged_operation_sync(operation).unwrap();
        let handles = loop {
            match kernel.step_staged_operation_sync(&mut job, 1).unwrap_or_else(|error| panic!("{name}: {error}")) {
                BrepStagedStep::Working(_) => {}
                BrepStagedStep::Ready(handles) => break handles,
            }
        };
        assert_eq!(codes(job.notices()), expected(row), "{name}");
        let areas = row["areas"].as_array().unwrap();
        assert_eq!(handles.len(), areas.len(), "{name}");
        for (handle, area) in handles.iter().zip(areas) {
            let measured = kernel.area_sync(handle).unwrap();
            assert!((measured - number(area)).abs() < 1e-3, "{name}: {measured} vs {area}");
        }
    }
}

#[test]
fn an_abandoned_sheet_trim_publishes_nothing() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let mut kernel = Brep::new();
    let operation = operation(&mut kernel, &law, &law["cases"][0]);
    let before = kernel.live_handles();
    let mut job = kernel.staged_operation_sync(operation).unwrap();
    for _ in 0..3 {
        assert!(matches!(kernel.step_staged_operation_sync(&mut job, 1).unwrap(), BrepStagedStep::Working(_)));
    }
    kernel.close_staged_operation_sync(&mut job);
    assert_eq!(kernel.live_handles(), before);
    assert!(kernel.step_staged_operation_sync(&mut job, 1).is_err());
}
