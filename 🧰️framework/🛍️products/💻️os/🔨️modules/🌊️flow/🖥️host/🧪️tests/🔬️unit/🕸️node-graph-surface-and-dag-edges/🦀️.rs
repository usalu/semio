/// 🕸️ Node graph surface and DAG edges: the fixed admission surface bound, the contributed extension manifest, the synapse to DAG edge and port laws, the slider ghost and the widget catalogue payload.

/// 🛍️ The operator catalogue is APP-STATIC — it leaves the per-scene extras entirely and rides
/// `FlowAppCatalogue` on the reserved `framework.section.catalogue` surface instead
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.1).

/// 🛡️ THE surface bound law. A node-graph surface is admitted against `ui_contract::UI_FIXED_BYTES`
/// (32 KiB, a preallocated per-surface capacity), and before this ticket every flow-backed window
/// embedded the whole registered operator catalogue in its scene: with the real `brep`/`math` sets
/// installed that surface measured 111 031 B and the window could not render at all
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.1). The catalogue is app-static, so it moved to the
/// reserved `framework.section.catalogue` retained surface — and the scene now names operators by kind
/// id only. This law installs FIVE HUNDRED operators, an order of magnitude past the real sets, and
/// asserts the surface is unmoved by them.
#[test]
fn a_node_graph_surface_stays_under_the_fixed_admission_with_five_hundred_operators() {
    let _serialized = semio_os_flow_operators::registry::lock_flow_extension_registry_for_test();
    const OPERATORS: usize = 500;
    let operators = (0..OPERATORS)
        .map(|index| format!(r#"{{"id":"bulk.op{index}","extension":"bulk","name":"Bulk Operator {index}","abbreviation":"B{index}","icon":"box","summary":"Bulk catalogue operator {index} with a deliberately verbose summary line","inputs":[],"outputs":[]}}"#))
        .collect::<Vec<_>>()
        .join(",");
    let manifest = format!(r#"{{"schema":"flow.extension","id":"bulk","name":"Bulk","version":"0.0.1","activationEvents":[],"contributes":{{"schemas":[],"operators":[{operators}],"widgets":[],"commands":[],"settings":[]}}}}"#);
    install_flow_extension_manifest("bulk-plugin", &manifest).expect("bulk extension admission");

    let catalogue_bytes = flow_app_catalogue_json().len();
    let registered = flow_app_catalogue().operators.len();
    assert!(registered >= OPERATORS, "the registry must actually hold the bulk operators, holds {registered}");

    let fixture = FlowHostSnapshot::default();
    let extras = flow_backed_node_graph_extras(&fixture, FLOW_LOD_MODE_AUTOMATIC, 0.0, true, false, ui_styling::metrics::board::GRID_FACTOR_DEFAULT, None);
    let scene = semio_ui_declaration::ui::NodeGraphScene {
        editable: Some(true),
        capabilities_json: extras.capabilities_json,
        lod_json: extras.lod_json,
        host_snapshot_json: extras.host_snapshot_json,
        eval_json: extras.eval_json,
        status_json: extras.status_json,
        ..semio_ui_declaration::ui::NodeGraphScene::base(Vec::new(), Vec::new(), semio_os_kernel::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 })
    };
    let props = semio_ui_declaration::ui::encode_surface_doc(ui_contract::SurfaceKind::NodeGraph, &scene).expect("a node-graph surface must fit the fixed admission with 500 operators registered");
    let surface_bytes = props.doc.bytes.as_slice().len();
    println!("[STATS] node-graph surface with {registered} registered operators: surface={surface_bytes} B of {} B, app catalogue={catalogue_bytes} B", ui_contract::UI_FIXED_BYTES);
    assert!(surface_bytes < ui_contract::UI_FIXED_BYTES, "surface is {surface_bytes} B, over the {} B fixed admission", ui_contract::UI_FIXED_BYTES);
    assert!(catalogue_bytes > ui_contract::UI_FIXED_BYTES, "the catalogue must be the thing that would not have fit: {catalogue_bytes} B");

    fixture.retire_cold();
    uninstall_flow_extension("bulk").expect("bulk extension uninstall admission");
}

#[test]
fn contributed_extension_manifest_installs_catalogue_operator() {
    let _serialized = semio_os_flow_operators::registry::lock_flow_extension_registry_for_test();
    let manifest = r#"{"schema":"flow.extension","id":"stubext","name":"Stub","version":"0.0.1","activationEvents":[],"contributes":{"schemas":[],"operators":[{"id":"stubext.echo","extension":"stubext","name":"Echo","abbreviation":"Echo","icon":"emoji:📣️","summary":"Echo","inputs":[],"outputs":[]}],"widgets":[],"commands":[],"settings":[]}}"#;
    install_flow_extension_manifest("stub-plugin", manifest).expect("stub extension admission");
    assert!(flow_extension_registry().operator_info("stubext.echo").is_some());
    let sections = flow_catalogue_sections();
    assert!(sections.iter().any(|section| section.id == "stubext"));
    uninstall_flow_extension("stubext").expect("stub extension uninstall admission");
}

#[test]
fn flow_fixture_with_synapses_builds_dag_edges_and_ports() {
    let mut host = host_with_test_fixture();
    host.set_neuron_kind_infos_json(&test_kind_infos_json());
    host.replace_host_snapshot(<FlowHostSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(include_str!("../../../../🗿️artifacts/🌊️flow/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio")).expect("fixture"));
    assert!(!host.dag.graph.host_snapshot.edges.is_empty(), "synapses should become dag edges");
    let add = host.dag.graph.host_snapshot.nodes.iter().find(|node| node.id == "add").expect("add node");
    assert_eq!(add.inputs().len(), 2);
    assert_eq!(add.outputs().len(), 1);
    let mut scene = canvas::Scene::new();
    host.set_canvas_theme_dark(true);
    host.paint_scene(&mut scene, 1280, 800, 1.0);
    assert!(scene.path_count() > 8, "rich flow graph should paint edges and handles");
    host.retire_cold();

    let wired = FlowHost::from_host_snapshot(FlowHostSnapshot {
        schema: "flow.host_snapshot".into(),
        camera: CameraJson { x: 0.0, y: 0.0, zoom: 1.0 },
        widgets: vec![
            Widget::InputSlider { id: "height".into(), label: "Height".into(), value: 3.0, min: FLOW_SLIDER_MIN, max: FLOW_SLIDER_MAX, step: FLOW_SLIDER_STEP },
            Widget::OutputPreview { id: "result".into(), preview: Dictionary::new(), expanded: semio_framework_value_ordered::ordered::OrderedSet::new() },
        ],
        synapses: vec![SynapseSpec { id: "wire-height".into(), from: "height".into(), to: "result".into(), from_port: String::new(), to_port: String::new() }],
        layout: semio_framework_value_ordered::ordered::OrderedMap::new(),
    });
    assert_eq!(wired.dag.graph.host_snapshot.edges.len(), 1, "an empty-port synapse becomes one workflow edge");
    assert_eq!(wired.dag.graph.host_snapshot.edges[0].source, "height@number");
    assert_eq!(wired.dag.graph.host_snapshot.edges[0].target, "result@");
    assert_eq!(wired.dag.graph.engine.edges.len(), 1);
    wired.retire_cold();

    let refused = FlowHost::from_host_snapshot(FlowHostSnapshot {
        schema: "flow.host_snapshot".into(),
        camera: CameraJson { x: 0.0, y: 0.0, zoom: 1.0 },
        widgets: vec![
            Widget::InputSlider { id: "height".into(), label: "Height".into(), value: 3.0, min: FLOW_SLIDER_MIN, max: FLOW_SLIDER_MAX, step: FLOW_SLIDER_STEP },
            Widget::OutputPreview { id: "result".into(), preview: Dictionary::new(), expanded: semio_framework_value_ordered::ordered::OrderedSet::new() },
        ],
        synapses: vec![SynapseSpec { id: "dangling".into(), from: "height".into(), to: "result".into(), from_port: String::new(), to_port: "missing".into() }],
        layout: semio_framework_value_ordered::ordered::OrderedMap::new(),
    });
    assert_eq!(refused.dag.graph.host_snapshot.edges.iter().map(|edge| edge.target.as_str()).collect::<Vec<_>>(), ["result@missing"], "an unresolved port stays in the document, unjoined, until it can be joined");
    assert_eq!(refused.dag.graph.engine.edges.len(), 0, "a synapse to a missing port is not a workflow edge");
    refused.retire_cold();
}

#[test]
fn empty_synapse_ports_join_the_first_port_of_each_side_and_paint_an_engine_edge() {
    let mut host = host_with_test_fixture();
    let mut snapshot = host.host_snapshot.clone();
    snapshot.synapses.clear();
    snapshot.synapses.push(SynapseSpec { id: "default-wire".into(), from: "slider".into(), to: "add".into(), from_port: String::new(), to_port: String::new() });
    host.replace_host_snapshot(snapshot);
    let edge = host.dag.graph.host_snapshot.edges.iter().find(|edge| edge.id == "default-wire").expect("default synapse");
    assert_eq!(edge.source, "slider@number");
    assert_eq!(edge.target, "add@a");
    assert_eq!(host.dag.graph.engine.edges.len(), 1);
    host.retire_cold();
}

#[test]
fn retired_out_in_port_ids_no_longer_resolve_and_create_no_engine_edge() {
    let mut host = host_with_test_fixture();
    let mut snapshot = host.host_snapshot.clone();
    snapshot.synapses.clear();
    snapshot.synapses.push(SynapseSpec { id: "retired-wire".into(), from: "slider".into(), to: "add".into(), from_port: "out".into(), to_port: "in".into() });
    host.replace_host_snapshot(snapshot);
    assert!(host.host_snapshot.synapses.iter().any(|synapse| synapse.id == "retired-wire"), "an unresolved port stays in the document until it can be joined");
    assert!(host.dag.graph.engine.edges.is_empty());
    host.retire_cold();
}

#[test]
fn synapse_to_a_missing_port_does_not_create_an_engine_edge() {
    let mut host = host_with_test_fixture();
    let mut snapshot = host.host_snapshot.clone();
    snapshot.synapses.clear();
    snapshot.synapses.push(SynapseSpec { id: "dangling".into(), from: "slider".into(), to: "add".into(), from_port: String::new(), to_port: "missing".into() });
    host.replace_host_snapshot(snapshot);
    assert!(host.host_snapshot.synapses.iter().any(|synapse| synapse.id == "dangling"), "an unresolved port stays in the document until it can be joined");
    assert!(host.dag.graph.engine.edges.is_empty());
    host.retire_cold();
}


#[test]
fn slider_ghost_descriptor_requires_authored_label() {
    let missing = r#"{"kind":"inputSlider"}"#;
    assert!(semio_framework_pack_json::from_json_str::<WidgetDescriptor>(missing, semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());
    assert!(serde_json::from_str::<WidgetDescriptor>(missing).is_err());
    let descriptor: WidgetDescriptor = semio_framework_pack_json::from_json_str(r#"{"kind":"inputSlider","label":""}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored empty label");
    let WidgetDescriptor::InputSlider { label, .. } = descriptor else { panic!("expected a slider"); };
    assert!(label.is_empty());
}


#[test]
#[cfg(not(target_arch = "wasm32"))]
fn add_widget_and_connect() {
    let mut host = host_with_test_bridge();
    let id = host.add_widget(r#"{"kind":"neuron","neuronKind":"math.passThrough"}"#, 100.0, 50.0).unwrap();
    host.connect_ports("slider", "number", &id, "number").unwrap();
    host.connect_ports(&id, "number", "preview", "").unwrap();
    host.set_slider_value("slider", 4.0);
    host.evaluate_internal();
    settle_baseline(&mut host);
    assert_eq!(host.preview_text(), "4");
    host.retire_cold();
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn output_export_widget_catalogue_descriptor_and_payload() {
    let mut host = host_with_test_bridge();
    let sections = merge_catalogue_sections("").unwrap();
    let exports: Vec<_> = sections.iter().flat_map(|section| section.items.iter()).filter(|item| item.kind == "outputExport").collect();
    assert_eq!(exports.len(), 4);
    assert!(exports.iter().any(|item| item.format.as_deref() == Some("svg")));
    let id = host.add_widget(r#"{"kind":"outputExport","format":"png"}"#, 120.0, 80.0).unwrap();
    let connection = host.connect_ports("add", "sum", &id, "").unwrap();
    host.set_slider_value("slider", 4.0);
    host.evaluate_internal();
    settle_baseline(&mut host);
    let payload_json = host.export_payload_json(&id).expect("export payload");
    assert_ne!(payload_json, "{}");
    assert!(payload_json.contains("4") || payload_json.contains("value") || payload_json.contains("sum"));
    let node = host.dag.graph.host_snapshot.nodes.iter().find(|node| node.id == id).expect("export node");
    assert!(matches!(node.kind, DagNodeKind::Export { .. }));
    host.disconnect(&connection).unwrap();
    host.evaluate_internal();
    settle_baseline(&mut host);
    let disconnected = host.export_payload_json(&id).expect("disconnected payload");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&disconnected).unwrap(), serde_json::json!({}));
    host.retire_cold();
}

/// 🧭️ The language-neutral scene contract survives optional session projection and explicit host retirement.
#[test]
fn node_graph_extras_preserve_the_scene_contract_with_and_without_a_session() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("extras.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let fixture = FlowHostSnapshot::default();
        let session = FlowEvalSession::new();
        let lod = &case["lod"];
        let has_session = case["session"].as_bool().unwrap();
        let result = flow_backed_node_graph_extras(&fixture, case["lodMode"].as_str().unwrap(), lod["proximityDistance"].as_f64().unwrap(), lod["gridVisible"].as_bool().unwrap(), lod["gridSnapEnabled"].as_bool().unwrap(), lod["gridFactor"].as_f64().unwrap(), has_session.then_some(&session));
        fixture.retire_cold();
        session.retire_cold();
        let extras = result;
        let actual: serde_json::Value = serde_json::from_str(extras.lod_json.as_deref().unwrap()).unwrap();
        assert_eq!(actual.as_object().unwrap().len(), lod.as_object().unwrap().len());
        for (key, expected) in lod.as_object().unwrap() {
            match expected.as_f64() {
                Some(number) => assert_eq!(actual[key].as_f64(), Some(number)),
                None => assert_eq!(&actual[key], expected),
            }
        }
        assert_eq!(extras.status_json.is_some(), has_session);
        assert_eq!(extras.eval_json.is_some(), has_session);
        if let Some(status) = extras.status_json {
            assert!(serde_json::from_str::<serde_json::Value>(&status).unwrap().is_object());
        }
    }
}

#[test]
fn borrowed_flow_dag_and_compiled_projection_equal_the_original_host(){
 let mut host=host_with_test_fixture();host.set_neuron_kind_infos_json(&test_kind_infos_json());
 host.replace_host_snapshot(<FlowHostSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(include_str!("../../../../🗿️artifacts/🌊️flow/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio")).unwrap());
 let dag=FlowHost::project_dag_snapshot(&host.host_snapshot,&host.kind_infos);
 assert_eq!(semio_framework_pack_json::to_json_string(&dag),semio_framework_pack_json::to_json_string(&host.dag.graph.host_snapshot));
 assert_eq!(FlowHost::project_compiled_wire_literal(&host.host_snapshot,&host.kind_infos),host.compiled_wire_literal());
 host.set_viewport(1280,800,1.0);
 for selection in [vec![],vec!["slider".to_owned()],vec!["slider".to_owned(),"add".to_owned()],vec!["missing".to_owned()]]{host.set_selection(&selection);assert_eq!(FlowHost::project_focus_selection_camera(&host.host_snapshot,&host.kind_infos,&selection,1280,800,1.2),host.focus_selection_camera(1.2));}
 host.retire_cold().unwrap();
}

#[test]
fn borrowed_flow_source_view_identity_uses_original_fields_not_temporary_headers(){
 let host=host_with_test_fixture();let source=&host.host_snapshot;let first=semio_framework_artifact_flow_flow::FlowSnapshotView{schema:&source.schema,camera:&source.camera,widgets:&source.widgets,synapses:&source.synapses,layout:&source.layout};let second=semio_framework_artifact_flow_flow::FlowSnapshotView{schema:&source.schema,camera:&source.camera,widgets:&source.widgets,synapses:&source.synapses,layout:&source.layout};
 use semio_framework_artifact_flow_flow::FlowSnapshotSource;assert_eq!(first.source_identity(),second.source_identity());assert_eq!(first.source_identity(),source.source_identity());assert_ne!(&first as*const _ as usize,&second as*const _ as usize);
 assert_eq!(semio_framework_pack_json::to_json_string(&first),semio_framework_pack_json::to_json_string(source));host.retire_cold().unwrap();
}

#[test]
fn borrowed_flow_projection_preserves_normalized_duplicate_node_positions(){
 let mut source=FlowHostSnapshot::default();let mut duplicate=source.widgets[0].clone();if let Widget::InputSlider{value,..}=&mut duplicate{*value=99.0;}source.widgets.insert(1,duplicate);
 let host=FlowHost::from_host_snapshot(source.clone());
 let actual=FlowHost::project_dag_snapshot(&source,&host.kind_infos);
 let projected:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(&actual)).unwrap();
 let original:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(&host.dag.graph.host_snapshot)).unwrap();
 assert_eq!(projected,original);
 let seeds=FlowHost::project_seeds(&source);let original_seeds=host.build_seeds();
 let projected:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(&seeds)).unwrap();let original:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(&original_seeds)).unwrap();assert_eq!(projected,original);seeds.retire_cold();original_seeds.retire_cold();
 source.retire_cold();host.retire_cold().unwrap();
}

