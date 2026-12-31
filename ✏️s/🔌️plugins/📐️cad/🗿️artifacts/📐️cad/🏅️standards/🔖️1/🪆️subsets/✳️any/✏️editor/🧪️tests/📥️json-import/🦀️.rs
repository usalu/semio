//! 📥️ Laws of Import CAD File with the editor's own JSON model space, over the route the browser takes: the raw picker, the picked import job and the one publication every object import takes.
#![cfg(not(target_arch = "wasm32"))]

#[path = "../../../../../../../🧪️tests/🛰️mounted-runtime/🧰️reactor.rs"]
mod reactor;

#[path = "🚚️picker-driver.rs"]
mod picker_driver;

use semio_framework::kernel::{CommandIngressStatus, Effect, Event, MessageEndpoint, OriginalMediaControlEvent, OriginalMediaWireControl, OriginalMediaWirePhase, OriginalMediaWireResult, ORIGINAL_MEDIA_COMMAND_KIND};
use semio_plugin::{artifact_app_laws::{FixtureUiArena, OriginalFixtureCaller}, plugin_runtime::PluginRuntime, reactor_turn_laws::{native_host_turn, ReactorTurnState}, MountedOwnerPolicyV1};

mod apps {
    use semio_plugin::{plugin_app_close_prelude::*, EditorApp, PluginApp, VcsArtifactApp};
    use semio_plugin_reactor_app::__semio_dispatch_PluginApp;
    semio_framework_dispatch_macros::dyn_enum_close! {
     /// 📐️ The mounted CAD editor alone.
     pub(super) enum SqliteApps: PluginApp {
      Editor(VcsArtifactApp<EditorApp<semio_s_artifact_cad_cad_editor::CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>),
     }
    }
}
use apps::SqliteApps;

/// 📊️ The turns one import may take and the longest a single turn may block the editor.
const TURNS: usize = 20_000;
/// 📨️ The result page a turn hands the shell and the acknowledgement the shell answers it with.
/// 🧹️ The turns the shell keeps running after a receipt, in which the picker and its result pages retire.
const SETTLING_TURNS: usize = 512;
const RESULT_PAGE: &[u8] = b"semio.typed-operation-page.v1\0";
const RESULT_ACK: &[u8] = b"semio.typed-operation-ack.v1\0";

/// ⏱️ The longest one turn may block the editor in a debug build.
const LONGEST_TURN: std::time::Duration = std::time::Duration::from_secs(5);
const HOUSE: &[u8] = include_bytes!("../../../🧪️tests/🧫️fixtures/🏠️house-modelspace/🔣️.json");

/// 🫥️ An object without its identity: what an import carries over.
fn look(object: &semio_s_artifact_cad_cad_model::geometry::CadObject) -> semio_s_artifact_cad_cad_model::geometry::CadObject {
    let mut object = object.clone();
    object.id.clear();
    object
}

/// 🏘️ The house with its shape pane filled up to `objects` objects, each a copy of one of its own under a new identity.
fn crowded(objects: usize) -> Vec<u8> {
    let mut file: serde_json::Value = serde_json::from_slice(HOUSE).unwrap();
    let elements = file["models"][0]["semioModel"]["elements"].as_array_mut().unwrap();
    let originals = elements.clone();
    for index in elements.len()..objects {
        let mut copy = originals[index % originals.len()].clone();
        copy["id"] = serde_json::Value::String(format!("object-copy-{index}"));
        elements.push(copy);
    }
    serde_json::to_vec(&file).unwrap()
}

struct Editor {
    runtime: PluginRuntime<SqliteApps>,
    state: std::pin::Pin<Box<ReactorTurnState>>,
    host: OriginalFixtureCaller,
    activation: u64,
    picks: u64,
}

impl Editor {
    fn pick(&mut self, name: &str, input: &[u8]) -> (semio_framework::kernel::OriginalMediaWireLoan, u64, u32) {
        self.picks += 1;
        let (sequence, extent) = (700 + self.picks, input.len() as u32);
        let loan = picker_driver::issue(&self.runtime, self.state.as_ref(), &mut self.host, self.activation, 6 + self.picks);
        picker_driver::control(&self.runtime, self.state.as_ref(), &mut self.host, &loan, sequence, extent, OriginalMediaWireControl::Begin { name: name.into(), media_type: "application/json".into() }, OriginalMediaWirePhase::Begin);
        picker_driver::pages(&self.runtime, self.state.as_ref(), &mut self.host, &loan, sequence, input);
        (loan, sequence, extent)
    }

    /// 📥️ Picks `input` as `model.json` and drives turns until the shell gets its receipt.
    fn import(&mut self, input: &[u8]) {
        self.import_named("model.json", input);
    }

