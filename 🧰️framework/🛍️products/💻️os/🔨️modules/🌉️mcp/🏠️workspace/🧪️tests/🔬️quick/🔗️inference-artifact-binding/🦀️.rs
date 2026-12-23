/// 🔗️ Inference artifact binding: the bound inference rows and commands and the binding field, encoding and contract laws.


/// 🧾️ One declared inference row carrying a published contract, for the binding laws below. The
/// shape is exactly what a re-described `🀄️wfc` commits under
/// `contributions.inferenceServices[].payload`.
fn bound_inference_row(required: bool, encoding: &str) -> semio_framework::ContributedInferenceMetadata {
    semio_framework::ContributedInferenceMetadata {
        owner: "wfc".into(),
        artifact_kind: "s.wfc.bitmap".into(),
        artifact_schema: "s.wfc.bitmap".into(),
        artifact_schema_version: 1,
        inference_schema: "s.wfc.bitmap.solve".into(),
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        contributor: "wfc".into(),
        depends_on: Vec::new(),
        payload: Some(semio_framework::InferencePayloadContract {
            payload_schema_id: "s.wfc.bitmap.inference.request.v1".into(),
            input_schema: "{\"type\":\"object\"}".into(),
            output_schema: "{\"type\":\"object\"}".into(),
            progress_unit: "cells".into(),
            artifact_binding: Some(semio_framework::InferenceArtifactBinding { field: String::new(), encoding: encoding.into(), required }),
            commit: None,
        }),
    }
}

fn bound_inference_command(document: Option<ArtifactDocumentBinding>, payload: &[u8]) -> InferCommand {
    InferCommand { plugin_id: "wfc".into(), artifact_kind: "s.wfc.bitmap".into(), inference_schema: "s.wfc.bitmap.solve".into(), document_generation:3,retained_policy:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2},revision:7,cancellation_id:"original binding cancellation".into(),work_units:11,maximum_elapsed_milliseconds:13, canonical_payload: payload.to_vec(),artifact_id:String::new(), artifact_document: document,cancel:InferenceCancel::default() }
}

