//! 🧪 Neutral vectors for the rectangular opening partition.

use super::*;
use serde_json::Value;

fn rectangle(value: &Value) -> Rectangle {
    let point = |key| [value[key][0].as_f64().unwrap(), value[key][1].as_f64().unwrap()];
    Rectangle { min: point("min"), max: point("max") }
}

fn openings(value: &Value) -> Vec<Opening> {
    value.as_array().unwrap().iter().map(|row| Opening {
        id: row["id"].as_u64().unwrap(),
        bounds: rectangle(&row["bounds"]),
        declared_area: row["declared_area"].as_f64().unwrap(),
    }).collect()
}

#[test]
fn neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("door-partition.fixture.json")).unwrap();
    let host = rectangle(&fixture["host"]);
    let result = partition(host, &openings(&fixture["openings"])).unwrap();
    assert_eq!(result.gross_area, fixture["expected"]["gross_area"].as_f64().unwrap());
    assert_eq!(result.net_area, fixture["expected"]["net_area"].as_f64().unwrap());
    let expected: Vec<(u64, f64)> = fixture["expected"]["opening_areas"].as_array().unwrap().iter().map(|row| (row[0].as_u64().unwrap(), row[1].as_f64().unwrap())).collect();
    assert_eq!(result.opening_areas, expected);
    for case in fixture["invalid"].as_array().unwrap() {
        let error = partition(host, &openings(&case["openings"])).unwrap_err();
        match case["kind"].as_str().unwrap() {
            "overlap" => assert!(matches!(error, PartitionError::Overlap(..))),
            "outside" => assert!(matches!(error, PartitionError::OutsideHost(..))),
            "area" => assert!(matches!(error, PartitionError::InvalidOpening(..))),
            "duplicate" => assert!(matches!(error, PartitionError::DuplicateId(..))),
            _ => panic!("unknown fixture case"),
        }
    }
}

#[test]
fn finite_empty_touching_and_bounded() {
    let host = Rectangle { min: [0.0, 0.0], max: [4.0, 3.0] };
    assert_eq!(partition(host, &[]).unwrap().net_area, 12.0);
    let unit = Opening { id: 1, bounds: Rectangle { min: [0.0, 0.0], max: [1.0, 1.0] }, declared_area: 1.0 };
    let adjacent = Opening { id: 2, bounds: Rectangle { min: [1.0, 0.0], max: [2.0, 1.0] }, declared_area: 1.0 };
    assert_eq!(partition(host, &[unit, adjacent]).unwrap().net_area, 10.0);
    let invalid = Opening { declared_area: f64::NAN, ..unit };
    assert!(matches!(partition(host, &[invalid]), Err(PartitionError::InvalidOpening(1))));
    assert!(matches!(partition(host, &vec![unit; 129]), Err(PartitionError::TooManyOpenings)));
}