    fn import_named(&mut self, name: &str, input: &[u8]) {
        let (loan, sequence, extent) = self.pick(name, input);
        let complete = Event::OriginalMediaControl(OriginalMediaControlEvent { loan: loan.clone(), owner: u64::from(loan.instance_id), seq: sequence, kind: ORIGINAL_MEDIA_COMMAND_KIND, extent, control: OriginalMediaWireControl::Complete { preview: false } });
        let mut offer = true;
        let mut acks = std::collections::VecDeque::new();
        let mut longest = std::time::Duration::ZERO;
        let started = std::time::Instant::now();
        let mut accepted = None;
        for turn_index in 0..TURNS {
            let before = std::time::Instant::now();
            let event = if offer { Some(complete.clone()) } else { acks.pop_front() };
            let turn = native_host_turn(&self.runtime, self.state.as_ref(), event, &mut self.host);
            longest = longest.max(before.elapsed());
            offer = false;
            for effect in &turn.effects {
                let Effect::SendMessage { target: MessageEndpoint::Shell { instance }, payload  , .. } = effect else { continue };
                let Some(page) = payload.strip_prefix(RESULT_PAGE) else { continue };
                acks.push_back(Event::Message { source: MessageEndpoint::Shell { instance: instance.clone() }, payload: [RESULT_ACK, &page[..25]].concat() });
            }
            if let CommandIngressStatus::OriginalMediaAck(ack) = turn.command_ingress {
                if ack.phase == OriginalMediaWirePhase::Complete {
                    match ack.result {
                        OriginalMediaWireResult::Accepted => {
                            println!("{} bytes: {turn_index} turns, longest {longest:?}, total {:?}", input.len(), started.elapsed());
                            assert!(longest < LONGEST_TURN, "one turn blocked the editor for {longest:?}");
                            accepted = Some(turn_index);
                        }
                        OriginalMediaWireResult::Retry => offer = true,
                        OriginalMediaWireResult::Pending => {}
                        other => panic!("turn {turn_index}: picker completion refused: {other:?}"),
                    }
                }
            }
            if accepted.is_some_and(|at| turn_index > at + SETTLING_TURNS) && acks.is_empty() {
                return;
            }
        }
        panic!("the import of {} bytes did not finish in {TURNS} turns", input.len())
    }

    async fn shape(&self) -> Vec<semio_s_artifact_cad_cad_model::geometry::CadObject> {
        let instances = self.runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app;
        semio_s_artifact_cad_cad_editor_fixture_dispatch::pane_objects(app, semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Shape).await
    }
}

/// 🚪️ One mounted editor on the house, driven as the shell drives it, and closed afterwards. A mounted instance serves one pick here: the law's shell does not run the picker's custody exchange.
async fn with_editor(law: impl AsyncFnOnce(&mut Editor)) {
    let _arena = FixtureUiArena::admit();
    let mut host = OriginalFixtureCaller::admit().unwrap();
    let runtime = PluginRuntime::<SqliteApps>::new(MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
    let state = Box::pin(ReactorTurnState::new());
    let lifetime = reactor::open(&runtime, state.as_ref(), &mut host, picker_driver::MAXIMUM).await;
    let mut editor = Editor { runtime, state, host, activation: lifetime.activation_generation, picks: 0 };
    law(&mut editor).await;
    reactor::close(&editor.runtime, editor.state.as_ref(), &mut editor.host, lifetime);
    editor.host.retire_host().unwrap();
}

/// 🔎️ The house export's objects as our decoder reads them, counted against serde_json.
fn house_objects() -> Vec<semio_s_artifact_cad_cad_model::geometry::CadObject> {
    let value = semio_framework_pack_json::from_json_str(std::str::from_utf8(HOUSE).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let space = semio_s_artifact_cad_cad_io::spatial::decode_modelspace(&value).unwrap();
    let objects: Vec<_> = semio_s_artifact_cad_cad_model::geometry::objects_from_model_snapshot(&space.models[0].model).iter().map(look).collect();
    let file: serde_json::Value = serde_json::from_slice(HOUSE).unwrap();
    assert_eq!(objects.len(), file["models"][0]["semioModel"]["elements"].as_array().unwrap().len(), "serde_json reads as many objects");
    objects
}

#[semio_framework_async_macros::async_test]
async fn the_editors_own_export_imports_over_the_picker_route() {
    with_editor(async |editor| {
        let before = editor.shape().await;
        editor.import(HOUSE);
        let after = editor.shape().await;
        assert_eq!(after[..before.len()], before[..], "what the document already held stays");
        assert_eq!(after[before.len()..].iter().map(look).collect::<Vec<_>>(), house_objects());
    })
    .await;
}

#[semio_framework_async_macros::async_test]
async fn two_hundred_objects_import_without_blocking_or_stalling() {
    with_editor(async |editor| {
        let before = editor.shape().await;
        editor.import(&crowded(200));
        let after = editor.shape().await;
        assert_eq!(after.len(), before.len() + 200, "two hundred objects arrive whole");
        let expected = house_objects();
        assert_eq!(after[before.len()..][..expected.len()].iter().map(look).collect::<Vec<_>>(), expected);
    })
    .await;
}

#[semio_framework_async_macros::async_test]
async fn a_cancelled_pick_leaves_the_document_as_it_was() {
    with_editor(async |editor| {
        let before = editor.shape().await;
        let (loan, sequence, extent) = editor.pick("model.json", HOUSE);
        let cancelled = picker_driver::control(&editor.runtime, editor.state.as_ref(), &mut editor.host, &loan, sequence, extent, OriginalMediaWireControl::Cancel, OriginalMediaWirePhase::Cancel);
        assert!(cancelled.commit.is_none(), "a cancelled pick commits nothing");
        assert_eq!(editor.shape().await, before);
    })
    .await;
}
