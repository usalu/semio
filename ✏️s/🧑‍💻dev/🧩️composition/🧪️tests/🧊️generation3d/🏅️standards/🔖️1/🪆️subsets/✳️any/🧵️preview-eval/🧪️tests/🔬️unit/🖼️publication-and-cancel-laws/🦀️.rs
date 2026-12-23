//! 🖼️ Preview publication, tessellation detail and cancel-reply laws of the preview evaluation: the public-API half of the former in-crate unit file.
use super::*;
use semio_framework_test_fixtures::repo_text;
use semio_framework_tool_run::TOOL_RUN_START_ACTION_ID;

/// 🎟️ The grant every window-tick transition of a direct session law runs under: no axis the preview owner needs is short.
fn tick_grant() -> semio_framework_value::RetainedCloneGrant {
    semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4_096 }
}

#[test]
fn geometry_inference_dependencies_include_sources_and_wiring_without_presentation() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📐️geometry-dependencies.json")).unwrap();
    let mut snapshot = semio_framework_artifact_flow_flow::FlowHostSnapshot::default();
    let original = geometry_dependency_json(&snapshot, fixture["neuronId"].as_str().unwrap());
    assert_eq!(serde_json::from_str::<serde_json::Value>(&original).unwrap(), fixture["expected"]);
    snapshot.camera.x = 17.0;
    snapshot.widgets.reverse();
    snapshot.synapses.reverse();
    assert_eq!(original, geometry_dependency_json(&snapshot, "add"));
    if let semio_framework_artifact_flow_flow::Widget::InputSlider { value, .. } = snapshot.widgets.iter_mut().find(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == "slider").unwrap() { *value = 7.0; }
    assert_ne!(original, geometry_dependency_json(&snapshot, "add"));
    snapshot.retire_cold();
}

#[test]
fn bounded_cancel_replies_poll_the_same_capability_without_rearming_evaluation() {
    use semio_framework_value::DslValue;
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🛑️preview-cancel.json")).unwrap();
    for row in fixture["boundedCancelReplies"].as_array().unwrap() {
        let original_input = DslValue::object([("extensionId".into(), DslValue::String("geometry".into()))]);
        let payload = FlowTessellateCancelResolve { window_id: "preview".into(), window_kind_id: "world3d".into(), output: DslValue::Object(["ok","pending"].iter().filter_map(|key| row["reply"][*key].as_bool().map(|flag| ((*key).to_string(), DslValue::Bool(flag)))).collect()), fault: None, ok: row["ok"].as_bool().unwrap(), original_input: Some(original_input), input_valid: true };
        let invocations = resolve_tessellate_cancel_for(&payload, ["geometry"].into_iter());
        assert_eq!(!invocations.is_empty(), row["poll"].as_bool().unwrap());
        for invocation in invocations { assert_eq!(invocation.capability, "evaluateCancel"); assert_eq!(invocation.response_action.as_deref(), Some("flowTessellateCancelResolve")); let request: serde_json::Value = serde_json::from_str(&invocation.request_json).unwrap(); assert_eq!(request["windowId"], "preview"); }
    }
}

#[test]
fn release_cancels_each_parked_contributed_extension_and_retries_its_own_actor() {
    use semio_framework_value::DslValue;
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🛑️preview-cancel.json")).unwrap();
    let address = |invocation: &semio_plugin::ExtensionInvocation| {
        let request: serde_json::Value = serde_json::from_str(&invocation.request_json).unwrap();
        assert_eq!(request, serde_json::json!({"windowId":"w","windowKindId":"world3d","extensionId":invocation.extension_id}));
        assert_eq!(invocation.response_action.as_deref(), Some("flowTessellateCancelResolve"));
        serde_json::json!([invocation.extension_id, invocation.capability])
    };
    for row in fixture["extensionRelease"].as_array().unwrap() {
        let payload = FlowEvalRelease {
            window_id: "w".into(),
            window_kind_id: "world3d".into(),
            brep_evaluation_parked: row["brepEvaluationParked"].as_bool().unwrap(),
            brep_tessellation_parked: row["brepTessellationParked"].as_bool().unwrap(),
            math_parked: row["mathParked"].as_bool().unwrap(),
        };
        let (brep, math) = (row["brep"].as_str(), row["math"].as_str());
        let invocations = release_invocations_for(&payload, brep, math);
        assert_eq!(serde_json::Value::Array(invocations.iter().map(address).collect()), row["invocations"], "{}", row["id"]);
        let original_input = row["pendingActor"].as_str().map(|actor| DslValue::object([("extensionId".into(), DslValue::String(actor.into()))]));
        let reply = FlowTessellateCancelResolve { window_id: "w".into(), window_kind_id: "world3d".into(), output: DslValue::object([("ok".into(), DslValue::Bool(true)), ("pending".into(), DslValue::Bool(true))]), fault: None, ok: true, original_input, input_valid: true };
        let retry = resolve_tessellate_cancel_for(&reply, [brep, math].into_iter().flatten());
        assert!(retry.len() <= 1);
        assert_eq!(retry.first().map(address).unwrap_or_default(), row["retry"], "{}", row["id"]);
    }
}

