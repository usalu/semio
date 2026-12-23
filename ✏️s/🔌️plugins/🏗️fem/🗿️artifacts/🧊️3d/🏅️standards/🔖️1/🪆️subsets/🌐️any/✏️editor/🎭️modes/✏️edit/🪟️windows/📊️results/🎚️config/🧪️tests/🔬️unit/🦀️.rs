use super::*;
use protocol::{ColdMutation, Mutation};
use protocol::OpBinary;
use protocol::OpText;


#[test]
fn fem3d_window_config_results_matches_neutral_fixture_and_codecs() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️contract/🪪️document-contract/🔣️.json")).expect("FEM window fixture");
    for candidate in fixture["valid"].as_array().expect("neutral valid cases") {
        let base: Fem3dResultsWindowConfig = semio_framework_pack_json::from_json_str(&candidate.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("neutral FEM window config");
        let mutation = Fem3dResultsWindowConfigMutation::Update(Fem3dResultsWindowConfigUpdate { patch: Box::new(Fem3dResultsWindowConfigPatch::replacing(&base)) });
        let after = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("FEM window diff");
        assert_eq!(after, base);
        assert_eq!(Fem3dResultsWindowConfigMutation::parse_op(&mutation.print_op()).expect("FEM text mutation"), mutation);
        assert_eq!(Fem3dResultsWindowConfigMutation::decode_op(&mutation.encode_op().expect("FEM binary mutation")).expect("FEM decoded mutation"), mutation);
        let text = pack::snapshot::ArtifactDsl::print_dsl(&base);
        assert_eq!(<Fem3dResultsWindowConfig as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("FEM window text"), base);
        let bytes = pack::snapshot::ArtifactPack::encode_pack(&base);
        assert_eq!(<Fem3dResultsWindowConfig as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("FEM window pack"), base);
    }
    let mut admitted_invalid = Vec::new();
    for row in fixture["invalid"].as_array().expect("neutral invalid cases") {
        let kind = row["kind"].as_str().expect("neutral invalid case kind");
        let mut candidate = fixture["valid"][0].clone();
        match kind {
            "unknown" => candidate["locale"] = serde_json::json!("de"),
            "camera-null" => candidate["camera"] = serde_json::Value::Null,
            "camera-unknown" => candidate["camera"]["extra"] = serde_json::json!(true),
            "camera-opaque" => candidate["camera"] = serde_json::json!({ "json": "{}" }),
            "camera-short" => candidate["camera"]["position"] = serde_json::json!([8, -3]),
            "camera-zero" => candidate["camera"]["zoom"] = serde_json::json!(0),
            "bad-mode" => candidate["resultMode"] = serde_json::json!("harmonic"),
            "animation-null" => candidate["animation"] = serde_json::Value::Null,
            "animation-unknown" => candidate["animation"]["extra"] = serde_json::json!(true),
            "bad-loop-mode" => candidate["animation"]["loopMode"] = serde_json::json!("bounce"),
            "bad-waveform" => candidate["animation"]["waveform"] = serde_json::json!("square"),
            "bad-contour-scalar" => candidate["contourScalar"] = serde_json::json!("sxx"),
            _ => panic!("unknown neutral invalid case {kind}"),
        }
        if semio_framework_pack_json::from_json_str::<Fem3dResultsWindowConfig>(&candidate.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).is_ok() {
            admitted_invalid.push(kind);
        }
    }
    assert!(admitted_invalid.is_empty(), "FEM native admitted invalid neutral cases: {admitted_invalid:?}");
}
