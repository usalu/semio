//! 🪡️ Relational persistence of linear planning and solver settings.

use super::*;
use pack::snapshot::ArtifactSqliteSnapshot;
use semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits;

#[test]
fn round_trips_linear_plan_and_solver_settings() {
    let source = Nest2dSnapshot {
        rules: Nest2dRules {
            search_lanes: Some(6),
            curve_tolerance: Some(0.025),
            linear: Some(Nest2dLinearSnapshot {
                priority: Nest2dLinearPriority::ShortestFirst,
                curve: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 6.0]],
                elements: vec![Nest2dLinearElement { part_id: "beam".into(), copy: 0, start: [-0.0, 0.0], end: [3.0, 0.0], pinned_distance: Some(1.5) }],
                gap: 0.5,
            }),
            ..Default::default()
        },
        ..Default::default()
    };
    let database = source.to_sqlite_database(&mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap();
    assert_eq!(database.table("nest2d_linear_vertex").unwrap().rows.len(), 3);
    assert_eq!(database.table("nest2d_linear_element").unwrap().rows.len(), 1);
    let restored = Nest2dSnapshot::from_sqlite_database(&database, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap();
    assert_eq!(restored, source);
    let linear = restored.rules.linear.unwrap();
    let element = &linear.elements[0];
    assert_eq!(element.start[0].to_bits(), (-0.0_f64).to_bits());
    assert_eq!(element.pinned_distance, Some(1.5));
}

#[test]
fn round_trips_stored_and_staged_linear_results() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("linear-result.json")).unwrap();
    let plan: Nest2dLinearSnapshot = semio_framework_pack_json::from_json_str(&fixture["plan"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let source_identity = linear_source_identity(&plan);
    assert_eq!(source_identity, fixture["linearStage"]["source"].as_str().unwrap());
    let source = Nest2dSnapshot {
        rules: Nest2dRules { linear: Some(plan), ..Default::default() },
        linear_result: Some(Nest2dStoredLinearResult { run_id: "accepted".into(), source: "source".into(), result: Nest2dLinearResult { placements: vec![Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: "beam".into(), copy: 2 }, distance: 1.5, translation: [-0.0, 3.0], angle: 0.25 }], unplaced: vec![Nest2dInstanceKey { part_id: "beam".into(), copy: 3 }] } }),
        linear_stage: Some(Nest2dLinearResultStage { run_id: "run".into(), source: source_identity, placement_total: 1, unplaced_total: 2, result: Nest2dLinearResult { placements: vec![], unplaced: vec![Nest2dInstanceKey { part_id: "beam".into(), copy: 4 }] } }),
        ..Default::default()
    };
    use semio_framework_value::ToValue;
    validate_snapshot(&source).unwrap();
    let expected: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&source.to_value())).unwrap();
    for field in ["linearResult", "linearStage"] {
        assert_eq!(expected[field]["source"], fixture[field]["source"]);
        assert_eq!(expected[field]["runId"], fixture[field]["runId"]);
        assert_eq!(expected[field]["result"]["placements"].as_array().unwrap().len(), fixture[field]["result"]["placements"].as_array().unwrap().len());
        assert_eq!(expected[field]["result"]["unplaced"], fixture[field]["result"]["unplaced"]);
    }
    assert_eq!(expected["linearResult"]["result"]["placements"][0]["distance"].as_f64(), fixture["linearResult"]["result"]["placements"][0]["distance"].as_f64());
    let text = crate::standards::v1::subsets::any::io::text::snapshot::print_dsl(&source);
    assert_eq!(crate::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&text).unwrap(), source);
    let binary = crate::standards::v1::subsets::any::io::binary::snapshot::encode(&source);
    assert_eq!(crate::standards::v1::subsets::any::io::binary::snapshot::decode(&binary).unwrap(), source);
    let database = source.to_sqlite_database(&mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap();
    let restored = Nest2dSnapshot::from_sqlite_database(&database, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap();
    assert_eq!(restored, source);
    assert_eq!(restored.linear_result.unwrap().result.placements[0].translation[0].to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn waiting_reservations_round_trip_all_snapshot_channels() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut source: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    source.waiting_reservations = vec![Nest2dInstanceKey { part_id: "a".into(), copy: 2 }];
    validate_snapshot(&source).unwrap();
    let text = crate::standards::v1::subsets::any::io::text::snapshot::print_dsl(&source);
    assert_eq!(crate::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&text).unwrap(), source);
    let binary = crate::standards::v1::subsets::any::io::binary::snapshot::encode(&source);
    assert_eq!(crate::standards::v1::subsets::any::io::binary::snapshot::decode(&binary).unwrap(), source);
    let database = source.to_sqlite_database(&mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap();
    assert_eq!(database.table("nest2d_waiting_reservation").unwrap().rows.len(), 1);
    assert_eq!(Nest2dSnapshot::from_sqlite_database(&database, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap(), source);
}

#[test]
fn sqlite_rejects_duplicate_linear_identities_at_snapshot_boundary() {
    use semio_os_kernel::sqlite_snapshot::SqliteValue;
    let element = Nest2dLinearElement { part_id: "beam".into(), copy: 0, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None };
    let mut source = Nest2dSnapshot {
        rules: Nest2dRules { linear: Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0]], elements: vec![element.clone()], gap: 0.0 }), ..Default::default() },
        linear_result: Some(Nest2dStoredLinearResult { run_id: "run".into(), source: "other".into(), result: Nest2dLinearResult { placements: vec![Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: "beam".into(), copy: 0 }, distance: 0.5, translation: [0.0, 0.0], angle: 0.0 }], unplaced: vec![Nest2dInstanceKey { part_id: "beam".into(), copy: 1 }] } }),
        ..Default::default()
    };
    let database = source.to_sqlite_database(&mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).unwrap();
    for (name, distinct_ordinal) in [("nest2d_linear_vertex", false), ("nest2d_linear_element", false), ("nest2d_linear_element", true), ("nest2d_linear_result", false), ("nest2d_linear_result_placement", false), ("nest2d_linear_result_unplaced", false)] {
        let mut duplicate = database.clone();
        let table = duplicate.table_mut(name).unwrap();
        let mut row = table.rows[0].clone();
        row.rowid = 100;
        row.values[0] = SqliteValue::Integer(100);
        if distinct_ordinal { row.values[2] = SqliteValue::Integer(1); }
        table.rows.push(row);
        assert!(Nest2dSnapshot::from_sqlite_database(&duplicate, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).is_err(), "{name}");
    }
    source.rules.linear.as_mut().unwrap().elements.push(element);
    assert!(source.to_sqlite_database(&mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default())).is_err());
}
