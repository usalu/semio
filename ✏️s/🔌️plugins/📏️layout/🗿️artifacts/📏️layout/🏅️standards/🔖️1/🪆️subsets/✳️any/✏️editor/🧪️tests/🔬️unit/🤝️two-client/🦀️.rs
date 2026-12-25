//! 🤝️ Two people edit one Layout document through an in-memory backbone whose delivery the test controls, so every
//! scenario of the [fixture](🧫️fixtures/🔣️.json) runs concurrently: both edit before either receives.

use semio_plugin::PluginApp as _;
use semio_plugin::artifact_app_laws::{assert_undo_keeps_replicas_converged_with_members, close_registered_fixture_app, dispatch_original_fixture_command, fixture_identity, meta, new_registered_app_boxed_with_members, settle_registered_typed_operation, OriginalFixtureCaller, UndoMergePair};
use semio_plugin::{ActionMeta, App, ArtifactEditor, EditorApp, VcsArtifactApp};
use semio_s_artifact_layout_layout_editor::unit_tests::context::{windowed_view, WINDOW};
use semio_s_artifact_layout_layout_editor::{create_layout_app, LayoutCommand, LayoutPlayApp};
use semio_s_artifact_layout_layout_editor_commands::{add_frame::AddFrame, arrange_page::ArrangePage, delete_selection::DeleteSelection, group_selection::GroupSelection, gumball::TranslateSelection, patch_frame::PatchFrame, patch_page::PatchPage};
use semio_s_artifact_layout_layout_editor_panels::focus_preflight_issue::FocusPreflightIssue;
use serde_json::Value;
use store::os_store::backbone::{Backbone, BackboneMessage, Backbones, MemoryBackbone};

type Editor = EditorApp<LayoutPlayApp>;
type Members = <LayoutPlayApp as ArtifactEditor>::Members;
type Snapshot = <LayoutPlayApp as ArtifactEditor>::Snapshot;

const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("two-client fixture")
}

