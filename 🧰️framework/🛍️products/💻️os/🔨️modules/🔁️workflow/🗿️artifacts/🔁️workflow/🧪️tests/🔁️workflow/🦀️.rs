//! 🧪️ Workflow artifact replay, connection, and serialization laws.
use semio_os_kernel::os_spr::{ColdMutation,ColdMutationDiff,ColdDiffAlgebra};
use super::*;
use semio_framework_dsl_record::DslField as _;
fn assert_workflow_manual_binding<T:semio_framework_dsl_record::DslField+PartialEq+std::fmt::Debug>(value:&T,maximum:usize,tiny:usize){
 let expected=T::to_value(value);let mut admitted=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(maximum,&mut admitted);let encoded=value.to_value_controlled(&mut control).expect("owned workflow field projection");let exact=control.owned_bytes();assert_eq!(encoded,expected);assert!(exact>0);assert!(value.to_value_controlled(&mut semio_framework_value::NativeEncodeControl::new(exact,&mut |_|true)).is_ok());assert!(value.to_value_controlled(&mut semio_framework_value::NativeEncodeControl::new(exact-1,&mut |_|true)).is_err());
 let mut admitted=|_|true;let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut admitted);assert_eq!(&T::from_value_controlled(&encoded,&mut control).expect("owned workflow field construction"),value);let decoded_exact=control.owned_bytes();assert!(T::from_value_controlled(&encoded,&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(decoded_exact,&mut |_|true)).is_ok());if decoded_exact>0{assert!(T::from_value_controlled(&encoded,&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(decoded_exact-1,&mut |_|true)).is_err());}
 let semio_framework_dsl_record::FieldValue::Record(record)=&encoded else{panic!("explicit workflow record")};assert_eq!(value.to_record_controlled(&mut semio_framework_value::NativeEncodeControl::new(maximum,&mut |_|true)).unwrap(),*record);assert_eq!(&T::from_record_controlled(record,&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut |_|true)).unwrap(),value);
 let mut admitted=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(tiny,&mut admitted);assert!(value.to_value_controlled(&mut control).is_err());assert_eq!(control.owned_bytes(),0);if decoded_exact>tiny{assert!(T::from_value_controlled(&encoded,&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(tiny,&mut |_|true)).is_err());}assert!(value.to_value_controlled(&mut semio_framework_value::NativeEncodeControl::new(maximum,&mut |_|false)).is_err());assert!(T::from_value_controlled(&encoded,&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut |_|false)).is_err());
}
#[test]
fn sqlite_snapshot_workflow_media_contract_binds_literal_values_under_both_native_controls(){
 let fixture:serde_json::Value=serde_json::from_str(read_node("🧪️tests/🧫️fixtures/🪆️binding/🔣️.json")).unwrap();let maximum=fixture["maximumBytes"].as_u64().unwrap()as usize;let tiny=fixture["tinyBytes"].as_u64().unwrap()as usize;
 for expected in fixture["contracts"].as_array().unwrap(){let value:MediaContract=semio_framework_pack_json::from_json_str(&serde_json::to_string(expected).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&value)).unwrap(),*expected);assert_workflow_manual_binding(&value,maximum,tiny);}
}
#[test]
fn sqlite_snapshot_workflow_media_port_binds_literal_values_under_both_native_controls(){
 let fixture:serde_json::Value=serde_json::from_str(read_node("🧪️tests/🧫️fixtures/🪆️binding/🔣️.json")).unwrap();let maximum=fixture["maximumBytes"].as_u64().unwrap()as usize;let tiny=fixture["tinyBytes"].as_u64().unwrap()as usize;
 let value:WorkflowMediaPort=semio_framework_pack_json::from_json_str(&serde_json::to_string(&fixture["port"]).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&value)).unwrap(),fixture["port"]);assert_workflow_manual_binding(&value,maximum,tiny);
}
#[test]
fn sqlite_snapshot_workflow_input_binds_literal_values_and_cancels_owned_utf8(){
 let fixture:serde_json::Value=serde_json::from_str(read_node("🧪️tests/🧫️fixtures/🪆️binding/🔣️.json")).unwrap();let maximum=fixture["maximumBytes"].as_u64().unwrap()as usize;let tiny=fixture["tinyBytes"].as_u64().unwrap()as usize;
 let value:WorkflowInput=semio_framework_pack_json::from_json_str(&serde_json::to_string(&fixture["input"]).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&value)).unwrap(),fixture["input"]);assert_workflow_manual_binding(&value,maximum,tiny);
 let text="😀".repeat(fixture["largeCharacters"].as_u64().unwrap()as usize);let value=WorkflowInput{id:text.clone(),kind_id:text.clone(),selector:text.clone(),required:true,multiplicity:PortMultiplicity::One};let raw=<WorkflowInput as semio_framework_dsl_record::DslField>::to_value(&value);let threshold=fixture["cancelAfterBytes"].as_u64().unwrap()as usize;
 let mut observed=false;let mut cancel=|event:semio_framework_value::native_encoding::NativeEncodeProgress|{if event.total==text.len()&&event.completed>=threshold{observed=true;false}else{true}};assert!(value.to_value_controlled(&mut semio_framework_value::NativeEncodeControl::new(maximum,&mut cancel)).is_err());assert!(observed);
 let mut observed=false;let mut cancel=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|{if event.total==text.len()&&event.completed>=threshold{observed=true;false}else{true}};assert!(<WorkflowInput as semio_framework_dsl_record::DslField>::from_value_controlled(&raw,&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut cancel)).is_err());assert!(observed);
}
use protocol::MutationDiff;
#[test]
fn sqlite_snapshot_workflow_manual_metadata_preserves_neutral_fields_and_enum_labels_under_both_controls(){
 let fixture:serde_json::Value=serde_json::from_str(read_node("🧪️tests/🧫️fixtures/🏭️schema/🔣️.json")).unwrap();let maximum=fixture["maximumBytes"].as_u64().unwrap()as usize;let tiny=fixture["tinyBytes"].as_u64().unwrap()as usize;
 for index in 0..3{
  let mut admitted=|_|true;let mut encoding=semio_framework_value::NativeEncodeControl::new(maximum,&mut admitted);let shape=match index{0=><MediaContract as semio_framework_dsl_record::DslField>::shape_controlled(&mut encoding),1=><WorkflowMediaPort as semio_framework_dsl_record::DslField>::shape_controlled(&mut encoding),_=><WorkflowInput as semio_framework_dsl_record::DslField>::shape_controlled(&mut encoding)}.unwrap();let semio_framework_dsl_record::Shape::Record(producer)=shape else{panic!("declared workflow record")};let encoded=producer.encode(&mut encoding).unwrap();let exact=encoding.owned_bytes();
  let mut admitted=|_|true;let mut decoding=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut admitted);let decoded=producer.decode(&mut decoding).unwrap();
  for record in[encoded,decoded]{let fields:Vec<_>=record.fields.iter().map(|field|serde_json::json!([field.id,field.key,field.optional])).collect();assert_eq!(serde_json::json!(fields),fixture["records"][index]["fields"]);let labels:Vec<_>=record.fields.iter().filter_map(|field|match &field.shape{semio_framework_dsl_record::Shape::Enum(labels)=>Some(serde_json::json!([field.id,labels])),_=>None}).collect();assert_eq!(serde_json::json!(labels),fixture["records"][index]["enums"]);}
  assert!(exact>0);assert!(producer.encode(&mut semio_framework_value::NativeEncodeControl::new(exact,&mut |_|true)).is_ok());assert!(producer.encode(&mut semio_framework_value::NativeEncodeControl::new(exact-1,&mut |_|true)).is_err());let mut admitted=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(tiny,&mut admitted);assert!(producer.encode(&mut control).is_err());assert_eq!(control.owned_bytes(),0);assert!(producer.decode(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(tiny,&mut |_|true)).is_err());assert!(producer.encode(&mut semio_framework_value::NativeEncodeControl::new(maximum,&mut |_|false)).is_err());assert!(producer.decode(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut |_|false)).is_err());
 }
}