/// 🔗️ A member binding keeps the caller's parameters as the body and carries the artifact's head pack as the `document:pack` dependency.
#[test]
fn a_named_artifact_travels_as_the_document_pack_dependency() {
    let declared = bound_inference_row(true, semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER);
    let command = bound_inference_command(Some(ArtifactDocumentBinding { pack: b"PACK-BYTES".to_vec(), children: vec![("member".into(), b"CHILD".to_vec())] }), br#"{"seed":7}"#);
    assert_eq!(bind_inference_document(&declared, &command).expect("a named artifact binds"), br#"{"seed":7}"#.to_vec());
    let dependencies = inference_dependencies(&declared, &command);
    assert_eq!(dependencies, vec![(semio_framework::INFERENCE_DOCUMENT_DEPENDENCY.to_string(), &b"PACK-BYTES"[..]), ("member".to_string(), &b"CHILD"[..])]);
}

/// 🫙️ A member binding without parameters sends an empty object.
#[test]
fn a_member_binding_without_parameters_sends_an_empty_object() {
    let declared = bound_inference_row(true, semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER);
    let command = bound_inference_command(Some(ArtifactDocumentBinding::default()), b"");
    assert_eq!(bind_inference_document(&declared, &command).expect("binds"), b"{}".to_vec());
}

/// 🚧️ A required binding with no artifact and no parameters never reaches a guest: the refusal names the tool argument.
#[test]
fn a_required_binding_without_an_artifact_refuses_by_name() {
    let declared = bound_inference_row(true, semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER);
    let fault = bind_inference_document(&declared, &bound_inference_command(None, b"{}")).expect_err("a required binding with no artifact is refused");
    assert!(fault.message.contains("artifactId"), "{}", fault.message);
}

/// 🚧️ An encoding this gateway has no writer for is named, never silently written in another shape.
#[test]
fn an_unknown_binding_encoding_is_refused_rather_than_guessed() {
    let declared = bound_inference_row(true, "artifact-dsl-text");
    let fault = bind_inference_document(&declared, &bound_inference_command(Some(ArtifactDocumentBinding::default()), b"{}")).expect_err("an unwritable encoding is refused");
    assert!(fault.message.contains("artifact-dsl-text") && fault.message.contains(semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER), "{}", fault.message);
}

/// 🫙 An inference that publishes no contract keeps the caller's body and gets no document dependency.
#[test]
fn an_inference_without_a_published_contract_passes_its_payload_through() {
    let mut declared = bound_inference_row(true, semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER);
    declared.payload = None;
    let command = bound_inference_command(Some(ArtifactDocumentBinding { pack: b"PACK".to_vec(), children: Vec::new() }), br#"{"seed":7}"#);
    assert_eq!(bind_inference_document(&declared, &command).expect("no contract, no binding"), br#"{"seed":7}"#.to_vec());
    assert!(inference_dependencies(&declared, &command).is_empty());
}

/// 🔁️ The inference wire the owned codec writes and reads is the wire the reference codec writes and reads: the request, the roster rows and the result decode to the same documents.
#[test]
fn the_owned_codec_speaks_the_inference_wire_like_the_reference_codec() {
    use semio_os_mcp_schema::schema::{ArtifactInferenceBudgetV1, ArtifactInferenceCacheModeV1, ArtifactInferenceRequestV1, ArtifactInferenceResultV1};
    let request = ArtifactInferenceRequestV1 {
        wire_version: 3,
        owner: "wfc".into(),
        artifact_kind: "s.wfc.bitmap".into(),
        artifact_schema: "s.wfc.bitmap".into(),
        artifact_schema_version: 1,
        inference_schema: "s.wfc.bitmap.solve".into(),
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        revision: 9,
        generation: 3,
        source_dialect: "s.wfc.bitmap".into(),
        policy: 3,
        budgets: ArtifactInferenceBudgetV1 { allocation_bytes: 1 << 20, work_units: 77, recursion_depth: 4 },
        retained: semio_framework_value::RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 64, maximum_capacity_bytes: 128, maximum_release_bytes: 256, maximum_depth: 5 },
        cancellation_id: "cancel-1".into(),
        previous_state: None,
        requested_cache_mode: ArtifactInferenceCacheModeV1::Cold,
        canonical_payload: 10,
        dependencies: vec![("s.wfc.bitmap.prepare".into(), 2)],
    };
    let ours: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&request)).expect("the owned codec writes JSON");
    assert_eq!(ours, serde_json::to_value(&request).expect("the reference codec writes JSON"));
    let rows = vec![bound_inference_row(true, semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER), { let mut plain = bound_inference_row(false, "artifact-pack-member"); plain.payload = None; plain.depends_on = vec!["s.wfc.bitmap.prepare".into()]; plain }];
    let roster: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&rows)).expect("the owned codec writes the roster");
    assert_eq!(roster, serde_json::to_value(&rows).expect("the reference codec writes the roster"));
    let result_text = r#"{"wireVersion":2,"owner":"wfc","artifactKind":"s.wfc.bitmap","inferenceSchema":"s.wfc.bitmap.solve","revision":9,"generation":3,"complete":true,"actualCacheMode":"incremental","canonicalPayload":2,"diagnostics":["ignored"]}"#;
    let decoded: ArtifactInferenceResultV1 = semio_framework_pack_json::from_json_str(result_text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the owned codec reads the result");
    assert_eq!(decoded, serde_json::from_str::<ArtifactInferenceResultV1>(result_text).expect("the reference codec reads the result"));
    let absent: ArtifactInferenceResultV1 = semio_framework_pack_json::from_json_str(r#"{"wireVersion":2,"owner":"o","artifactKind":"k","inferenceSchema":"i","revision":1,"generation":1,"complete":false,"actualCacheMode":"cold"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("an absent payload reads as none");
    assert_eq!(absent.canonical_payload, None);
}

