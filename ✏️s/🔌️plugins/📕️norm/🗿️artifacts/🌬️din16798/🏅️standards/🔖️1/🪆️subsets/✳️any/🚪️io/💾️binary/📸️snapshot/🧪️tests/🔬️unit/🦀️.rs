use crate::binary::snapshot::*;

#[semio_framework_async_macros::async_test]
async fn document_dsl_pack_equivalence() {
    semio_os_store_test_support::assert_dsl_pack_equivalence(&Din16798Snapshot::default());
}

#[semio_framework_async_macros::async_test]
async fn pack_round_trips() {
    let document = Din16798Snapshot::default();
    let bytes = encode(&document);
    assert_eq!(decode(&bytes).expect("decode"), document);
}

#[semio_framework_async_macros::async_test]
async fn seasonal_operation_choice_survives_binary() {
    for mode in ["fixed_hvac_seasonal_operating", "fixed_hvac_personal_fan"] {
        let mut document = Din16798Snapshot::default();
        document.zones[0].comfort_model = mode.into();
        assert_eq!(decode(&encode(&document)).unwrap(), document);
    }
}
