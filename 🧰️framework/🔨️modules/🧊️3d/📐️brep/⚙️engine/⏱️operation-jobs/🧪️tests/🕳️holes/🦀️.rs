//! 🕳️ Holes cut from a box: the volumes and notice codes of `🧫️fixtures/🕳️holes` are shared with the Manifold oracle in
//! `🟦️.test.ts`.

use super::super::*;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🕳️holes/🔣️.json");

fn triple(value: &Value) -> [f64; 3] {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap(), value[2].as_f64().unwrap()]
}

#[test]
fn every_hole_has_its_analytic_volume_and_reports_what_was_adjusted() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let size = triple(&law["box"]);
    for row in law["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut kernel = Brep::new();
        let shape = kernel.box_prim_sync(size[0], size[1], size[2]).unwrap();
        let face = kernel.deconstruct_sync(&shape).unwrap().faces.into_iter().find(|face| kernel.face_table_sync(face, 1e-4).unwrap()[0].normal.is_some_and(|normal| normal[2] > 0.5)).unwrap();
        let number = |value: &Value| value.as_f64().unwrap();
        let head = match row["head"]["kind"].as_str() {
            Some("counterbore") => HoleHead::Counterbore { diameter: number(&row["head"]["diameter"]), depth: number(&row["head"]["depth"]) },
            Some("countersink") => HoleHead::Countersink { diameter: number(&row["head"]["diameter"]), angle: number(&row["head"]["angle"]) },
            _ => HoleHead::Plain,
        };
        let points = row["points"].as_array().unwrap().iter().map(triple).collect();
        let operation = BrepOperation::Holes { shape, face, points, direction: triple(&row["direction"]), diameter: number(&row["diameter"]), depth: number(&row["depth"]), tip_angle: number(&row["tipAngle"]), head };
        let drilled = kernel.run_operation_noticed_sync(operation).unwrap_or_else(|error| panic!("{name}: {error}"));
        let mut codes: Vec<String> = drilled.notices.iter().map(|notice| notice.code.to_string()).collect();
        codes.sort();
        let mut expected: Vec<String> = row["notices"].as_array().unwrap().iter().map(|code| code.as_str().unwrap().to_string()).collect();
        expected.sort();
        assert_eq!(codes, expected, "{name}");
        let volume = kernel.volume_sync(&drilled.value[0]).unwrap();
        let expected = number(&row["volume"]);
        assert!((volume - expected).abs() < 1e-3 * expected, "{name}: {volume} vs {expected}");
        let report: Value = serde_json::from_str(&kernel.validate_sync(&drilled.value[0]).unwrap()).unwrap();
        assert_eq!(report["ok"].as_bool(), Some(true), "{name}: {report}");
    }
}
