/// 📖️ Artifact resources and probe edits: artifact resource validation and schemas, probe mutation commit, undo and redo, the base64 vector and the plugin entry lookup.

#[test]
fn read_artifact_resource_validation_rejects_unknown_documents() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), crate::test_host_driver_policy(), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let error = workspace.read_resource("semio://artifact/does-not-exist/validation").expect_err("must not fabricate `valid: true` for an artifact this workspace has never seen");
    assert_eq!(error.code, GatewayErrorCode::NotFound);
}

#[test]
fn reading_a_missing_artifact_is_not_found_for_every_sub_resource() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), crate::test_host_driver_policy(), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/missing-artifact-resources.json")).expect("neutral missing-artifact reads");
    for read in fixture["reads"].as_array().expect("reads") {
        let uri = read["uri"].as_str().expect("uri");
        let error = workspace.read_resource(uri).expect_err(uri);
        assert_eq!(error.code.wire_name(), read["code"].as_str().expect("code"), "{uri}");
    }
}

#[tokio::test]
async fn read_artifact_resource_schema_is_real_for_an_open_probe() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), crate::test_host_driver_policy(), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    workspace.ensure_probe_artifact("probe-schema", serde_json::json!({}).into()).await.expect("seed");
    let contents = workspace.read_resource("semio://artifact/probe-schema/schema").expect("real answer for an open probe artifact");
    let body: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().expect("text body")).expect("json body");
    assert_eq!(body["schema"], PROBE_SCHEMA);
}

#[tokio::test]
async fn apply_probe_mutation_commits_a_real_second_edit_beyond_the_seed() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), crate::test_host_driver_policy(), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let seeded = workspace.ensure_probe_artifact("probe-mutate", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let mutated = workspace.apply_probe_mutation("probe-mutate", serde_json::json!({ "n": 2 }).into()).await.expect("real second commit");
    assert_ne!(seeded.head_edit_id, mutated.head_edit_id, "a genuine second edit gets a genuinely different edit id");
    assert_ne!(seeded, mutated, "the revision stamp a real caller would compare as `expectedRevision` differs — this is exactly the predicate REVISION_CONFLICT is built on");
    let bytes = workspace.read_artifact_bytes("probe-mutate").expect("read").expect("artifact exists");
    assert!(bytes.0.len() > 0, "the mutated pack is real, non-empty bytes");
}

#[tokio::test]
async fn undo_then_redo_round_trips_a_real_probe_mutation() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:test".to_string(), Vec::new(), empty_catalog(), crate::test_host_driver_policy(), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    workspace.ensure_probe_artifact("probe-undo-redo", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    workspace.apply_probe_mutation("probe-undo-redo", serde_json::json!({ "n": 2 }).into()).await.expect("second commit");
    let undone = workspace.undo_probe_mutation("probe-undo-redo").await.expect("real undo");
    assert_eq!(serde_json::Value::from(undone), serde_json::json!({ "n": 1 }), "undo reverts to the seeded value for real");
    let redone = workspace.redo_probe_mutation("probe-undo-redo").await.expect("real redo");
    assert_eq!(serde_json::Value::from(redone), serde_json::json!({ "n": 2 }), "redo restores the undone edit for real — a genuine round trip");
}

#[test]
fn base64_encode_matches_a_known_vector() {
    assert_eq!(base64_encode(b"hello"), "aGVsbG8=");
    assert_eq!(base64_encode(b""), "");
}

#[test]
fn find_plugin_entry_reports_a_typed_not_found_for_an_unknown_plugin() {
    let error = find_plugin_entry(&[], "does-not-exist").expect_err("must not fabricate an entry");
    assert_eq!(error.code, GatewayErrorCode::NotFound);
}

#[tokio::test]
async fn probe_set_value_inverse_diffs_sum_to_the_negative_diff() {
    let base = |json: serde_json::Value| ProbeSnapshot(json.into());
    let set = |json: serde_json::Value| ProbeMutation::SetValue(json.into());
    store::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&set(serde_json::json!({ "n": 2, "tags": ["a", "b"] })), &base(serde_json::json!({ "n": 1 }))).await;
    store::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&set(serde_json::json!([1, { "leaf": "x" }, 3])), &base(serde_json::json!("scalar"))).await;
    store::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&set(serde_json::json!({ "n": 1 })), &base(serde_json::json!(null))).await;
}

#[tokio::test]
async fn canonical_pair_validation_matches_independent_json_oracle() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/canonical-pair-validation.json")).unwrap();
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:validation".to_string(), Vec::new(), empty_catalog(), crate::test_host_driver_policy(), serde_json::from_str(include_str!("../../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    workspace.ensure_probe_artifact("validate-pair", serde_json::json!({ "n": 1 }).into()).await.expect("seed");
    let (_, spr) = workspace.read_artifact_bytes("validate-pair").unwrap().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let pack = case["pack"].as_str().unwrap();
        let expected = case["valid"].as_bool().unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(pack).is_ok(), expected, "independent JSON decoder: {}", case["id"]);
        let decoded = <ProbeSnapshot as pack::snapshot::ArtifactPack>::decode_pack_with(pack.as_bytes(), &store::PackDecodeOptions::default());
        assert_eq!(decoded.is_ok(), expected, "owned snapshot decoder: {}", case["id"]);
        if !expected {
            let codec = store::os_store::codec_registry::document_kind_codec(law["schema"].as_str().unwrap()).await.unwrap().expect("registered owner codec");
            assert!(codec.print_mirror(pack.as_bytes(), &spr).await.is_err(), "invalid pair: {}", case["id"]);
        }
    }
    let resources = workspace.read_resource("semio://artifact/validate-pair/validation").expect("validation resource");
    let report: serde_json::Value = serde_json::from_str(resources[0].text.as_deref().unwrap()).unwrap();
    assert_eq!(report["valid"], true);
}
