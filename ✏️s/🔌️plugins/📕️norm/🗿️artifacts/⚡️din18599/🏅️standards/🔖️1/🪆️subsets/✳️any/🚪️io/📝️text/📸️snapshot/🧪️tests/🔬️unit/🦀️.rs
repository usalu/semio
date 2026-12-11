use crate::snapshot::*;

#[semio_framework_async_macros::async_test]
async fn document_dsl_round_trips() {
    semio_os_store_test_support::assert_dsl_round_trip(&Din18599Snapshot::default());
}

#[semio_framework_async_macros::async_test]
async fn bundled_example_fixture_parses_and_round_trips() {
    let document = parse_dsl(DEFAULT_EXAMPLE_TEXT).expect("parse bundled example");
    semio_os_store_test_support::assert_dsl_round_trip(&document);
}

#[semio_framework_async_macros::async_test]
async fn fan_schedules_round_trip_in_json_and_dsl() {
    use semio_s_artifact_norm_din18599_model::FanOperatingSchedule;
    for (schedule, wire) in [
        (FanOperatingSchedule::IndividualOffice2018, "individualOffice2018"),
        (FanOperatingSchedule::GroupOffice2018, "groupOffice2018"),
        (FanOperatingSchedule::ClassroomOrKindergarten2018, "classroomOrKindergarten2018"),
    ] {
        let mut document = Din18599Snapshot::default();
        document.zones[0].fan_schedule = Some(schedule);
        let json = encode_din18599_snapshot_json(&document);
        assert!(json.contains(&format!("\"fanSchedule\":\"{wire}\"")));
        assert_eq!(decode_din18599_snapshot_json(&json).expect("JSON"), document);
        semio_os_store_test_support::assert_dsl_round_trip(&document);
    }
}
