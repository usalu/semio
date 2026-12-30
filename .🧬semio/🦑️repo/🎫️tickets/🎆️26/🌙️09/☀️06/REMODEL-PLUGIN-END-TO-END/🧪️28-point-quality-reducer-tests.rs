#[path = "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🎁️products-and-outbox/🎯️.rs"]
mod point_quality_reduction;
use point_quality_reduction::*;

#[test]
fn point_quality_reduction_matches_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️28-point-quality-reducer.json")).unwrap();
    let mut reducer = PointQualityReduction::new(fixture["kept"].as_u64().unwrap() as usize).unwrap();
    let mut rows = Vec::new();
    for input in fixture["observations"].as_array().unwrap() {
        if let Some(row) = reducer.push(input[0].as_u64().unwrap() as usize, Some(input[1].as_f64().unwrap())).unwrap() { rows.push(row); }
    }
    if let Some(row) = reducer.finish().unwrap() { rows.push(row); }
    let expected: Vec<(f32, u16)> = fixture["rows"].as_array().unwrap().iter().map(|row| (row[0].as_f64().unwrap() as f32, row[1].as_u64().unwrap() as u16)).collect();
    assert_eq!(rows, expected);
}

#[test]
fn point_quality_reduction_rejects_gaps_invalid_and_overflow() {
    assert!(PointQualityReduction::new(0).is_none());
    let mut gap = PointQualityReduction::new(2).unwrap();
    assert!(gap.push(1, Some(1.0)).is_err());
    let mut missing = PointQualityReduction::new(2).unwrap();
    missing.push(0, Some(1.0)).unwrap();
    assert!(missing.finish().is_err());
    for value in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-1.0), Some(f64::MAX)] {
        let mut reducer = PointQualityReduction::new(1).unwrap();
        if reducer.push(0, value).is_ok() { assert!(reducer.finish().is_err()); }
    }
    let mut count = PointQualityReduction::new(1).unwrap();
    for _ in 0..u16::MAX { count.push(0, Some(0.0)).unwrap(); }
    assert!(count.push(0, Some(0.0)).is_err());
    let mut order = PointQualityReduction::new(2).unwrap();
    order.push(0, Some(1.0)).unwrap();
    order.push(1, Some(1.0)).unwrap();
    assert!(order.push(0, Some(1.0)).is_err());
}
