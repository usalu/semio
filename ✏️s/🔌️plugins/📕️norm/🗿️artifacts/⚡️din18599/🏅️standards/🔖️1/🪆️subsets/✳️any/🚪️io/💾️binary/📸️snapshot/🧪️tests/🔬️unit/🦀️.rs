use crate::binary::snapshot::*;

#[semio_framework_async_macros::async_test]
async fn document_dsl_pack_equivalence() {
    semio_os_store_test_support::assert_dsl_pack_equivalence(&Din18599Snapshot::default());
}

#[semio_framework_async_macros::async_test]
async fn pack_round_trips() {
    let document = Din18599Snapshot::default();
    let bytes = encode(&document);
    assert_eq!(decode(&bytes).expect("decode"), document);
}

#[semio_framework_async_macros::async_test]
async fn pack_schema_identity_is_derived() {
    semio_os_store_test_support::assert_pack_schema_identity(&Din18599Snapshot::default());
}
#[semio_framework_async_macros::async_test]
async fn fan_schedules_round_trip_in_pack() {
    use semio_s_artifact_norm_din18599_model::FanOperatingSchedule;
    for schedule in [FanOperatingSchedule::IndividualOffice2018, FanOperatingSchedule::GroupOffice2018, FanOperatingSchedule::ClassroomOrKindergarten2018] {
        let mut document = Din18599Snapshot::default();
        document.zones[0].fan_schedule = Some(schedule);
        assert_eq!(decode(&encode(&document)).expect("decode"), document);
    }
}

#[semio_framework_async_macros::async_test]
async fn transparent_area_ratio_round_trips_in_pack() {
    for value in [None, Some(0.0), Some(0.7), Some(1.0)] {
        let mut document = Din18599Snapshot::default();
        document.elements[0].transparent_area_ratio = value;
        assert_eq!(decode(&encode(&document)).expect("decode"), document);
    }
}
