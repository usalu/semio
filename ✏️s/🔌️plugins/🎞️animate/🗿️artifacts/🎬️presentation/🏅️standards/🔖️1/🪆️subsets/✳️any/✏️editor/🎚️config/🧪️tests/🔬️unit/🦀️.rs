#[allow(unused_imports)]
use protocol::{ColdMutation, Mutation};
use crate::editor::animate::config::*;

#[test]
fn presentation_config_default_matches_the_existing_runtime_defaults() {
    let config = PresentationConfig::default();
    assert!(config.engagement_input.is_empty());
}

#[test]
fn presentation_config_dsl_round_trips() {
    let config = PresentationConfig { engagement_input: "2x2".into() };
    let text = pack::snapshot::ArtifactDsl::print_dsl(&config);
    let parsed = <PresentationConfig as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("config dsl round trip");
    assert_eq!(parsed, config);
}

#[test]
fn presentation_config_pack_round_trips() {
    let config = PresentationConfig { engagement_input: "add".into() };
    let bytes = pack::snapshot::ArtifactPack::encode_pack(&config);
    let decoded = <PresentationConfig as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("config pack round trip");
    assert_eq!(decoded, config);
}

//#region 🔖️ConfigMutationTests
fn round_trip_config(config: &PresentationConfig, operation: &PresentationConfigMutation) -> PresentationConfig {
    let forward = protocol::apply_diff_cold(operation.diff(config).diff(), config).expect("forward diff applies");
    let backwards = operation.inverse(config).expect("valid retained mutation inverse fixture");
    assert_eq!(backwards.len(), 1);
    let restored = protocol::apply_diff_cold(backwards[0].diff(&forward).diff(), &forward).expect("inverse diff applies");
    assert_eq!(&restored, config, "backwards() must exactly restore the pre-operation config");
    forward
}

#[test]
fn config_set_engagement_input_round_trips() {
    let config = PresentationConfig::default();
    let next = round_trip_config(&config, &PresentationConfigMutation::SetEngagementInput(SetEngagementInput { value: "2x2".into() }));
    assert_eq!(next.engagement_input, "2x2");
}

#[test]
fn config_op_text_round_trips_every_variant() {
    semio_os_store_test_support::assert_op_line_round_trip(&PresentationConfigMutation::SetEngagementInput(SetEngagementInput { value: "add".into() }));
}
//#endregion 🔖️ConfigMutationTests
