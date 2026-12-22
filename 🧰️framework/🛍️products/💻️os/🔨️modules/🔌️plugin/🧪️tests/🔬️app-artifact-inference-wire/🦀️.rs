mod artifact_inference_wire_tests {
    use super::*;

    #[derive(serde::Deserialize)]
    #[serde(rename_all="camelCase",deny_unknown_fields)]
    struct OriginalCaller{pub operation:u64,pub generation:u64,pub fuel:u64,pub deadline_us:u64,pub clock_us:u64,pub grant:RetainedCloneGrant}
    /// 🎟️ Each test issues its one independently authored finite parent context before inspecting a child request.
    #[doc(hidden)]
pub fn original_context<'a>(sequence:&'a mut u64,recipient:&'a mut RetainedCloneProgress)->semio_plugin_decl_registry::ArtifactInferenceStepContext<'a>{
        let policy:OriginalCaller=serde_json::from_str(include_str!("🧫️fixtures/🎟️caller.json")).unwrap();assert_eq!(policy.clock_us,1);
        semio_framework_job::StepContext::new(semio_framework_job::OperationId(policy.operation),semio_framework_job::Generation(policy.generation),semio_framework_job::StepBudget::new(policy.fuel,policy.deadline_us,policy.grant),semio_framework_job::root_cancel_token(),||Some(1),sequence,recipient)
    }

    #[doc(hidden)]
pub async fn metadata(inference_schema: &'static str) -> ArtifactInferenceServiceMetadata {
        ArtifactInferenceServiceMetadata {
            owner: "s.test",
            artifact_kind: "s.test",
            artifact_schema: "s.test.schema",
            artifact_schema_version: 1,
            inference_schema,
            inference_schema_version: 1,
            algorithm_version: 1,
            policy_version: 1,
            payload: None,
        }
    }

    fn echo(request: &ArtifactInferenceExecutionRequest<'_>, cx:&mut semio_plugin_decl_registry::ArtifactInferenceStepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError> {
        assert_eq!((cx.operation().0,cx.generation().0),(request.operation,request.generation));
        Ok(ArtifactInferenceExecution { retirement_progress: Default::default(), canonical_payload: Some(request.canonical_payload.to_vec()), diagnostics: Vec::new(), validity: "valid".into(), quality: "complete".into(), complete: true, actual_cache_mode: request.requested_cache_mode.clone() }.into_step(true))
    }

    #[doc(hidden)]
pub fn cancel(request: &ArtifactInferenceExecutionRequest<'_>, cx:&mut semio_plugin_decl_registry::ArtifactInferenceStepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError> {
        cancel_artifact_inference(request.cancellation_id)?;
        echo(request,cx)
    }

    /// 🖼️ The request frame, written independently of the guest's reader: byte members as lengths, then the bytes.
    fn frame(request: &WireArtifactInferenceRequest) -> Vec<u8> {
        let mut header: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(request)).unwrap();
        header["policy"] = serde_json::json!(request.policy.len());
        header["previousState"] = serde_json::json!(request.previous_state.as_ref().map(Vec::len));
        header["canonicalPayload"] = serde_json::json!(request.canonical_payload.len());
        header["dependencies"] = serde_json::json!(request.dependencies.iter().map(|(name, bytes)| (name, bytes.len())).collect::<Vec<_>>());
        let mut segments: Vec<&[u8]> = vec![&request.policy, request.previous_state.as_deref().unwrap_or_default(), &request.canonical_payload];
        segments.extend(request.dependencies.iter().map(|(_, bytes)| bytes.as_slice()));
        semio_framework::encode_inference_frame(header.to_string().as_bytes(), &segments).unwrap()
    }

    /// 🖼️ The result frame read back into its record; dependency bytes are not echoed.
    fn unframe(bytes: &[u8]) -> WireArtifactInferenceResult {
        let (header, mut body) = semio_framework::split_inference_frame(bytes).expect("the result is framed");
        let mut header: serde_json::Value = serde_json::from_slice(header).unwrap();
        let mut take = |length: &serde_json::Value| length.as_u64().map(|length| semio_framework::take_inference_segment(&mut body, length).expect("declared segment").to_vec());
        let (policy, previous_state, canonical_payload) = (take(&header["policy"]), take(&header["previousState"]), take(&header["canonicalPayload"]));
        assert!(body.is_empty());
        header["policy"] = serde_json::json!(policy);
        header["previousState"] = serde_json::json!(previous_state);
        header["canonicalPayload"] = serde_json::json!(canonical_payload);
        for row in header["dependencies"].as_array_mut().unwrap() {
            row[1] = serde_json::json!([]);
        }
        semio_framework_pack_json::from_json_str(&header.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the result decodes")
    }

    #[doc(hidden)]
pub async fn request(inference_schema: &str) -> WireArtifactInferenceRequest {
        WireArtifactInferenceRequest {
            wire_version: ARTIFACT_INFERENCE_WIRE_VERSION,
            owner: "s.test".into(),
            artifact_kind: "s.test".into(),
            artifact_schema: "s.test.schema".into(),
            artifact_schema_version: 1,
            inference_schema: inference_schema.into(),
            inference_schema_version: 1,
            algorithm_version: 1,
            policy_version: 1,
            revision: 3,
            generation: 4,
            source_dialect: "s.test.standard.v1.dialect.canonical".into(),
            policy: vec![1],
            budgets: WireArtifactInferenceBudget { allocation_bytes: 128, work_units: 2, recursion_depth: 1 },
            retained: semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 7, maximum_copy_bytes: 3, maximum_capacity_bytes: 129, maximum_release_bytes: 4096, maximum_depth: 2 },
            cancellation_id: format!("cancel-{inference_schema}"),
            previous_state: None,
            requested_cache_mode: WireArtifactInferenceCacheMode::Cold,
            canonical_payload: vec![2],
            dependencies: vec![("s.dependency".into(), vec![3])],
        }
    }

    /// 🪆️ LAW (design §20.15, readers compose on read): the guest's wire resource check admits an owned-child dependency key
    /// (`child:<slot>/<childId>`) beside artifact identities and refuses a malformed one.
    #[semio_framework_async_macros::async_test]
    async fn owned_child_dependency_keys_pass_the_wire_resource_check() {
        let mut admitted = request("s.test.child").await;
        admitted.budgets.work_units = 3;
        admitted.dependencies.push((inference_child_dependency("content", "flow-content-1"), vec![4]));
        assert!(validate_wire_request_resources(&admitted).is_ok());
        let mut refused = request("s.test.child").await;
        refused.dependencies = vec![("child:content/".into(), vec![4])];
        assert_eq!(validate_wire_request_resources(&refused).unwrap_err().code, "artifact-inference.dependencies");
    }

    #[semio_framework_async_macros::async_test]
    async fn request_rejects_unknown_wire_version_before_registry_lookup() {
        let request = WireArtifactInferenceRequest {
            wire_version: 1,
            owner: "test".into(),
            artifact_kind: "test".into(),
            artifact_schema: "test".into(),
            artifact_schema_version: 1,
            inference_schema: "test.inference".into(),
            inference_schema_version: 1,
            algorithm_version: 1,
            policy_version: 1,
            revision: 3,
            generation: 4,
            source_dialect: "s.stdio.test.standard.v1.dialect.canonical".into(),
            policy: Vec::new(),
            budgets: WireArtifactInferenceBudget { allocation_bytes: 1, work_units: 1, recursion_depth: 1 },
            retained: semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 7, maximum_copy_bytes: 3, maximum_capacity_bytes: 129, maximum_release_bytes: 4096, maximum_depth: 2 },
            cancellation_id: "test-cancel".into(),
            previous_state: None,
            requested_cache_mode: WireArtifactInferenceCacheMode::Cold,
            canonical_payload: Vec::new(),
            dependencies: Vec::new(),
        };
        let mut sequence=0;let mut recipient=Default::default();let mut cx=original_context(&mut sequence,&mut recipient);
        let error = wire_artifact_infer_cold(&frame(&request),71,3,&mut cx).await.unwrap_err();
        assert_eq!(error.code, "artifact-inference.wire-version");
    }

    #[semio_framework_async_macros::async_test]
    async fn wire_execution_preserves_every_echoed_request_fact() {
        let mut registry = ArtifactInferenceServiceRegistry::new();
        registry.register(ArtifactInferenceService::new(metadata("s.test.inference.echo").await, echo,completed_child_demands)).unwrap();
        let request = request("s.test.inference.echo").await;
        let mut sequence=0;let mut recipient=Default::default();let mut cx=original_context(&mut sequence,&mut recipient);
        let bytes = wire_artifact_infer_from_cold(&registry, &frame(&request),71,3,&mut cx).unwrap();
        let result = unframe(&bytes);
        assert_eq!(result.policy, request.policy);
        assert_eq!(result.budgets, request.budgets);
        assert_eq!(result.retained, request.retained);
        assert_eq!(result.previous_state, request.previous_state);
        assert_eq!(result.requested_cache_mode, request.requested_cache_mode);
        assert_eq!(result.dependencies.iter().map(|(name, _)| name).collect::<Vec<_>>(), request.dependencies.iter().map(|(name, _)| name).collect::<Vec<_>>());
        assert_eq!(result.actual_cache_mode, WireArtifactInferenceCacheMode::Cold);
    }

    fn physical_receipt(request:&ArtifactInferenceExecutionRequest<'_>, cx:&mut semio_plugin_decl_registry::ArtifactInferenceStepContext<'_>)->Result<ArtifactInferenceExecutionStep,ArtifactInferenceExecutionError>{
        let mut execution=echo(request,cx)?;
        execution.retained_progress=RetainedCloneProgress{copied_items:7,copied_bytes:23,retained_capacity_bytes:0,released_bytes:65536};
        execution.execution.as_mut().unwrap().retirement_progress=execution.retained_progress;
        Ok(execution)
    }

    #[semio_framework_async_macros::async_test]
    async fn original_wire_dispatch_preserves_actual_cumulative_physical_receipt(){
        let mut registry=ArtifactInferenceServiceRegistry::new();
        registry.register(ArtifactInferenceService::new(metadata("s.test.inference.receipt").await,physical_receipt,completed_child_demands)).unwrap();
        let request=request("s.test.inference.receipt").await;
        let mut sequence=0;let mut recipient=Default::default();let mut cx=original_context(&mut sequence,&mut recipient);
        let bytes=wire_artifact_infer_from_cold(&registry,&frame(&request),71,3,&mut cx).unwrap();
        let oracle:serde_json::Value=serde_json::from_slice(semio_framework::split_inference_frame(&bytes).unwrap().0).unwrap();
        assert_eq!(oracle["retirementProgress"],serde_json::json!({"copiedItems":7,"copiedBytes":23,"retainedCapacityBytes":0,"releasedBytes":65536}));
        let result=unframe(&bytes);
        assert_eq!(result.retirement_progress,physical_receipt(&ArtifactInferenceExecutionRequest{operation:71,generation:3,cancelled:false,policy:&request.policy,budgets:&request.budgets,retained:request.retained,cancellation_id:&request.cancellation_id,previous_state:None,requested_cache_mode:request.requested_cache_mode.clone(),canonical_payload:&request.canonical_payload,dependencies:&request.dependencies},&mut cx).unwrap().retained_progress);
        assert_eq!(result.retained,request.retained);
    }

    #[semio_framework_async_macros::async_test]
    async fn wire_execution_observes_midflight_cancellation() {
        let mut registry = ArtifactInferenceServiceRegistry::new();
        registry.register(ArtifactInferenceService::new(metadata("s.test.inference.cancel").await, cancel,completed_child_demands)).unwrap();
        let request = request("s.test.inference.cancel");
        let mut sequence=0;let mut recipient=Default::default();let mut cx=original_context(&mut sequence,&mut recipient);
        let error = wire_artifact_infer_from_cold(&registry, &frame(&request.await),71,3,&mut cx).unwrap_err();
        assert_eq!(error.code, "artifact-inference.cancelled");
    }
    fn wallet_echo(request:&ArtifactInferenceExecutionRequest<'_>, cx:&mut semio_plugin_decl_registry::ArtifactInferenceStepContext<'_>)->Result<ArtifactInferenceExecutionStep,ArtifactInferenceExecutionError>{
        let expected:RetainedCloneGrant=semio_framework_pack_json::from_json_str(std::str::from_utf8(request.canonical_payload).unwrap(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(request.retained,expected);echo(request,cx)
    }

    #[semio_framework_async_macros::async_test]
    async fn original_wire_dispatch_transports_the_exact_incoming_retained_wallet(){
        let fixture:serde_json::Value=serde_json::from_str(semio_framework_value::retained_clone::RETAINED_CLONE_GRANT_SCHEMA).unwrap();assert_eq!(fixture["required"].as_array().unwrap().len(),5);
        let rows=[RetainedCloneGrant::default(),RetainedCloneGrant{maximum_items:7,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2},RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:37,maximum_release_bytes:65536,maximum_depth:9},RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:23,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0}];
        let mut registry=ArtifactInferenceServiceRegistry::new();registry.register(ArtifactInferenceService::new(metadata("s.test.inference.wallet").await,wallet_echo,completed_child_demands)).unwrap();
        for wallet in rows{let mut request=request("s.test.inference.wallet").await;request.retained=wallet;request.canonical_payload=semio_framework_pack_json::to_json_string(&wallet).into_bytes();request.budgets.allocation_bytes=1024;
            let mut sequence=0;let mut recipient=Default::default();let mut cx=original_context(&mut sequence,&mut recipient);
            let bytes=wire_artifact_infer_from_cold(&registry,&frame(&request),71,3,&mut cx).unwrap();
            let result=unframe(&bytes);assert_eq!(result.retained,wallet);assert_eq!(result.canonical_payload,Some(request.canonical_payload));
        }
    }

}

#[doc(hidden)]
pub fn completed_child_demands(_request:&ArtifactInferenceExecutionRequest<'_>,_copy:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(Default::default())}