#[test]
fn inspector_evaluation_wire_uses_actual_neuron_identity_and_context_authority(){
 let law=fixture();let row=&law["evaluationWire"];for resume in [false,true]{let pending=semio_framework_artifact_flow_flow::neural::PendingExtensionEval{neuron_id:text(&row["neuronId"]).into(),extension_id:text(&row["extensionId"]).into(),operator_id:text(&row["operatorId"]).into(),input_json:text(&row["inputJson"]).into(),node_hash:row["nodeHash"].as_u64().unwrap()};let invocation=evaluate_invocation(pending,resume,text(&row["dependencyJson"]).into(),text(&row["windowId"]),text(&row["windowKindId"]));let actual:serde_json::Value=serde_json::from_str(&invocation.request_json).unwrap();let expected=serde_json::json!({"neuronId":row["neuronId"],"operatorId":row["operatorId"],"inputJson":if resume{""}else{text(&row["inputJson"])},"dependencyJson":if resume{""}else{text(&row["dependencyJson"])},"operatorVersion":format!("registry:{};geometry:1;policy:1",semio_os_flow::flow_extension_registry_generation()),"nodeHash":row["nodeHash"],"resume":resume,"roundUnits":4096,"windowId":row["windowId"],"windowKindId":row["windowKindId"],"extensionId":row["extensionId"]});assert_eq!(actual,expected);assert_eq!(actual.as_object().unwrap().len(),row["requiredKeys"].as_array().unwrap().len());for field in row["authorityFieldsAbsent"].as_array().unwrap(){assert!(actual.get(field.as_str().unwrap()).is_none());}assert_eq!(invocation.extension_id,row["extensionId"]);assert_eq!(invocation.capability,"evaluate");assert_eq!(invocation.response_action.as_deref(),Some("flowEvalResolve"));drop(invocation);}
}