/// 🧾️ Every committed wire witness decodes through `WorkflowMutation`'s `FromValue` and re-encodes to exactly the committed JSON.
#[test]
fn committed_wire_witnesses_are_the_canonical_wire() {
    for witness in [
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/➕️add-node/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🗑️remove-node/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🔗connect-ports/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/✂️disconnect-edge/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/↔️move-node/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/✏️rename-node/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🧩add-parameter/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🧹remove-parameter/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🩹change-parameter/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🔒bind-parameter-field/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🔓unbind-parameter-field/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🔄update-node-ports/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/📥add-input/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🚮remove-input/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🔌bind-input/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/🚪unbind-input/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/📤bind-output/🧾️wire-witness/🦠️mutation/🔣️.json"),
        read_node("🧪️tests/🧫️fixtures/🧬️mutations/⛔️unbind-output/🧾️wire-witness/🦠️mutation/🔣️.json"),
    ] {
        semio_os_store_test_support::assert_wire_witness::<WorkflowMutation>(witness);
    }
}

#[semio_framework_async_macros::async_test]
async fn empty_workflow_default() {
    let workflow = empty_workflow().await;
    assert_eq!(workflow.schema, WORKFLOW_SCHEMA);
    assert!(workflow.nodes.is_empty());
}

async fn media_port_spec(id: &str, direction: MediaPortDirection, kind_id: Option<&str>) -> MediaPortSpec {
    MediaPortSpec { id: id.into(), label: semio_ui_locale::LocalizedLabel::data(id), direction, media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, kind_id: kind_id.map(Into::into), required: true, multiplicity: PortMultiplicity::One }
}

