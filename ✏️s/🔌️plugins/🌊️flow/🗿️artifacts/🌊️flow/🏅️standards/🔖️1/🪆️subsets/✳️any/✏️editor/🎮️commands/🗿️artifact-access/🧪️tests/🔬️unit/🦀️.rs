use super::*;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::FlowParam;

fn node(id: &str, operator: &str, params: &str) -> FlowNode {
    let param = |key: &str, value: &str| FlowParam { key: key.to_string(), value: value.to_string() };
    FlowNode { id: id.to_string(), kind: "neuron".to_string(), label: String::new(), params: vec![param("neuronKind", operator), param("params", params)], position: Default::default() }
}

fn content(nodes: Vec<FlowNode>) -> SemioFlowSnapshot {
    SemioFlowSnapshot { nodes, ..Default::default() }
}

const RECORDED: &str = r#"{"@kind":"s.note","$applied":"[{\"item\":[],\"slot\":{\"sequence\":1,\"generation\":0,\"artifactId\":\"a1\",\"owned\":true,\"revision\":\"r1\"}}]","@artifact":{"$schema":"artifact","artifactId":"a0","kind":"s.note","pin":"live","spaceId":"s1"}}"#;

#[test]
fn dollar_parameters_survive_the_widget_round_trip() {
    let widget = semio_s_artifact_flow_flow_schema::widget_from_node(&node("w", "artifact.create", RECORDED));
    let back = semio_s_artifact_flow_flow_schema::widget_params(&widget);
    let text = &back.iter().find(|param| param.key == "params").expect("params survive").value;
    assert_eq!(json(text).expect("json").get("$applied"), json(RECORDED).expect("json").get("$applied"));
}

#[test]
fn records_load_from_the_node_and_name_the_created_artifact() {
    let target = r#"{"@artifact":{"$schema":"artifact","artifactId":"a0","kind":"s.note","pin":"live","spaceId":"s1"}}"#;
    let scene = content(vec![node("w", "artifact.create", RECORDED), node("u", "artifact.update", target)]);
    let applied = applied(&scene);
    assert_eq!(host::records(&applied, "w").len(), 1);
    let Ok([SemioFlowMutation::SetNodeParam(write)]) = <[SemioFlowMutation; 1]>::try_from(record_leaves(&scene, &applied, 0)) else { panic!("a params write") };
    let params = json(&write.value).expect("json");
    assert_eq!(params.get("@appliedArtifact").and_then(|artifact| artifact.get("spaceId")).and_then(DslValue::as_str), Some("s1"));
    assert_eq!(params.get("@appliedRevision").and_then(DslValue::as_str), Some("r1"));
}

#[test]
fn a_read_or_update_node_with_a_target_is_watched() {
    let scene = content(vec![node("u", "artifact.update", RECORDED), node("c", "artifact.create", RECORDED)]);
    assert_eq!(targets(&scene).keys().cloned().collect::<Vec<_>>(), vec!["u".to_string()]);
}