#[test]
fn inspector_close_original_context_reports_one_debit_and_whole_paired_failure(){
 use semio_framework_job::{OperationId,Generation,OriginalJobFixtureCaller};use semio_framework_value::{ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
 let law=fixture();let row=&law["originalCloseReceipt"];let source=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:16};let mut caller=OriginalJobFixtureCaller::admit(OperationId(row["operation"].as_u64().unwrap()),Generation(row["generation"].as_u64().unwrap()),source,||Some(1),u64::MAX,64);for failed in [false,true]{let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:row["copy"].as_u64().unwrap()as usize,maximum_depth:1,..Default::default()};let progress=RetainedCloneProgress{copied_items:row["progressItems"].as_u64().unwrap()as usize,copied_bytes:row[if failed{"overdrawCopy"}else{"copy"}].as_u64().unwrap()as usize,..Default::default()};let step=if failed{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original preview close semantic cause").with_retained_progress(progress))}else{Ok(semio_framework_value::RetainedCloneStep::Progress(progress))};let mut seen=RetainedCloneProgress::default();let result=caller.turn(grant,|cx|{let before=cx.retained_progress();let result=semio_framework_job::close_original_retained_step(cx,semio_framework_value::RetirementDemand{copy_bytes:grant.maximum_copy_bytes,depth:grant.maximum_depth,..Default::default()},|_|semio_framework_value::RetainedWorkOutcome{result:step,work:u128::from(row["spent"].as_u64().unwrap())});let after=cx.retained_progress();seen=RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes};result});assert_eq!(seen,progress);if failed{let failure=result.unwrap_err();assert_eq!(failure.primary_value().unwrap().kind,ValueRefusalKind::InvariantViolated);assert!(failure.receipt_refusal.is_some());assert_eq!(failure.primary.retained_progress(),progress);drop(failure);}else{assert_eq!(result.unwrap().progress(),progress);}}caller.retire(source);
}


#[test]
fn hovered_graph_connections_identify_their_preview_endpoints() {
    let law: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️flow/🧪️tests/🧫️fixtures/🔬️unit/🔣️.json")).unwrap();
    let host = semio_os_flow::FlowHost::parse_host_snapshot_json(&law["hostSnapshot"].to_string()).unwrap();
    for case in law["expected"]["hoverSources"].as_array().unwrap() {
        let hovered = std::collections::BTreeSet::from([case["target"].as_str().unwrap().to_owned()]);
        let endpoints = preview_wire_hover(&host, &PreviewGraphTargets::from_ids(&hovered));
        assert_eq!(serde_json::json!(endpoints.ports), case["ports"]);
        assert_eq!(serde_json::json!(endpoints.input_widgets), case["inputWidgets"]);
        assert_eq!(serde_json::json!(endpoints.output_widgets), case["outputWidgets"]);
    }
    host.retire_cold();
}

#[test]
fn wireframe_synthesizes_missing_triangle_edges() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/🪢️wireframe.json")).unwrap();
    let values = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    let indices = fixture["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
    let mesh = MeshData { positions: values("positions"), indices, paint_texture_base64: Some("surface".into()), ..Default::default() };
    let shaded = apply_show_mode_mesh(mesh.clone(), "shaded+edges");
    assert_eq!(shaded.edge_positions, values("edges"));
    assert_eq!(shaded.positions, values("positions"));
    assert!(shaded.paint_texture_base64.is_some());
    let projected_points = apply_show_mode_mesh(mesh.clone(), "points");
    assert_eq!(projected_points.positions, values("positions"));
    assert!(projected_points.paint_texture_base64.is_none());
    let result = apply_show_mode_mesh(mesh, "wireframe");
    assert_eq!(result.edge_positions, values("edges"));
    assert!(result.paint_texture_base64.is_none());
    assert!(mesh_has_preview_geometry(&result));
    let points = apply_show_mode_mesh(MeshData { edge_positions: values("edges"), ..Default::default() }, "points");
    use semio_framework_value::{DslValue,FromValue,ToValue};
    let refs: std::collections::BTreeMap<String,Vec<String>> = serde_json::from_value(fixture["componentRefs"].clone()).unwrap();
    let component_mesh = MeshData{
        positions:values("positions"),indices:vec![0,1,2,0,2,3],edge_positions:values("edges"),
        face_ids:vec![0;2],edge_ids:vec![0;5],vertex_ids:vec![0;4],
        component_references:FromValue::from_value(DslValue::Object(refs.into_iter().map(|(name,labels)|(name,labels.to_value())).collect())).unwrap(),
        ..Default::default()
    };
    for (mode,domain) in [("wireframe","edge"),("points","vertex")] {
        let shown=apply_show_mode_mesh(component_mesh.clone(),mode);
        assert_eq!(shown.component_references.len(),1);
        assert!(shown.component_references.get(domain).is_some());
        assert!(shown.face_ids.is_empty());
        assert_eq!(shown.edge_ids.is_empty(),mode=="points");
        assert_eq!(shown.vertex_ids.is_empty(),mode=="wireframe");
    }
    assert_eq!(points.positions, values("edges"));
    assert!(mesh_has_preview_geometry(&points));
    let point = &fixture["point"];
    let positions: Vec<f32> = serde_json::from_value(point["positions"].clone()).unwrap();
    let vertex_ids: Vec<u32> = serde_json::from_value(point["vertexIds"].clone()).unwrap();
    let labels: Vec<String> = serde_json::from_value(point["componentRefs"]["vertex"].clone()).unwrap();
    let references = FromValue::from_value(DslValue::Object([("vertex".into(), labels.to_value())].into_iter().collect())).unwrap();
    let isolated = apply_show_mode_mesh(MeshData {
        positions: positions.clone(), vertex_ids: vertex_ids.clone(), component_references: references, ..Default::default()
    }, "wireframe");
    assert!(mesh_has_preview_geometry(&isolated));
    assert_eq!(isolated.positions, positions);
    assert_eq!(isolated.vertex_ids, vertex_ids);
    assert_eq!(isolated.component_references.get("vertex").map(Vec::as_slice), Some(labels.as_slice()));
}


#[test]
fn nested_outputs_and_sink_inputs_keep_their_channel_address() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/channels.json")).unwrap();
    let evaluation = semio_framework_pack_json::parse(&fixture["evaluation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (widget, expected) in fixture["expected"].as_object().unwrap() {
        let actual: Vec<_> = preview_channel_items_for_widget(&evaluation, widget).into_iter().map(|item| {
            let kind = match item.inline { Some(PreviewInlineGeometry::Vector { .. }) => "vector", _ => &item.handle };
            serde_json::json!([item.channel, item.index, kind])
        }).collect();
        assert_eq!(serde_json::json!(actual), *expected, "{widget}");
    }
}

#[test]
fn spatial_vector_arrows_have_a_visible_tip_for_every_axis() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/channels.json")).unwrap();
    for row in fixture["arrows"].as_array().unwrap() {
        let direction: [f64; 3] = serde_json::from_value(row["direction"].clone()).unwrap();
        let [x, y, z] = direction;
        let mesh = vector_marker_mesh(x, y, z);
        let length = row["length"].as_f64().unwrap();
        if length == 0.0 {
            assert_eq!(mesh.positions, vec![0.0; 3]);
            assert_eq!(mesh.edge_positions.len(), 18);
            continue;
        }
        let edges = &mesh.edge_positions;
        assert_eq!(edges.len(), 30);
        assert_eq!(&edges[3..6], &direction.map(|v| v as f32));
        for fin in edges[6..].chunks_exact(6) {
            assert_eq!(&fin[..3], &edges[3..6]);
            let axial = (0..3).map(|i| fin[i + 3] as f64 * direction[i] / length).sum::<f64>();
            assert!((axial / length - 0.8).abs() < 1e-5);
        }
    }
}