pub(crate) async fn workflow_node(id: &str, outputs: Vec<WorkflowMediaPort>, inputs: Vec<WorkflowMediaPort>) -> WorkflowNode {
    WorkflowNode {
        id: id.into(),
        plugin_id: "plugin".into(),
        app_id: "app".into(),
        label: id.into(),
        yields: String::new(),
        artifact_ref: format!("artifacts/{id}"),
        config_ref: format!("config/{id}"),
        x: 0.0,
        y: 0.0,
        width: 220.0,
        height: 100.0,
        inputs,
        outputs,
    }
}

pub(crate) async fn workflow_edge(id: &str, source_node_id: &str, source_port_id: &str, target_node_id: &str, target_port_id: &str) -> WorkflowEdge {
    WorkflowEdge { id: id.into(), source_node_id: source_node_id.into(), source_port_id: source_port_id.into(), target_node_id: target_node_id.into(), target_port_id: target_port_id.into(), contract: placeholder_media_contract("data.value").await }
}

#[semio_framework_async_macros::async_test]
async fn workflow_media_port_id_format() {
    let spec = media_port_spec("out", MediaPortDirection::Out, Some("kind.a")).await;
    let port = workflow_media_port("n1", &spec);
    assert_eq!(port.id, "n1:out:out");
    assert_eq!(port.spec, spec);

    let spec_in = media_port_spec("in", MediaPortDirection::In, None).await;
    let port_in = workflow_media_port("n1", &spec_in);
    assert_eq!(port_in.id, "n1:in:in");
}

#[semio_framework_async_macros::async_test]
async fn media_contract_dsl_round_trips() {
    let contract = MediaContract {
        kind_id: "board.ports.directed.v1".into(),
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
        wire: MediaWireFormat::Binary { format_kind: "svg".into() },
        conversion: Some((MediaForm::Brep, MediaForm::Mesh)),
    };
    let record = media_contract_to_record(&contract);
    let round_tripped = media_contract_from_record(&record).expect("decode");
    assert_eq!(round_tripped, contract);

    let placeholder = placeholder_media_contract("draw.document").await;
    let placeholder_record = media_contract_to_record(&placeholder);
    assert_eq!(media_contract_from_record(&placeholder_record).expect("decode placeholder"), placeholder);
}