async fn manifest() -> App {
    App { definition: create_layout_app(), examples: Vec::new() }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn command(spec: &Value) -> LayoutCommand {
    let page = || spec["page"].as_str().map(str::to_string);
    if !spec["group"].is_null() {
        LayoutCommand::GroupSelection(GroupSelection { ids: spec["group"].as_array().into_iter().flatten().map(text).collect() })
    } else if !spec["move"].is_null() {
        LayoutCommand::TranslateSelection(TranslateSelection { ids: vec![text(&spec["move"])], dx: spec["dx"].as_f64().unwrap_or(0.0), dy: spec["dy"].as_f64().unwrap_or(0.0), phase: None, reason: None, free: false })
    } else if !spec["select"].is_null() {
        LayoutCommand::FocusPreflightIssue(FocusPreflightIssue { object_id: spec["select"].as_str().map(str::to_string), page_id: page() })
    } else if !spec["delete"].is_null() {
        LayoutCommand::DeleteSelection(DeleteSelection {})
    } else if !spec["frame"].is_null() {
        LayoutCommand::PatchFrame(PatchFrame { frame_id: text(&spec["frame"]), page_id: page(), field: text(&spec["field"]), value: text(&spec["value"]) })
    } else if !spec["add"].is_null() {
        LayoutCommand::AddFrame(AddFrame { kind: text(&spec["add"]), x: None, y: None, page_id: page() })
    } else if !spec["deletePage"].is_null() {
        LayoutCommand::ArrangePage(ArrangePage { operation: "delete".into(), page_id: spec["deletePage"].as_str().map(str::to_string) })
    } else {
        LayoutCommand::PatchPage(PatchPage { page_id: page(), field: text(&spec["field"]), value: text(&spec["value"]) })
    }
}

fn commands(spec: &Value) -> Vec<LayoutCommand> {
    spec.as_array().map(|rows| rows.iter().map(command).collect()).unwrap_or_default()
}

struct Replica {
    actor: String,
    app: Box<VcsArtifactApp<Editor, Members>>,
    outbound: MemoryBackbone,
}

impl Replica {
    fn meta(&self) -> ActionMeta {
        ActionMeta { view_state: windowed_view().for_window_instance(WINDOW).map(std::sync::Arc::new), ..meta(&self.actor) }
    }

    async fn edit(&mut self, command: &LayoutCommand, cx: &mut semio_framework_job::StepContext<'_>) {
        let action = self.meta();
        dispatch_original_fixture_command(&mut *self.app, command, &action, POLICY, &mut fixture_identity(), cx).await.unwrap_or_else(|fault| panic!("{} refused: {fault:?}", self.actor));
        settle_registered_typed_operation(&mut *self.app, action.instance_id, POLICY, &mut fixture_identity(), cx).await.unwrap_or_else(|fault| panic!("{} did not settle: {fault:?}", self.actor));
    }

    fn snapshot(&self) -> Snapshot {
        self.app.snapshot().expect("projection")
    }

    /// 🔔️ Every message a history row carries: what this person is told about the edits, their own and foreign ones.
    async fn told(&mut self) -> Vec<(String, bool, Vec<String>)> {
        let history = self.app.history_snapshot().await.expect("history");
        history.upserts.iter().filter(|row| row.edit_id.is_some()).map(|row| (row.author.clone().unwrap_or_default(), row.applied, row.mutations.iter().flat_map(|mutation| mutation.messages.iter().map(|message| message.code.clone())).collect())).collect()
    }
}

async fn replica(actor: &str, channel: &str) -> Replica {
    let mut app = new_registered_app_boxed_with_members::<Editor, Members, _>(manifest(), protocol::ActorId(actor.into()), POLICY, &mut fixture_identity()).await;
    app.bind_instance_id(meta(actor).instance_id).await;
    let (near, outbound) = MemoryBackbone::pair(channel, channel).await;
    app.attach_backbone(Backbones::Memory(near)).await.expect("attach");
    Replica { actor: actor.into(), app, outbound }
}

/// 📬️ Delivers everything `from` published since the last delivery to `to`.
async fn deliver(from: &mut Replica, to: &mut Replica, cx: &mut semio_framework_job::StepContext<'_>) {
    let mut envelopes = Vec::new();
    for message in from.outbound.receive().await.expect("outbound") {
        if let BackboneMessage::Mutations { envelopes: operations } = message {
            envelopes.extend(protocol::decode_envelopes(&operations).expect("decode envelopes"));
        }
    }
    to.app.ingest_operations(&protocol::encode_envelopes(&envelopes), &mut fixture_identity(), cx).await.expect("the replica takes the events");
    settle_registered_typed_operation(&mut *to.app, meta(&to.actor).instance_id, POLICY, &mut fixture_identity(), cx).await.expect("the received events settle");
}

/// 🔬️ What one scenario says about the converged document, as readable mismatches.
fn mismatches(scenario: &Value, document: &Value) -> Vec<String> {
    let mut rows = Vec::new();
    let pages = document["pages"].as_array().cloned().unwrap_or_default();
    let frames: Vec<&Value> = pages.iter().flat_map(|page| page["frames"].as_array().into_iter().flatten()).collect();
    let frame = |id: &str| frames.iter().copied().find(|frame| frame["id"] == id);
    for (id, state) in scenario["frames"].as_object().into_iter().flatten() {
        if frame(id).is_some() != (state == "present") {
            rows.push(format!("{id} should be {state}"));
        }
    }
    for (id, at) in scenario["positions"].as_object().into_iter().flatten() {
        let found = frame(id).map(|frame| [frame["bounds"]["x"].as_f64(), frame["bounds"]["y"].as_f64()]);
        if found != Some([at[0].as_f64(), at[1].as_f64()]) {
            rows.push(format!("{id} should be at {at}, is at {found:?}"));
        }
    }
    if let Some(story) = scenario["story"].as_str() {
        if document["stories"][0]["content"] != story {
            rows.push(format!("the story should read {story:?}, reads {}", document["stories"][0]["content"]));
        }
    }
    for (id, count) in scenario["frameCount"].as_object().into_iter().flatten() {
        let found = pages.iter().find(|page| page["id"] == id.as_str()).and_then(|page| page["frames"].as_array()).map(Vec::len);
        if found.map(|found| found as u64) != count.as_u64() {
            rows.push(format!("{id} should hold {count} frames, holds {found:?}"));
        }
    }
    if let Some(expected) = scenario["groups"].as_array() {
        let found: Vec<Value> = pages.iter().flat_map(|page| page["groups"].as_array().into_iter().flatten()).map(|group| group["frameIds"].clone()).collect();
        if &found != expected {
            rows.push(format!("groups should hold {expected:?}, hold {found:?}"));
        }
    }
    if let Some(expected) = scenario["pages"].as_array() {
        let found: Vec<Value> = pages.iter().map(|page| page["id"].clone()).collect();
        if &found != expected {
            rows.push(format!("pages should be {expected:?}, are {found:?}"));
        }
    }
    rows
}

#[semio_framework_async_macros::async_test]
async fn concurrent_edits_converge_and_keep_every_edit() {
    let fixture = fixture();
    let mut caller = OriginalFixtureCaller::admit().expect("fixture caller");
    let mut context = caller.context();
    let cx = &mut context;
    let mut failures = Vec::new();
    for scenario in fixture["scenarios"].as_array().expect("scenarios") {
        let id = text(&scenario["id"]);
        let mut a = replica(&text(&fixture["actors"]["a"]), &format!("layout/{id}/a")).await;
        let mut b = replica(&text(&fixture["actors"]["b"]), &format!("layout/{id}/b")).await;
        for command in commands(&scenario["setup"]) {
            a.edit(&command, cx).await;
        }
        deliver(&mut a, &mut b, cx).await;
        for command in commands(&scenario["a"]) {
            a.edit(&command, cx).await;
        }
        for command in commands(&scenario["b"]) {
            b.edit(&command, cx).await;
        }
        deliver(&mut a, &mut b, cx).await;
        deliver(&mut b, &mut a, cx).await;
        let (left, right) = (a.snapshot(), b.snapshot());
        let document: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&left)).expect("document JSON");
        let mut rows = mismatches(scenario, &document);
        if left != right {
            rows.push("the replicas diverge".into());
        }
        if !rows.is_empty() {
            failures.push(format!("{id}: {rows:?}\n  a is told {:?}\n  b is told {:?}", a.told().await, b.told().await));
        }
        for replica in [&mut a, &mut b] {
            replica.app.detach_backbone().await.expect("detach");
            close_registered_fixture_app(&mut *replica.app, POLICY, cx).expect("close");
        }
    }
    let fuel = cx.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("caller retirement");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[semio_framework_async_macros::async_test]
async fn undo_after_a_foreign_edit_keeps_the_replicas_converged() {
    for row in fixture()["undo"].as_array().expect("undo rows") {
        let pair = UndoMergePair { setup: Vec::new(), first: command(&row["first"]), second: command(&row["second"]) };
        assert_undo_keeps_replicas_converged_with_members::<Editor, Members, _, _, _>(&format!("layout-undo/{}", text(&row["id"])), manifest, &pair, |app| app.snapshot().expect("projection"), POLICY, &mut fixture_identity()).await;
    }
}
