use semio_s_artifact_norm_en1991_mut_cranes::CranesMutation;
use semio_s_artifact_norm_en1991_mut_general::GeneralMutation;
use semio_s_artifact_norm_en1991_mut_general_more::GeneralMoreMutation;
use semio_s_artifact_norm_en1991_mut_silo_properties::SiloPropertiesMutation;
use semio_s_artifact_norm_en1991_mut_silos::SilosMutation;
use semio_s_artifact_norm_en1991_mut_snow::SnowMutation;
use semio_s_artifact_norm_en1991_mut_traffic::TrafficMutation;
use semio_s_artifact_norm_en1991_mut_traffic_load_models::TrafficLoadModelsMutation;
use semio_s_artifact_norm_en1991_mut_snow::change_altitude;
use semio_s_artifact_norm_en1991_mut_general::change_annex;
use semio_s_artifact_norm_en1991_mut_traffic::change_assumed_bridge_footway;
use semio_s_artifact_norm_en1991_mut_traffic_load_models::change_assumed_bridge_lm2;
use semio_s_artifact_norm_en1991_mut_traffic::change_assumed_bridge_tandem;
use semio_s_artifact_norm_en1991_mut_traffic_load_models::change_assumed_bridge_udl;
use semio_s_artifact_norm_en1991_mut_cranes::change_assumed_crane_horizontal;
use semio_s_artifact_norm_en1991_mut_cranes::change_assumed_crane_wheel;
use semio_s_artifact_norm_en1991_mut_silos::change_assumed_silo_patch;
use semio_s_artifact_norm_en1991_mut_silo_properties::change_assumed_silo_pressure;
use semio_s_artifact_norm_en1991_mut_silos::change_assumed_silo_wall_friction;
use semio_s_artifact_norm_en1991_mut_cranes::change_crane_claimed;
use semio_s_artifact_norm_en1991_mut_silos::change_silo_claimed;
use semio_s_artifact_norm_en1991_mut_snow::change_snow_zone;
use semio_s_artifact_norm_en1991_mut_general_more::change_structure_kind;
use super::*;
use protocol::{ColdMutation, Mutation, SemanticMutation};

fn round_trip(base: &En1991Snapshot, operation: &En1991Mutation) -> En1991Snapshot {
    let forward = protocol::apply_diff_cold(operation.diff(base).diff(), base).expect("valid mutation diff");
    let backwards = operation.inverse(base).expect("valid retained mutation inverse fixture");
    let mut restored = forward.clone();
    for back in &backwards {
        restored = protocol::apply_diff_cold(back.diff(&restored).diff(), &restored).expect("valid mutation diff");
    }
    assert_eq!(&restored, base, "inverse must exactly restore the pre-operation fixture");
    forward
}

#[semio_framework_async_macros::async_test]
async fn change_annex_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::General(GeneralMutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: crate::document::AnnexChoice::En }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.annex, crate::document::AnnexChoice::En);
}

#[semio_framework_async_macros::async_test]
async fn change_snow_zone_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Snow(SnowMutation::ChangeSnowZone(change_snow_zone::ChangeSnowZone { new_snow_zone: "3".into() }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.snow_zone, "3".to_string());
}

#[semio_framework_async_macros::async_test]
async fn change_altitude_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Snow(SnowMutation::ChangeAltitude(change_altitude::ChangeAltitude { new_altitude: 321.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.altitude, 321.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_bridge_tandem_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Traffic(TrafficMutation::ChangeAssumedBridgeTandem(change_assumed_bridge_tandem::ChangeAssumedBridgeTandem { new_assumed_bridge_tandem: 111000.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_bridge_tandem, 111000.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_bridge_udl_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::TrafficLoadModels(TrafficLoadModelsMutation::ChangeAssumedBridgeUdl(change_assumed_bridge_udl::ChangeAssumedBridgeUdl { new_assumed_bridge_udl: 7777.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_bridge_udl, 7777.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_bridge_lm2_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::TrafficLoadModels(TrafficLoadModelsMutation::ChangeAssumedBridgeLm2(change_assumed_bridge_lm2::ChangeAssumedBridgeLm2 { new_assumed_bridge_lm2: 222000.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_bridge_lm2, 222000.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_bridge_footway_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Traffic(TrafficMutation::ChangeAssumedBridgeFootway(change_assumed_bridge_footway::ChangeAssumedBridgeFootway { new_assumed_bridge_footway: 4444.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_bridge_footway, 4444.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_crane_wheel_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Cranes(CranesMutation::ChangeAssumedCraneWheel(change_assumed_crane_wheel::ChangeAssumedCraneWheel { new_assumed_crane_wheel: 99000.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_crane_wheel, 99000.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_crane_horizontal_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Cranes(CranesMutation::ChangeAssumedCraneHorizontal(change_assumed_crane_horizontal::ChangeAssumedCraneHorizontal { new_assumed_crane_horizontal: 12000.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_crane_horizontal, 12000.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_silo_pressure_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::SiloProperties(SiloPropertiesMutation::ChangeAssumedSiloPressure(change_assumed_silo_pressure::ChangeAssumedSiloPressure { new_assumed_silo_pressure: 33000.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_silo_pressure, 33000.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_silo_patch_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Silos(SilosMutation::ChangeAssumedSiloPatch(change_assumed_silo_patch::ChangeAssumedSiloPatch { new_assumed_silo_patch: 11000.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_silo_patch, 11000.0);
}

#[semio_framework_async_macros::async_test]
async fn change_assumed_silo_wall_friction_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Silos(SilosMutation::ChangeAssumedSiloWallFriction(change_assumed_silo_wall_friction::ChangeAssumedSiloWallFriction { new_assumed_silo_wall_friction: 8800.0 }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.assumed_silo_wall_friction, 8800.0);
}

#[semio_framework_async_macros::async_test]
async fn change_structure_kind_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::GeneralMore(GeneralMoreMutation::ChangeStructureKind(change_structure_kind::ChangeStructureKind { new_structure_kind: crate::StructureKind::Bridge }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.structure_kind, crate::StructureKind::Bridge);
}

#[semio_framework_async_macros::async_test]
async fn change_crane_claimed_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Cranes(CranesMutation::ChangeCraneClaimed(change_crane_claimed::ChangeCraneClaimed { new_crane_claimed: true }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.crane_claimed, true);
}

#[semio_framework_async_macros::async_test]
async fn change_silo_claimed_round_trips() {
    let base = En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mutation = En1991Mutation::Silos(SilosMutation::ChangeSiloClaimed(change_silo_claimed::ChangeSiloClaimed { new_silo_claimed: true }));
    let after = round_trip(&base, &mutation);
    assert_eq!(after.silo_claimed, true);
}