#[test]
fn scalar_readout_rows_preserve_graph_targets() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/🔢️value-readout.json")).unwrap();
    let text = fixture["eval"].to_string();
    let evaluation = PreviewEvaluation::from_json(&text);
    let rows = preview_value_rows(&evaluation);
    let expected: Vec<(String, String)> = serde_json::from_value(fixture["rows"].clone()).unwrap();
    assert_eq!(rows.into_iter().map(|row| (row.id.clone(), row.summary())).collect::<Vec<_>>(), expected);
}


#[test]
fn preview_mesh_publication_requires_its_exact_session_and_resolved_source() {
    use semio_framework_pack_json::{JsonMemberPolicy, parse};
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/preview-mesh-cache.json")).unwrap();
    let source = fixture["evaluation"].to_string();
    let fallback = source.replace("solid-work", "solid-fallback");
    let pack = |xyz: &serde_json::Value| semio_os_flow::FlowPreviewMesh {
        tolerance: 0.05,
        mesh: MeshData { positions: serde_json::from_value(xyz.clone()).unwrap(), ..Default::default() },
    };
    let mut sessions: BTreeMap<_, _> = fixture["sessions"].as_object().unwrap().iter().map(|(id, recipe)| {
        let mut session = FlowEvalSession::new();
        for (handle, xyz) in recipe["meshes"].as_object().unwrap() {
            session.preview_mesh_by_handle.insert(handle.clone(), pack(xyz));
        }
        (id.clone(), session)
    }).collect();
    assert_ne!(sessions["first"].preview_mesh_cache_identity(), sessions["second"].preview_mesh_cache_identity());
    assert_eq!(sessions["first"].preview_mesh_epoch(), sessions["second"].preview_mesh_epoch());
    reset_preview_mesh_table();
    let mut prior = None;
    for step in fixture["steps"].as_array().unwrap() {
        let session = sessions.get_mut(step["session"].as_str().unwrap()).unwrap();
        if step.get("replace").is_some() {
            session.preview_mesh_by_handle.insert("solid-work".into(), pack(&step["replace"]));
        }
        if step["fallback"].as_bool() == Some(true) {
            session.preview_mesh_by_handle.remove(&"solid-work".to_owned());
            session.converged_eval_json = fallback.clone();
        }
        let visible = if step["hidden"].as_bool() == Some(true) { vec![] } else { vec!["shape".into()] };
        let source_policy = if step["current"].as_bool() == Some(true) { PreviewEvaluationSource::Current } else { PreviewEvaluationSource::WithFallback };
        let evaluation = PreviewEvaluation::from_source(&source, source_policy);
        let mode = step["mode"].as_str().unwrap_or("solid");
        let tolerance = step["detail"].as_f64().unwrap_or(0.05);
        let table = preview_mesh_table(&evaluation, &visible, Some(session), mode, tolerance).unwrap();
        let meshes = parse(&table.meshes_json, JsonMemberPolicy::Reject).unwrap();
        let position = meshes[0]["data"]["positions"][0].as_f64();
        assert_eq!(position, step["position"].as_f64(), "{step}");
        let conversions = step["conversions"].as_u64().unwrap();
        if position.is_some() {
            if let Some((count, previous)) = &prior {
                assert_eq!(std::rc::Rc::ptr_eq(previous, &table), *count == conversions, "{step}");
            }
        }
        prior = Some((conversions, table));
    }
    reset_preview_mesh_table();
    for (_, session) in sessions { session.retire_cold(); }
}

