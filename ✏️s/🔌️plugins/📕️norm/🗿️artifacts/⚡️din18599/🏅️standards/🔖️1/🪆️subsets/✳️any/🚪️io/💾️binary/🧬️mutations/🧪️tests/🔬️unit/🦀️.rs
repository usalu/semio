use crate::binary::*;
use semio_s_artifact_norm_din18599_mut_building::change_net_floor_area_m2;
use semio_s_artifact_norm_din18599_mut_element_fields::change_element_transparent_area_ratio::ChangeElementTransparentAreaRatio;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

fn sample_mutation() -> Din18599Mutation {
    Din18599Mutation::ChangeNetFloorAreaM2(change_net_floor_area_m2::ChangeNetFloorAreaM2 {
        new_net_floor_area_m2: 120.0,
    })
}

#[semio_framework_async_macros::async_test]
async fn op_binary_round_trips_and_agrees_with_text() {
    let mutation = sample_mutation();
    semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
    let bytes = encode_op(&mutation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), mutation);
    for new_transparent_area_ratio in [None, Some(0.0), Some(0.7)] {
        let mutation = Din18599Mutation::ChangeElementTransparentAreaRatio(ChangeElementTransparentAreaRatio {
            element_id: "win-s".into(),
            new_transparent_area_ratio,
        });
        semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
        assert_eq!(decode_op(&encode_op(&mutation).unwrap()).unwrap(), mutation);
    }
}

#[semio_framework_async_macros::async_test]
async fn document_text_round_trips_through_store() {
    let envelope = store::os_store::document_materialize::create_document_envelope("norm.din18599/v1", "din18599", Din18599Snapshot::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = semio_os_store_test_support::plain_test_store(envelope).await;
    store
        .dispatch(store::os_store::store_schema::ArtifactCommand::Apply {
            mutations: vec![sample_mutation()],
            transaction: None,
        }, &mut semio_plugin::artifact_app_laws::fixture_identity())
        .await
        .expect("apply");
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    semio_os_store_test_support::close_plain_test_store(&mut store);
}

#[semio_framework_async_macros::async_test]
async fn thermal_bridge_evidence_event_round_trips_text_and_binary() {
    use semio_s_artifact_norm_din18599_model::{ThermalBridgeCategory, ThermalBridgeCorrectionEvidence, ThermalBridgeEvidence};
    use semio_s_artifact_norm_din18599_mut_building::change_thermal_bridge_correction::ChangeThermalBridgeCorrection;
    let evidence = ThermalBridgeCorrectionEvidence { category: ThermalBridgeCategory::B, coverage_confirmed: true, bridges: vec![ThermalBridgeEvidence { id: "reveal".into(), source: "guide".into(), length_m: 48.3, actual_psi_w_mk: 0.18, reference_psi_w_mk: Some(0.07) }] };
    for value in [Some(evidence), None] {
        let mutation = Din18599Mutation::ChangeThermalBridgeCorrection(ChangeThermalBridgeCorrection { new_thermal_bridge_correction: value });
        semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
        assert_eq!(decode_op(&encode_op(&mutation).unwrap()).unwrap(), mutation);
    }
}

#[semio_framework_async_macros::async_test]
async fn air_treatment_evidence_event_round_trips_text_and_binary() {
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
    use semio_s_artifact_norm_din18599_mut_building::change_air_treatment_evidence::ChangeAirTreatmentEvidence;
    let evidence = AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "adjusted".into(), airflow_reference: "design".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir };
    for value in [Some(evidence), None] {
        let mutation = Din18599Mutation::ChangeAirTreatmentEvidence(ChangeAirTreatmentEvidence { new_air_treatment_evidence: value });
        semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
        assert_eq!(decode_op(&encode_op(&mutation).unwrap()).unwrap(), mutation);
    }
}

#[test]
fn every_mutation_kind_has_exactly_one_binary_record() {
    let mut records: Vec<_> = dsl::protocol_record::records(COMPONENT_PROTOCOL_SEMIO).collect();
    let mut kinds: Vec<_> = <Din18599Mutation as protocol::SemanticMutation<Din18599Snapshot>>::kinds().iter().map(|descriptor| descriptor.kind).collect();
    let mut tags: Vec<_> = records.iter().map(|(_, tag)| *tag).collect();
    records.sort_unstable();
    kinds.sort_unstable();
    tags.sort_unstable();
    tags.dedup();
    assert_eq!(records.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(), kinds);
    assert_eq!(tags.len(), kinds.len());
}

#[test]
fn zone_evidence_events_round_trip_text_and_binary() {
    for text in [
        include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🕰change-zone-occupancy-profile/✅apply/🔣️.mutation.json"),
        include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🕰change-zone-occupancy-profile/🧹clear/🔣️.mutation.json"),
        include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/☀️change-zone-facade-daylight/✅apply/🔣️.mutation.json"),
        include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/☀️change-zone-facade-daylight/🧹clear/🔣️.mutation.json"),
        include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/💡️change-zone-lighting-room-index/✅apply/🔣️.mutation.json"),
        include_str!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/💡️change-zone-lighting-room-index/🧹clear/🔣️.mutation.json"),
    ] {
        let mutation = crate::text::decode_din18599_mutation_json(text).unwrap();
        semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
        assert_eq!(decode_op(&encode_op(&mutation).unwrap()).unwrap(), mutation);
    }
}
