//! 🧰️ Rewriting test support: the Nakagin working graph and the fixture rule state the codec, application, operation and editor laws share.

use crate::standards::v1::subsets::any::schema::layout::RuleLayout;
use crate::standards::v1::subsets::any::schema::rule::{default_parameter_bindings, ParameterKind, ParameterSpec, Rule, RuleAssignment, RuleEdge, RuleEndpoint, RuleNode, RuleRole};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_framework_graph_manifest::PropertyValue;

const NAKAGIN_CHILD: &str = include_str!("../../🖼️assets/🎬️demo/🪆️working-graph/🔣️.json");

/// 🪆️ The authored Nakagin asset materializes its actual typed child.
pub fn nakagin_fixture() -> JackSnapshot {
    let child=semio_s_artifact_stdio_semio_graph::io::text::snapshot::decode_semio_graph_snapshot_json(NAKAGIN_CHILD).expect("declared complete Nakagin Semio child");
    let content=store::os_store::artifact_child::ArtifactChild::new("nakagin-jack-demo-content".into(),semio_framework_artifact_reference::ArtifactRef{artifact_id:"nakagin-jack-demo-content".into(),dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.stdio.semio".into(),standard:"v1".into(),subset:"graph".into()}});
    let mut graph=JackSnapshot{schema:JackSnapshot::SCHEMA.into(),name:"Nakagin Capsule Tower".into(),manifest_id:"nakagin".into(),camera:semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::Camera::default(),content,root_node_id:Some("7dc5b737-3b6b-4068-b315-b7bacc91c2e1".into()),query:semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::TRINITY_JACK_DEFAULT_QUERY.into()};
    semio_s_artifact_trinity_jack_semio_content::materialize_jack_snapshot(&mut graph.content,child);
    graph
}

/// 📜️ The demo rule: relabel a piece that connects to the piece named `b`.
pub fn fixture_rule() -> Rule {
    let node = |var: &str| RuleNode { var: var.into(), kind: Some("Piece".into()), role: RuleRole::Preserve, ..RuleNode::default() };
    let end = |node: &str| RuleEndpoint { node: node.into(), port: None };
    Rule {
        nodes: vec![node("a"), node("b")],
        edges: vec![RuleEdge { var: "r".into(), kind: Some("Connection".into()), directed: true, source: end("a"), target: end("b"), ..RuleEdge::default() }],
        condition: Some("a.name = 'b'".into()),
        assignments: vec![RuleAssignment { var: "a".into(), property: "label".into(), expression: "$label".into() }],
        parameters: vec![ParameterSpec { name: "label".into(), kind: ParameterKind::String, default: PropertyValue::String("nakagin-core".into()) }],
        ..Rule::default()
    }
}

/// 📸️ The demo document.
pub fn fixture_rule_state() -> RewritingSnapshot {
    let rule = fixture_rule();
    let parameter_bindings = default_parameter_bindings(&rule);
    RewritingSnapshot { working_graph: nakagin_fixture(), rule, parameter_bindings, rule_layout: RuleLayout::new() }
}