#[test]
fn preview_mesh_sources_stay_channel_local_until_the_live_pack_arrives() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/🧭️mesh-provenance.json")).unwrap();
    let live = fixture["live"].as_str().unwrap();
    let previous = fixture["previous"].as_object().unwrap().iter().map(|(channel, handle)|
        (channel.clone(), serde_json::json!({"$schema":"geometry","handle":handle,"kind":"solid"}))).collect::<serde_json::Map<_, _>>();
    let previous = serde_json::json!({"widget":{"out":previous}});
    for row in fixture["cases"].as_array().unwrap() {
        let mut session = FlowEvalSession::new();
        if row["advanced"].as_bool() == Some(true) {
            session.previous_converged_eval_json = previous.to_string();
            session.converged_eval_json = serde_json::json!({"widget":{"out":{
                "a":{"$schema":"geometry","handle":live,"kind":"solid"},"b":{"$schema":"geometry","handle":live,"kind":"solid"}
            }}}).to_string();
        } else {
            session.converged_eval_json = previous.to_string();
        }
        for handle in row["available"].as_array().unwrap() {
            let handle = handle.as_str().unwrap();
            let x = fixture["packs"][handle].as_f64().unwrap() as f32;
            let mesh = MeshData { positions: vec![x,0.0,0.0,x,1.0,0.0,x,0.0,1.0], indices: vec![0,1,2], ..Default::default() };
            session.preview_mesh_by_handle.insert(handle.to_owned(), semio_os_flow::FlowPreviewMesh { tolerance: 0.05, mesh });
        }
        if row["diagnosed"].as_bool().unwrap() {
            session.preview_diagnostics_by_handle.insert(live.to_owned(), "[]".to_owned());
        }
        let channel = row["channel"].as_str().unwrap();
        let current = serde_json::json!({"widget":{"out":{(channel):{"$schema":"geometry","handle":live,"kind":"solid"}}}}).to_string();
        let evaluation = PreviewEvaluation::from_source(&current, PreviewEvaluationSource::Current);
        let items = preview_channel_items_for_widget(evaluation.geometry().unwrap(), "widget");
        let current_lookup = evaluation.mesh_lookup(&session);
        assert_eq!(current_lookup.resolve("widget", &items[0]).as_ref().map(|(handle, _)| handle.as_ref()),
            row["component"].as_bool().unwrap().then_some(live));
        let lookup = PreviewMeshLookup::new(&session);
        let resolved = lookup.resolve("widget", &items[0]);
        assert_eq!(resolved.as_ref().map(|(handle, _)| handle.as_ref()), row["expected"].as_str());
        assert_eq!(resolved.as_ref().map(|(_, mesh)| f64::from(mesh.positions[0])), row["position"].as_f64());
        assert_eq!(resolved.as_ref().is_some_and(|(handle, _)| handle.as_ref() == live), row["component"].as_bool().unwrap());
        session.retire_cold();
    }
}