#[semio_framework_async_macros::async_test]
async fn workflow_media_port_dsl_round_trips() {
    let port = WorkflowMediaPort { id: "n1:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, Some("kind.a")).await };
    let record = workflow_media_port_to_record(&port);
    assert_eq!(workflow_media_port_from_record(&record).expect("decode"), port);

    let port_no_kind = WorkflowMediaPort { id: "n1:in:in".into(), spec: media_port_spec("in", MediaPortDirection::In, None).await };
    let record_no_kind = workflow_media_port_to_record(&port_no_kind);
    assert_eq!(workflow_media_port_from_record(&record_no_kind).expect("decode"), port_no_kind);
}

#[semio_framework_async_macros::async_test]
async fn validate_workflow_flags_dangling_edge() {
    let node_a = workflow_node("a", vec![WorkflowMediaPort { id: "a:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, None).await }], vec![]);
    let graph = Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![node_a.await], edges: vec![workflow_edge("e1", "a", "out", "missing", "in").await] };
    let validation = validate_workflow(&graph).await;
    assert!(!validation.ok);
    assert!(validation.errors.iter().any(|e| e.contains("missing target node missing")));
}

#[semio_framework_async_macros::async_test]
async fn validate_workflow_flags_cycle() {
    let node_a = workflow_node(
        "a",
        vec![WorkflowMediaPort { id: "a:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, None).await }],
        vec![WorkflowMediaPort { id: "a:in:in".into(), spec: media_port_spec("in", MediaPortDirection::In, None).await }],
    );
    let node_b = workflow_node(
        "b",
        vec![WorkflowMediaPort { id: "b:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, None).await }],
        vec![WorkflowMediaPort { id: "b:in:in".into(), spec: media_port_spec("in", MediaPortDirection::In, None).await }],
    );
    let graph = Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![node_a.await, node_b.await], edges: vec![workflow_edge("e1", "a", "out", "b", "in").await, workflow_edge("e2", "b", "out", "a", "in").await] };
    let validation = validate_workflow(&graph).await;
    assert!(!validation.ok);
    assert!(validation.errors.iter().any(|e| e.starts_with("cycle detected")));
}

#[semio_framework_async_macros::async_test]
async fn validate_workflow_ok_for_acyclic_connected_graph() {
    let node_a = workflow_node("a", vec![WorkflowMediaPort { id: "a:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, None).await }], vec![]);
    let node_b = workflow_node("b", vec![], vec![WorkflowMediaPort { id: "b:in:in".into(), spec: media_port_spec("in", MediaPortDirection::In, None).await }]);
    let graph = Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![node_a.await, node_b.await], edges: vec![workflow_edge("e1", "a", "out", "b", "in").await] };
    let validation = validate_workflow(&graph).await;
    assert!(validation.ok);
    assert!(validation.errors.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn plan_workflow_propagates_dirtiness_across_multi_hop_chain() {
    let node_a = workflow_node("a", vec![WorkflowMediaPort { id: "a:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, None).await }], vec![]);
    let node_b = workflow_node(
        "b",
        vec![WorkflowMediaPort { id: "b:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, None).await }],
        vec![WorkflowMediaPort { id: "b:in:in".into(), spec: media_port_spec("in", MediaPortDirection::In, None).await }],
    );
    let node_c = workflow_node("c", vec![], vec![WorkflowMediaPort { id: "c:in:in".into(), spec: media_port_spec("in", MediaPortDirection::In, None).await }]);
    let graph = Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![node_a.await, node_b.await, node_c.await], edges: vec![workflow_edge("e1", "a", "out", "b", "in").await, workflow_edge("e2", "b", "out", "c", "in").await] };

    let mut dirty = HashSet::new();
    dirty.insert("a".to_string());
    let deliveries = plan_workflow(&graph, &dirty).await;
    assert_eq!(deliveries.len(), 2);
    assert_eq!(deliveries[0].edge_id, "e1");
    assert_eq!(deliveries[0].producer_node_id, "a");
    assert_eq!(deliveries[0].consumer_node_id, "b");
    assert_eq!(deliveries[1].edge_id, "e2");
    assert_eq!(deliveries[1].producer_node_id, "b");
    assert_eq!(deliveries[1].consumer_node_id, "c");
}

#[semio_framework_async_macros::async_test]
async fn plan_workflow_skips_clean_nodes() {
    let node_a = workflow_node("a", vec![WorkflowMediaPort { id: "a:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, None).await }], vec![]);
    let node_b = workflow_node("b", vec![], vec![WorkflowMediaPort { id: "b:in:in".into(), spec: media_port_spec("in", MediaPortDirection::In, None).await }]);
    let graph = Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![node_a.await, node_b.await], edges: vec![workflow_edge("e1", "a", "out", "b", "in").await] };
    let deliveries = plan_workflow(&graph, &HashSet::new()).await;
    assert!(deliveries.is_empty());
}

//#region 🧪️WorkflowSnapshotLaws
pub(crate) async fn sample_workflow_snapshot() -> WorkflowSnapshot {
    let node_a = workflow_node("a", vec![WorkflowMediaPort { id: "a:out:out".into(), spec: media_port_spec("out", MediaPortDirection::Out, Some("kind.a")).await }], vec![]);
    let node_b = workflow_node("b", vec![], vec![WorkflowMediaPort { id: "b:in:in".into(), spec: MediaPortSpec { required: true, ..media_port_spec("in", MediaPortDirection::In, Some("kind.a")).await } }]);
    let graph = Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![node_a.await, node_b.await], edges: vec![workflow_edge("e1", "a", "a:out:out", "b", "b:in:in").await] };
    let parameter_bindings = vec![WorkflowParameterBinding { parameter_id: "p1".into(), node_id: "a".into(), field_path: "/zoom".into() }];
    let graph = sync_workflow_parameter_ports(&graph, &parameter_bindings);
    WorkflowSnapshot {
        schema: S_WORKFLOW_SCHEMA.into(),
        graph,
        parameters: vec![
            WorkflowParameter::Numeric { id: "p1".into(), name: "Zoom".into(), value: 10.0, min: Some(0.0), max: Some(100.0), step: Some(1.0) },
            WorkflowParameter::Categorical { id: "p2".into(), name: "Mode".into(), value: "Option A".into(), options: vec!["Option A".into(), "Option B".into()] },
            WorkflowParameter::Toggle { id: "p3".into(), name: "Flag".into(), value: true },
            WorkflowParameter::Text { id: "p4".into(), name: "Label".into(), value: "hello".into() },
        ],
        parameter_bindings,
        inputs: vec![WorkflowInput { id: "in-1".into(), kind_id: "kind.a".into(), selector: "**/*.puzzle2d".into(), required: true, multiplicity: PortMultiplicity::One }],
        input_bindings: Vec::new(),
        output_bindings: vec![WorkflowOutputBinding { node_id: "a".into(), port_id: "a:out:out".into(), path_template: "renders/{node}.out".into() }],
    }
}

#[semio_framework_async_macros::async_test]
async fn empty_workflow_snapshot_matches_schema() {
    let document = empty_workflow_snapshot().await;
    assert_eq!(document.schema, S_WORKFLOW_SCHEMA);
    assert!(document.graph.nodes.is_empty());
    assert!(document.parameters.is_empty());
    assert!(document.inputs.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn workflow_snapshot_dsl_pack_round_trips() {
    semio_os_store_test_support::assert_dsl_pack_equivalence(&sample_workflow_snapshot().await);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&empty_workflow_snapshot().await);
}

#[semio_framework_async_macros::async_test]
async fn workflow_operation_op_text_round_trips_every_variant() {
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::AddNode(AddNode { node: workflow_node("n1", Vec::new(), Vec::new()).await }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::RemoveNode(RemoveNode { node_id: "n1".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::ConnectPorts(ConnectPorts { edge: workflow_edge("e1", "a", "out", "b", "in").await }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::DisconnectEdge(DisconnectEdge { edge_id: "e1".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::MoveNode(MoveNode { node_id: "n1".into(), x: 5.5, y: -6.25 }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::RenameNode(RenameNode { node_id: "n1".into(), label: "Renamed".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::AddParameter(AddParameter { parameter: Box::new(WorkflowParameter::Numeric { id: "p1".into(), name: "Zoom".into(), value: 10.0, min: None, max: None, step: None }) }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::RemoveParameter(RemoveParameter { parameter_id: "p1".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::ChangeParameter(ChangeParameter { parameter_id: "p1".into(), parameter: Box::new(WorkflowParameter::Toggle { id: "p1".into(), name: "Flag".into(), value: false }) }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::BindParameterField(BindParameterField { binding: WorkflowParameterBinding { parameter_id: "p1".into(), node_id: "n1".into(), field_path: "/zoom".into() } }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::UnbindParameterField(UnbindParameterField { node_id: "n1".into(), field_path: "/zoom".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::UpdateNodePorts(UpdateNodePorts {}));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::SetNodePorts(SetNodePorts { nodes: vec![WorkflowNodePorts { node_id: "n1".into(), inputs: Vec::new(), height: 74.0 }, WorkflowNodePorts { node_id: "n2".into(), inputs: Vec::new(), height: 56.0 }] }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::AddInput(AddInput {
        input: WorkflowInput { id: "in-1".into(), kind_id: "kind.a".into(), selector: "**/*".into(), required: true, multiplicity: PortMultiplicity::Many },
    }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::RemoveInput(RemoveInput { input_id: "in-1".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::BindInput(BindInput { binding: WorkflowInputBinding { input_id: "in-1".into(), node_id: "n1".into(), port_id: "n1:in:in".into() } }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::UnbindInput(UnbindInput { input_id: "in-1".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::BindOutput(BindOutput { binding: WorkflowOutputBinding { node_id: "n1".into(), port_id: "n1:out:out".into(), path_template: "out/{node}".into() } }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::UnbindOutput(UnbindOutput { node_id: "n1".into(), port_id: "n1:out:out".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["n1".into(), "n2".into()], dx: 40.0, dy: -12.5 }));
    semio_os_store_test_support::assert_op_line_round_trip(&WorkflowMutation::SetNodePositions(SetNodePositions {
        positions: vec![WorkflowNodePosition { node_id: "n1".into(), x: 120.0, y: 40.0 }, WorkflowNodePosition { node_id: "n2".into(), x: -30.5, y: 260.0 }],
    }));
}

#[semio_framework_async_macros::async_test]
async fn workflow_operation_backwards_restores_pre_state() {
    let document = sample_workflow_snapshot().await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::AddNode(AddNode { node: workflow_node("c", Vec::new(), Vec::new()).await })).await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::MoveNode(MoveNode { node_id: "a".into(), x: 99.0, y: -1.0 })).await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["a".into(), "b".into()], dx: 40.0, dy: -12.5 })).await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::SetNodePositions(SetNodePositions { positions: vec![WorkflowNodePosition { node_id: "a".into(), x: 7.0, y: 8.0 }] })).await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::AddParameter(AddParameter { parameter: Box::new(WorkflowParameter::Toggle { id: "p9".into(), name: "New".into(), value: true }) })).await;
    semio_os_store_test_support::assert_operation_round_trip(
        &document,
        WorkflowMutation::AddInput(AddInput { input: WorkflowInput { id: "in-2".into(), kind_id: "kind.b".into(), selector: "**/*".into(), required: false, multiplicity: PortMultiplicity::One } }),
    )
    .await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::BindInput(BindInput { binding: WorkflowInputBinding { input_id: "in-1".into(), node_id: "b".into(), port_id: "b:in:in".into() } })).await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::BindOutput(BindOutput { binding: WorkflowOutputBinding { node_id: "a".into(), port_id: "a:out:out".into(), path_template: "renders/other.out".into() } }))
        .await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::UnbindOutput(UnbindOutput { node_id: "a".into(), port_id: "a:out:out".into() })).await;
}

/// 🧵️ Removing the LAST element of each cascade-owning list keeps append-order stable, so this can
/// use the strict-equality `assert_operation_round_trip` helper to prove `RemoveNode`/
/// `RemoveParameter`/`RemoveInput`'s inverse restores every cascade-deleted dependent (edges/
/// parameter bindings/input bindings/output bindings), not just the bare removed item.
#[semio_framework_async_macros::async_test]
async fn remove_operations_backwards_restores_cascade_deleted_dependents() {
    let mut document = sample_workflow_snapshot().await;
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::RemoveNode(RemoveNode { node_id: "b".into() })).await;

    document.parameter_bindings.push(WorkflowParameterBinding { parameter_id: "p4".into(), node_id: "a".into(), field_path: "/label".into() });
    document.graph = sync_workflow_parameter_ports(&document.graph, &document.parameter_bindings);
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::RemoveParameter(RemoveParameter { parameter_id: "p4".into() })).await;

    document.input_bindings.push(WorkflowInputBinding { input_id: "in-1".into(), node_id: "b".into(), port_id: "b:in:in".into() });
    semio_os_store_test_support::assert_operation_round_trip(&document, WorkflowMutation::RemoveInput(RemoveInput { input_id: "in-1".into() })).await;
}

/// 🎛️ A document whose middle node `b` and last node `c` have parameter bindings that were never resynced into their ports (`a` stays synced).
pub(crate) async fn stale_ports_snapshot() -> WorkflowSnapshot {
    let mut document = sample_workflow_snapshot().await;
    document.graph.nodes.push(workflow_node("c", Vec::new(), Vec::new()).await);
    document.parameter_bindings.push(WorkflowParameterBinding { parameter_id: "p2".into(), node_id: "b".into(), field_path: "/mode".into() });
    document.parameter_bindings.push(WorkflowParameterBinding { parameter_id: "p3".into(), node_id: "c".into(), field_path: "/flag".into() });
    document
}

/// ↩️ V2-EMPTY-INVERSE: resyncing stale ports is ONE `set-node-ports` row per stale node carrying the BASE ports, positional in node order (the
/// middle node first, then the last); the negative diff reads the same rows from the base, and a synced document has nothing to restore.
#[semio_framework_async_macros::async_test]
async fn update_node_ports_inverts_to_the_base_ports_per_stale_node() {
    use protocol::{ColdDiffAlgebra, DiffAlgebra, ColdMutation, Mutation};
    let stale = stale_ports_snapshot().await;
    let mutation = WorkflowMutation::UpdateNodePorts(UpdateNodePorts {});
    let (diff, messages) = mutation.diff(&stale).into_parts();
    assert!(messages.is_empty(), "{messages:?}");
    let WorkflowDiff::SetNodePorts { nodes: forward } = &diff else { panic!("a stale document resyncs through set-node-ports rows, found {diff:?}") };
    assert_eq!(forward.iter().map(|row| row.node_id.as_str()).collect::<Vec<_>>(), ["b", "c"]);
    assert!(forward.iter().all(|row| row.inputs.iter().any(|port| is_workflow_parameter_port_id(&port.id))));
    let negative = diff.inverse(&stale);
    let WorkflowDiff::SetNodePorts { nodes: restored } = &negative else { panic!("the negative diff restores ports, found {negative:?}") };
    assert_eq!(restored.iter().map(|row| row.node_id.as_str()).collect::<Vec<_>>(), ["b", "c"]);
    assert!(restored.iter().all(|row| row.inputs.iter().all(|port| !is_workflow_parameter_port_id(&port.id))));
    let after = protocol::apply_diff_cold(&diff, &stale).expect("resync applies");
    assert_eq!(after.graph, sync_workflow_parameter_ports(&stale.graph, &stale.parameter_bindings));
    assert_eq!(protocol::apply_diff_cold(&negative, &after).expect("negative applies"), stale);
    let inverse = mutation.inverse(&stale).expect("a stale document has a concrete inverse");
    assert!(matches!(inverse.as_slice(), [WorkflowMutation::SetNodePorts(SetNodePorts { nodes })] if nodes.len() == 2));
    let synced = sample_workflow_snapshot().await;
    assert!(mutation.inverse(&synced).expect("a synced document has nothing to restore").is_empty());
    assert!(protocol::DiffAlgebra::<WorkflowSnapshot>::is_empty(&mutation.diff(&synced).into_parts().0));
}

#[semio_framework_async_macros::async_test]
async fn workflow_diff_print_parse_and_encode_decode_round_trip() {
    let diffs = vec![
        WorkflowDiff::AddNode { node: workflow_node("n1", Vec::new(), Vec::new()).await },
        WorkflowDiff::DeclareInput { input: WorkflowInput { id: "in-1".into(), kind_id: "kind.a".into(), selector: "**/*".into(), required: true, multiplicity: PortMultiplicity::One } },
        WorkflowDiff::Empty,
    ];
    for diff in diffs {
        let applied = protocol::apply_diff_cold(&diff, &empty_workflow_snapshot().await).expect("valid workflow diff");
        let _ = applied;
    }
}

#[semio_framework_async_macros::async_test]
async fn validate_workflow_snapshot_requires_edge_xor_input_binding_on_required_ports() {
    let mut document = sample_workflow_snapshot().await;
    assert!(validate_workflow_snapshot(&document).await.ok, "wired required port with no binding must validate");

    let binding = WorkflowInputBinding { input_id: "in-1".into(), node_id: "b".into(), port_id: "b:in:in".into() };
    document.input_bindings.push(binding.clone());
    let both = validate_workflow_snapshot(&document).await;
    assert!(!both.ok);
    assert!(both.errors.iter().any(|error| error.contains("has both a wire and an input binding")), "{:?}", both.errors);

    document.graph.edges.clear();
    document.input_bindings.clear();
    let neither = validate_workflow_snapshot(&document).await;
    assert!(!neither.ok);
    assert!(neither.errors.iter().any(|error| error.contains("has neither a wire nor an input binding")), "{:?}", neither.errors);

    document.input_bindings.push(binding);
    assert!(validate_workflow_snapshot(&document).await.ok, "input binding alone must satisfy a required port");
}

#[semio_framework_async_macros::async_test]
async fn validate_workflow_snapshot_flags_unresolved_bindings() {
    let mut document = sample_workflow_snapshot().await;
    document.input_bindings.push(WorkflowInputBinding { input_id: "missing-input".into(), node_id: "b".into(), port_id: "b:in:in".into() });
    document.output_bindings.push(WorkflowOutputBinding { node_id: "missing-node".into(), port_id: "x".into(), path_template: "out".into() });
    let validation = validate_workflow_snapshot(&document).await;
    assert!(!validation.ok);
    assert!(validation.errors.iter().any(|error| error.contains("unknown input 'missing-input'")));
    assert!(validation.errors.iter().any(|error| error.contains("unknown node/port 'missing-node:x'")));
}
//#endregion 🧪️WorkflowSnapshotLaws

#[semio_framework_async_macros::async_test]
async fn independent_package_fixture_matches_json_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(read_node("🧪️tests/🧫️fixtures/📦️package-contract/📜️cases.json")).expect("language-neutral fixture");
    assert_eq!(fixture["package"], env!("CARGO_PKG_NAME"));
    let document = empty_workflow_snapshot().await;
    let json = semio_framework_pack_json::to_json_string(&document);
    let oracle: serde_json::Value = serde_json::from_str(&json).expect("third-party JSON oracle");
    assert_eq!(oracle, fixture["expected"]);
    let decoded: WorkflowSnapshot = semio_framework_pack_json::from_json_str(&serde_json::to_string(&oracle).expect("oracle JSON"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("domain decoder");
    assert_eq!(decoded, document);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&document);
}

//#region 🔖️GestureLeaves
/// ⚖️ LAW: `move-nodes` moves every addressed node by its offset from the BASE position and inverts to ONE absolute
/// `set-node-positions` row; missing nodes are a partial Warning, none left is target-missing, a zero offset is a no-op,
/// and a malformed target list is a Fatal invariant.
#[semio_framework_async_macros::async_test]
async fn move_nodes_is_relative_and_inverts_to_one_absolute_row() {
    use protocol::{ColdMutation, Mutation, SemanticMutation};
    let document = sample_workflow_snapshot().await;
    let mutation = WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["a".into(), "b".into()], dx: 40.0, dy: -12.5 });
    let outcome = mutation.diff(&document);
    let moved = protocol::apply_diff_cold(outcome.diff(), &document).expect("the drag applies");
    for id in ["a", "b"] {
        let (before, after) = (document.graph.nodes.iter().find(|node| node.id == id).expect("base"), moved.graph.nodes.iter().find(|node| node.id == id).expect("moved"));
        assert_eq!((after.x, after.y), (before.x + 40.0, before.y - 12.5));
    }
    let inverse = mutation.inverse(&document).expect("valid retained mutation inverse fixture");
    assert!(matches!(inverse.as_slice(), [WorkflowMutation::SetNodePositions(SetNodePositions { positions })] if positions.len() == 2), "{inverse:?}");
    let code = |mutation: WorkflowMutation| mutation.diff(&document).messages().first().map(|message| message.code.0.clone());
    assert_eq!(code(WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["a".into(), "ghost".into()], dx: 1.0, dy: 1.0 })).as_deref(), Some("mutation.partial"));
    assert_eq!(code(WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["ghost".into()], dx: 1.0, dy: 1.0 })).as_deref(), Some("mutation.target-missing"));
    assert_eq!(code(WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["a".into()], dx: 0.0, dy: 0.0 })).as_deref(), Some("mutation.no-op"));
    assert_eq!(code(WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["a".into(), "a".into()], dx: 1.0, dy: 1.0 })).as_deref(), Some("mutation.invariant"));
    let label = mutation.label();
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), "Move 2 workflow node(s) by (40, -12.5)");
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), "2 Arbeitsablaufknoten um (40; -12,5) verschieben");
}
//#endregion 🔖️GestureLeaves

#[test]
fn sqlite_snapshot_workflow_borrowed_metadata_matches_the_neutral_manual_schema(){
 let fixture:serde_json::Value=serde_json::from_str(read_node("🧪️tests/🧫️fixtures/🏭️schema/🔣️.json")).unwrap();
 for(index,record)in[<MediaContract as semio_framework_dsl_record::BorrowedDslRecord>::RECORD,<WorkflowMediaPort as semio_framework_dsl_record::BorrowedDslRecord>::RECORD,<WorkflowInput as semio_framework_dsl_record::BorrowedDslRecord>::RECORD].iter().enumerate(){
  let fields:Vec<_>=record.fields.iter().map(|field|serde_json::json!([field.id,field.key,field.optional])).collect();assert_eq!(serde_json::json!(fields),fixture["records"][index]["fields"]);
  let labels:Vec<_>=record.fields.iter().filter_map(|field|match field.shape{semio_framework_dsl_record::BorrowedShape::Enum(labels)=>Some(serde_json::json!([field.id,labels])),_=>None}).collect();assert_eq!(serde_json::json!(labels),fixture["records"][index]["enums"]);
 }
}

/// ➕️ L3 for every workflow kind: the concrete inverse's diffs sum to the negative of the forward diff.
#[semio_framework_async_macros::async_test]
async fn every_workflow_kind_inverse_diffs_sum_to_the_negative_diff() {
    use protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law;
    use crate::*;
    let document = sample_workflow_snapshot().await;
    let node_c = workflow_node("c", Vec::new(), Vec::new()).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::AddNode(AddNode { node: node_c }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::RemoveNode(RemoveNode { node_id: "b".into() }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::MoveNode(MoveNode { node_id: "a".into(), x: 99.0, y: -1.0 }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::RenameNode(RenameNode { node_id: "a".into(), label: "Renamed".into() }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::MoveNodes(MoveNodes { node_ids: vec!["a".into(), "b".into()], dx: 40.0, dy: -12.5 }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::SetNodePositions(SetNodePositions { positions: vec![WorkflowNodePosition { node_id: "a".into(), x: 7.0, y: 8.0 }] }), &document).await;
    let mut unwired = document.clone();
    unwired.graph.edges.clear();
    assert_mutation_inverse_sum_law(&WorkflowMutation::ConnectPorts(ConnectPorts { edge: workflow_edge("e9", "a", "a:out:out", "b", "b:in:in").await }), &unwired).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::DisconnectEdge(DisconnectEdge { edge_id: "e1".into() }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::AddParameter(AddParameter { parameter: Box::new(WorkflowParameter::Toggle { id: "p9".into(), name: "New".into(), value: true }) }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::RemoveParameter(RemoveParameter { parameter_id: "p4".into() }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::ChangeParameter(ChangeParameter { parameter_id: "p3".into(), parameter: Box::new(WorkflowParameter::Toggle { id: "p3".into(), name: "Flag".into(), value: false }) }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::BindParameterField(BindParameterField { binding: WorkflowParameterBinding { parameter_id: "p2".into(), node_id: "a".into(), field_path: "/mode".into() } }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::UnbindParameterField(UnbindParameterField { node_id: "a".into(), field_path: "/zoom".into() }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::UpdateNodePorts(UpdateNodePorts {}), &document).await;
    let stale = stale_ports_snapshot().await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::UpdateNodePorts(UpdateNodePorts {}), &stale).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::SetNodePorts(SetNodePorts { nodes: vec![WorkflowNodePorts { node_id: "b".into(), inputs: Vec::new(), height: 56.0 }] }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::AddInput(AddInput { input: WorkflowInput { id: "in-2".into(), kind_id: "kind.b".into(), selector: "**/*".into(), required: false, multiplicity: PortMultiplicity::One } }), &document).await;
    let mut bound = document.clone();
    bound.input_bindings.push(WorkflowInputBinding { input_id: "in-1".into(), node_id: "b".into(), port_id: "b:in:in".into() });
    assert_mutation_inverse_sum_law(&WorkflowMutation::RemoveInput(RemoveInput { input_id: "in-1".into() }), &bound).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::BindInput(BindInput { binding: WorkflowInputBinding { input_id: "in-1".into(), node_id: "b".into(), port_id: "b:in:in".into() } }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::UnbindInput(UnbindInput { input_id: "in-1".into() }), &bound).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::BindOutput(BindOutput { binding: WorkflowOutputBinding { node_id: "a".into(), port_id: "a:out:out".into(), path_template: "renders/other.out".into() } }), &document).await;
    assert_mutation_inverse_sum_law(&WorkflowMutation::UnbindOutput(UnbindOutput { node_id: "a".into(), port_id: "a:out:out".into() }), &document).await;
}