#[test]
fn borrowed_flow_source_identity_covers_camera_and_complete_schema_span(){
 use semio_framework_artifact_flow_flow::{FlowSnapshotSource,FlowSnapshotView,FlowSourceIdentity};
 let contract:serde_json::Value=serde_json::from_str(include_str!("source-identity.json")).unwrap();
 assert_eq!(std::mem::size_of::<FlowSourceIdentity>(),contract["fieldCount"].as_u64().unwrap()as usize*std::mem::size_of::<usize>());
 let host=host_with_test_fixture();let source=&host.host_snapshot;
 let first=FlowSnapshotView{schema:&source.schema,camera:&source.camera,widgets:&source.widgets,synapses:&source.synapses,layout:&source.layout};
 for case in contract["cases"].as_array().unwrap(){
  let camera=CameraJson{x:source.camera.x,y:source.camera.y,zoom:source.camera.zoom};
  let schema=if case["difference"]=="schemaLength"{&source.schema[..source.schema.len()-1]}else{source.schema.as_str()};
  let second=FlowSnapshotView{schema,camera:if case["difference"]=="camera"{&camera}else{&source.camera},widgets:&source.widgets,synapses:&source.synapses,layout:&source.layout};
  assert_eq!(first.schema.as_ptr(),second.schema.as_ptr());
  assert_eq!(first.source_identity()==second.source_identity(),case["equal"].as_bool().unwrap(),"{}",case["difference"]);
  if case["difference"]=="camera"{assert_ne!(first.source_identity().camera,second.source_identity().camera)}
  if case["difference"]=="schemaLength"{assert_ne!(first.source_identity().schema_length,second.source_identity().schema_length)}
 }
 host.retire_cold().unwrap();
}