#[test]
fn pending_preview_uses_the_same_nested_value_path_as_its_previous_mesh() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/preview-value-paths.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut session = FlowEvalSession::new();
        let previous_side = row["previousSide"].as_str().unwrap_or("out");
        let current_side = row["currentSide"].as_str().unwrap_or("out");
        let mut previous_json = serde_json::json!({"widget":{(previous_side):{"body":row["previous"].clone()}}});
        let previous = semio_framework_pack_json::parse(&previous_json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        if let Some(peer) = row.get("previousPeer") {
            let peer_side = if previous_side == "in" { "out" } else { "in" };
            previous_json["widget"][peer_side] = serde_json::json!({"body": peer});
        }
        session.converged_eval_json = previous_json.to_string();
        for item in preview_channel_items_for_widget(&previous, "widget") {
            session.preview_mesh_by_handle.insert(item.handle, semio_os_flow::FlowPreviewMesh {
                tolerance: 0.05,
                mesh: MeshData { positions: vec![0.0, 0.0, 0.0], ..Default::default() },
            });
        }
        let current = serde_json::json!({"widget":{(current_side):{"body":row["current"].clone()}}}).to_string();
        let current = semio_framework_pack_json::parse(&current, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let items = preview_channel_items_for_widget(&current, "widget");
        assert_eq!(items.len(), row["expected"].as_object().unwrap().len());
        let lookup = PreviewMeshLookup::new(&session);
        for item in &items {
            let expected = row["expected"].get(item.handle.as_str()).unwrap_or_else(|| panic!("{}: unexpected {}", row["name"], item.handle));
            let found = lookup.resolve("widget", item).map(|(handle, _)| handle);
            assert_eq!(found.as_deref(), expected.as_str(), "{}: {}", row["name"], item.handle);
        }
        session.retire_cold();
    }
}

#[test]
fn inline_preview_mesh_bodies_keep_their_evaluated_text() {
    let fixture: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/preview-value-paths.json")).unwrap();
    let source = serde_json::json!({"widget":{"out":{"body":fixture["inlineMesh"].clone()}}}).to_string();
    let eval = semio_framework_pack_json::parse(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let items = preview_channel_items_for_widget(&eval, "widget");
    let item = &items[0];
    let Some(PreviewInlineGeometry::Mesh { preview, data }) = item.inline.as_ref() else { panic!("inline mesh was not projected"); };
    let value = eval.get("widget").unwrap().get("out").unwrap().get("body").unwrap();
    assert!(std::ptr::eq(*preview, value.get("preview").unwrap().as_str().unwrap()));
    assert!(std::ptr::eq(*data, value.get("data").unwrap().as_str().unwrap()));
}

#[test]
fn stale_preview_detail_closes_the_reply_and_preserves_the_active_request() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{DslValue, ToValue};
    let law: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/🎚️preview-detail-ownership.json")).unwrap();
    let handle = law["handle"].as_str().unwrap();
    let tolerance = law["tolerance"].as_f64().unwrap();
    let resident_tolerance = law["cacheTolerance"].as_f64().unwrap();
    let new_tolerance = law["replacementTolerance"].as_f64().unwrap();
    let node_hash = law["staleHash"].as_u64().unwrap();
    let live_hash = law["liveHash"].as_u64().unwrap();
    let mut session = FlowEvalSession::new();
    let resident = MeshData { positions: vec![2.0, 0.0, 0.0], ..Default::default() };
    session.preview_mesh_by_handle.insert(handle.into(), semio_os_flow::FlowPreviewMesh { tolerance: resident_tolerance, mesh: resident });
    assert!(session.note_pending_tessellate(live_hash, handle.into(), new_tolerance));

    let mut payload = FlowTessellateResolve {
        window_id: "preview".into(), window_kind_id: "procedural-preview".into(),
        node_hash, handle: handle.into(), tolerance, fault: None, original_input: None, input_valid: true,
        output: DslValue::object([
            ("done".into(), DslValue::Bool(true)),
            ("cancellable".into(), DslValue::Bool(false)),
            ("phase".into(), DslValue::String("complete".into())),
            ("unitsDone".into(), DslValue::uint(1)),
            ("unitsTotal".into(), DslValue::uint(1)),
            ("windowId".into(), DslValue::String("preview".into())),
            ("windowKindId".into(), DslValue::String("procedural-preview".into())),
            ("nodeHash".into(), DslValue::uint(node_hash)),
            ("handle".into(), DslValue::String(handle.into())),
            ("tolerance".into(), DslValue::float(tolerance)),
            ("mesh".into(), MeshData { positions: vec![1.0, 0.0, 0.0], ..Default::default() }.to_value()),
        ]),
    };
    let stock = tick_grant();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, ..stock };
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(law["caller"]["operation"].as_u64().unwrap()), Generation(law["caller"]["generation"].as_u64().unwrap()),
        stock, || Some(1), u64::MAX, 4096,
    );
    let mut receiver = PreviewTessellateReceive::new();
    assert!(caller.turn(grant, |cx| receiver.receive(&mut payload, cx)).unwrap());
    for _ in 0..4096 {
        if caller.turn(grant, |cx| receiver.step(&payload, &mut session, cx)).unwrap() { break; }
    }
    assert!(receiver.is_folded() && receiver.terminal_is_empty());
    let expected: Vec<u64> = serde_json::from_value(law["remainingPending"].clone()).unwrap();
    assert_eq!(session.pending_tessellate_by_hash.keys().copied().collect::<Vec<_>>(), expected);
    let mesh = session.preview_mesh_for_tolerance(handle, resident_tolerance).unwrap();
    assert_eq!(mesh.positions, [2.0, 0.0, 0.0]);
    let host = semio_framework_artifact_flow_flow::FlowHostSnapshot::default();
    assert!(preview_mesh_retention_handles(&semio_framework_pack_json::Value::Null, &host, &session).contains(handle));
    session.retire_cold();
    caller.retire(stock);
}

