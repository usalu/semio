//! 🔭️ The artifact commands through the plugin command path: describe, write, refusal, retry, and late and repeated answers.

use crate::editor::flow::commands::artifact_access::{FlowArtifactAnswer, FlowArtifactChoose, FlowArtifactSync};
use flow::artifact_nodes::{digest, host};
use semio_framework_pack_json::{parse, to_dsl_value, JsonMemberPolicy};
use semio_framework_value::{DslValue, FromValue as _};
use semio_plugin::artifact_app_laws::meta;
use semio_plugin::Effect;

fn json(text: &str) -> Option<DslValue> {
    parse(text, JsonMemberPolicy::Reject).ok().map(|value| to_dsl_value(&value))
}

use crate::editor::flow::commands::{add_widget, flow_eval_tick};
use crate::editor::flow::editor_vocabulary::FLOW_PLAY_WINDOW_MAIN;
use crate::editor::flow::unit_tests::context::{composed_scene, dispatch, flow_app, settle, FlowAppFixture};
use crate::editor::flow::FlowCommand;

async fn run(app: &mut FlowAppFixture, command: FlowCommand) {
    dispatch(app, command).await;
    settle(app).await;
}

async fn choose(app: &mut FlowAppFixture, node: &str, field: &str, value: &str) {
    run(app, FlowCommand::FlowArtifactChoose(FlowArtifactChoose { widget_id: node.into(), field: field.into(), value: value.into() })).await;
}

async fn answer(app: &mut FlowAppFixture, request_id: &str, ok: bool, value: &str, code: &str, progress: &str) {
    run(app, FlowCommand::FlowArtifactAnswer(FlowArtifactAnswer { request_id: request_id.into(), ok, value: value.into(), code: code.into(), reason: String::new(), progress: progress.into() })).await;
}

const MAXIMUM_TICKS: usize = 64;

/// ⏱️ Ticks until a hop arms no successor, which is when evaluation has settled.
async fn evaluate(app: &mut FlowAppFixture, node: &str) {
    let mut pending = Vec::new();
    for _ in 0..MAXIMUM_TICKS {
        dispatch(app, FlowCommand::FlowEvalTick(flow_eval_tick::FlowEvalTick { window_id: FLOW_PLAY_WINDOW_MAIN.into(), window_kind_id: FLOW_PLAY_WINDOW_MAIN.into() })).await;
        let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("evaluation tick");
        pending = receipt.effects.into_iter().filter(|effect| matches!(effect, Effect::DispatchAction { action, .. } if action == "flowEvalTick")).collect();
        if pending.is_empty() {
            return;
        }
    }
    panic!("evaluation did not settle in {MAXIMUM_TICKS} ticks, pending {pending:?}, node {:?}", widget(app, node).await);
}

async fn sync(app: &mut FlowAppFixture, node: &str, run_node: &str) {
    evaluate(app, node).await;
    run(app, FlowCommand::FlowArtifactSync(FlowArtifactSync { run: run_node.into() })).await;
}

async fn widget(app: &FlowAppFixture, node: &str) -> (DslValue, String) {
    let scene = composed_scene(app).await;
    let widget = scene.widgets.iter().find(|widget| semio_framework_artifact_flow_flow::widget_id_for(widget) == node).expect("the node");
    let params = semio_s_artifact_flow_flow_schema::widget_params(widget);
    let text = |key: &str| params.iter().find(|param| param.key == key).map_or("", |param| param.value.as_str()).to_string();
    let found = (json(&text("params")).unwrap_or(DslValue::Null), format!("{}{}", text("inputPorts"), text("outputPorts")));
    scene.retire_cold();
    found
}

fn recorded(params: &DslValue) -> Vec<host::Record> {
    params.get("$applied").and_then(DslValue::as_str).and_then(json).and_then(|value| Vec::<host::Record>::from_value(value).ok()).unwrap_or_default()
}

const DESCRIPTION: &str = r#"{"kind":"s.note.note","title":"Note","members":[],"initial":[],"mutations":[{"id":"set-title","label":{"en":"Set Title","de":"Titel setzen"},"args":[{"id":"title","label":{"en":"Title","de":"Titel"},"schema":{"kind":"string"},"required":true}]}]}"#;

#[semio_framework_async_macros::async_test]
async fn a_create_node_is_described_written_refused_retried_and_repeated_answers_change_nothing() {
    let mut app = flow_app().await;
    run(&mut app, FlowCommand::AddWidget(add_widget::AddWidget { kind: "neuron".into(), neuron_kind: Some("artifact.create".into()), x: None, y: None, label: None, action: None, format: None })).await;
    let scene = composed_scene(&app).await;
    let node = scene.widgets.iter().map(semio_framework_artifact_flow_flow::widget_id_for).last().expect("the new node").to_string();
    scene.retire_cold();
    choose(&mut app, &node, "kind", "s.note.note").await;
    choose(&mut app, &node, "name", "Plan").await;
    sync(&mut app, &node, "").await;
    let wanted = DslValue::object([("kind".to_string(), DslValue::String("s.note.note".into()))]);
    let described = format!("describe:{node}:{}", digest(&wanted));
    answer(&mut app, &format!("describe:{node}:stale"), true, DESCRIPTION, "", "").await;
    assert!(!widget(&app, &node).await.1.contains("mutation"), "a late description of another target is ignored");
    answer(&mut app, &described, true, DESCRIPTION, "", "").await;
    assert!(widget(&app, &node).await.1.contains("mutation"));
    choose(&mut app, &node, "mutation", "set-title").await;
    assert!(widget(&app, &node).await.1.contains("title"));
    answer(&mut app, "list", true, r#"[{"artifact":{"$schema":"artifact","spaceId":"local","artifactId":"d1","kind":"s.note.note","pin":"live"},"name":"Other","writable":true}]"#, "", "").await;
    sync(&mut app, &node, &node).await;
    let sent = recorded(&widget(&app, &node).await.0);
    let mutation_id = sent.first().and_then(|record| record.slot.pending.as_ref()).expect("the write is recorded before it leaves").mutation_id.clone();
    answer(&mut app, "write", false, "", "missing-right", "").await;
    answer(&mut app, "write", false, "", "missing-right", "").await;
    assert_eq!(recorded(&widget(&app, &node).await.0), sent, "a refusal of this person is not recorded");
    sync(&mut app, &node, &node).await;
    answer(&mut app, "write", true, "", "", r#"{"done":0,"total":1}"#).await;
    assert_eq!(recorded(&widget(&app, &node).await.0), sent);
    let results = format!(r#"[{{"mutationId":"{mutation_id}","artifactId":"a1","revision":"r1"}}]"#);
    answer(&mut app, "write", true, &results, "", "").await;
    let applied = widget(&app, &node).await.0;
    assert_eq!(applied.get("@appliedRevision").and_then(DslValue::as_str), Some("r1"));
    answer(&mut app, "write", true, &results, "", "").await;
    answer(&mut app, "write", true, "", "", r#"{"done":1,"total":1}"#).await;
    answer(&mut app, &format!("read:{node}"), true, r#"{"revision":"r9","content":{}}"#, "", "").await;
    assert_eq!(widget(&app, &node).await.0, applied, "late and repeated answers change nothing");
}