#[test]
fn preview_tessellation_fault_settles_its_window_and_blocks_only_that_detail() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::DslValue;
    let law: serde_json::Value = serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🧫️fixtures/🎚️preview-detail-ownership.json")).unwrap();
    let row = &law["fault"];
    let handle = law["handle"].as_str().unwrap();
    let window = row["window"].as_str().unwrap();
    let tolerance = row["tolerance"].as_f64().unwrap();
    let node_hash = semio_os_flow::preview_tessellate_node_hash(handle, tolerance.to_bits());
    let stock = tick_grant();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, ..stock };
    let mut session = FlowEvalSession::new();
    session.arm_window_tick(window, stock).unwrap();
    session.begin_window_tick(window, stock).unwrap();
    session.note_window_tick_outcome(window, true, stock).unwrap();
    session.note_window_extensions_in_flight(window, 1, stock).unwrap();
    session.note_preview_tessellate_tolerance(tolerance);
    assert!(session.note_pending_tessellate(node_hash, handle.into(), tolerance));
    let mut payload = FlowTessellateResolve {
        window_id: window.into(), window_kind_id: "procedural-preview".into(),
        node_hash, handle: handle.into(), tolerance, output: DslValue::Null, input_valid: true,
        fault: Some(DslValue::object([("message".into(), DslValue::String("surface failure".into()))])),
        original_input: None,
    };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(709), Generation(2), stock, || Some(1), u64::MAX, 4096);
    let mut receiver = PreviewTessellateReceive::new();
    assert!(caller.turn(grant, |cx| receiver.receive(&mut payload, cx)).unwrap());
    for _ in 0..4096 {
        if caller.turn(grant, |cx| receiver.step(&payload, &mut session, cx)).unwrap() { break; }
    }
    assert!(receiver.is_folded() && receiver.terminal_is_empty());
    assert_eq!(session.window_extensions_in_flight(window), 0);
    assert_eq!(session.preview_tessellate_status().phase, semio_os_flow::PreviewTessellatePhase::Failed);
    assert_eq!(u64::from(session.preview_tessellate_status().diagnostics), row["diagnostics"].as_u64().unwrap());
    assert!(!session.note_pending_tessellate(node_hash, handle.into(), tolerance));
    let next = row["nextTolerance"].as_f64().unwrap();
    session.note_preview_tessellate_tolerance(next);
    assert_eq!(session.preview_tessellate_status().diagnostics, 0);
    assert!(session.note_pending_tessellate(semio_os_flow::preview_tessellate_node_hash(handle, next.to_bits()), handle.into(), next));
    session.retire_cold();
    caller.retire(stock);
}

static ON_DEMAND_RUN_EFFECTS_FIXTURE_JSON: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧭️on-demand-run-effects.json"));

/// ⚖️ LAW: a preview parked on an unregistered node-kind namespace owes the host exactly one typed activation request per registry generation, stays parked (no run, no fault) while it waits, and resumes by itself once the registry serves the kind. The ladder is the language-agnostic corpus the kernel's `nodeKindRequests` test reads too (`🧭️node-kind-trigger`), and the registry is the real process-wide one, so registration is observed through the same generation the host's `setContributions` push moves.
#[test]
fn a_parked_preview_asks_once_per_generation_and_resumes_after_registration() {
    let _serialized = crate::test_serial::lock();
    let fixture: serde_json::Value = serde_json::from_str(*ON_DEMAND_RUN_EFFECTS_FIXTURE_JSON).expect("the on-demand run effects fixture parses");
    assert_eq!(fixture["format"], "semio.generation3d.on-demand-run-effects");
    assert_eq!(text(&fixture["topic"]), semio_os_flow::ON_DEMAND_REQUEST_TOPIC);
    let window = (text(&fixture["window"]["id"]), "procedural-view-preview");
    let extension = &fixture["extension"];
    let manifest = extension["manifest"].to_string();
    let graph = semio_framework_artifact_flow_flow::FlowHostSnapshot {
        schema: "flow.host_snapshot".into(),
        widgets: vec![semio_framework_artifact_flow_flow::Widget::Neuron { id: text(&fixture["node"]["id"]).into(), neuron_kind: text(&fixture["node"]["kind"]).into(), params: semio_os_flow::neural::Dictionary::new(), input_ports: Vec::new(), output_ports: Vec::new(), preview: false }],
        synapses: Vec::new(),
        ..Default::default()
    };
    let mut session = FlowEvalSession::new();
    session.begin_window_tick(window.0, tick_grant()).expect("the window ticked once");
    session.note_window_tick_outcome(window.0, true, tick_grant()).expect("the tick parked on its unserved kind");
    let mut link = PreviewEvalRunLink::default();
    let _ = semio_os_flow::uninstall_flow_extension(text(&extension["id"]));
    for row in fixture["ladder"].as_array().unwrap() {
        let id = text(&row["id"]);
        match text(&row["step"]) {
            "install" => semio_os_flow::install_flow_extension_manifest(text(&extension["pluginId"]), &manifest).expect("the extension registers"),
            "uninstall" => semio_os_flow::uninstall_flow_extension(text(&extension["id"])).expect("the extension withdraws"),
            _ => {}
        }
        let unserved = semio_os_flow::unserved_flow_operator_kinds(&graph, &semio_os_flow::flow_operator_registry());
        let servable = unserved.is_empty();
        let mut effects = preview_eval_run_effects(&mut session, &mut link, &[window], None, servable, PreviewEvalDocumentStamp::default());
        let requests: Vec<serde_json::Value> = on_demand_run_effects(&mut link, unserved).into_iter().map(|effect| match effect {
            Effect::PublishEvent { topic, payload } => {
                assert_eq!(topic, semio_os_flow::ON_DEMAND_REQUEST_TOPIC, "{id}");
                serde_json::from_slice(&payload).expect("the request is UTF-8 JSON")
            }
            other => panic!("{id}: an activation request is a published event, found {other:?}"),
        }).collect();
        let actions: Vec<&str> = effects.drain(..).map(|effect| match effect {
            Effect::DispatchAction { action, .. } if action == TOOL_RUN_START_ACTION_ID => "start",
            other => panic!("{id}: the run owes only its start, found {other:?}"),
        }).collect();
        println!("[STATS] onDemandRunEffects {id}: requests={requests:?} actions={actions:?}");
        assert_eq!(requests, row["expectedRequests"].as_array().unwrap().clone(), "{id}: requests");
        assert_eq!(actions, row["expectedRunActions"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{id}: run actions");
    }
    let _ = semio_os_flow::uninstall_flow_extension(text(&extension["id"]));
    graph.retire_cold();
    session.retire_cold();
}
