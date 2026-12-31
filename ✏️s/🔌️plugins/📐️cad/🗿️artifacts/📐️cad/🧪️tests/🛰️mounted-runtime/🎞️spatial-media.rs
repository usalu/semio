//! 🎞️ Imports typed spatial media through the native host's real binary command.
use super::{apps::SqliteApps, reactor};
use semio_framework::{kernel::{CommandBatch, CommandBatchDriver, CommandEnvelope, CommandEnvelopeSet, CommandIngressStatus, Effect, MessageEndpoint, COMMAND_PAGE_MAXIMUM_BYTES}, MediaClass, MediaForm, MediaType, MediaWireFormat};
use semio_framework_value::{FromValue, ToValue};
use semio_os_kernel::{AppCommand, AppFrame, DocumentArchiveLoadState, DocumentArchiveLoadStatus};
use semio_plugin::{app::MediaArtifactDescriptor, artifact_app_laws::{fixture_identity, FixtureUiArena, OriginalFixtureCaller}, plugin_runtime::{self, PluginRuntime}, reactor_turn_laws::{native_host_turn, native_host_turn_with_page, ReactorTurnState}, MountedOwnerPolicyV1};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_model, CadPaneId, CadSnapshot};
use std::pin::Pin;

const PORT: &str = "spatial:in";
const FORMAT: &str = "spatial.modelspace";
const MAXIMUM_TURNS: usize = 8192;

fn decode_fault(bytes: &[u8]) -> String {
    semio_os_kernel::pack_rt::decode_wire_value(bytes).ok()
        .and_then(|value| semio_framework::Fault::from_value(value).ok())
        .map_or_else(|| String::from_utf8_lossy(bytes).into_owned(), |fault| fault.message)
}

async fn media_in(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, seq: u64, data: Vec<u8>) -> Result<DocumentArchiveLoadStatus, String> {
    let descriptor = MediaArtifactDescriptor {
        edge_id: None, port_id: Some(PORT.into()), kind_id: Some(FORMAT.into()),
        media_type: Some(MediaType { class: MediaClass::ThreeD, form: MediaForm::Value }), blob_hash: None,
        wire: MediaWireFormat::Binary { format_kind: FORMAT.into() },
    };
    let command = AppCommand::MediaIn { seq, port: PORT.into(), descriptor: semio_os_kernel::pack_rt::encode_wire_value(&descriptor.to_value()), data };
    let encoded = semio_os_kernel::encode_app_command(&command).await.expect("spatial command framing");
    let mut envelopes = CommandEnvelopeSet::try_new().expect("spatial command roster");
    envelopes.try_push(CommandEnvelope { instance: 1, seq, command: encoded }).unwrap_or_else(|(fault, _)| panic!("spatial command refused: {fault:?}"));
    let batch = CommandBatch::try_new(seq, envelopes).unwrap_or_else(|(fault, _)| panic!("spatial command batch refused: {fault:?}"));
    let mut driver = CommandBatchDriver::new(seq, batch);
    let mut carried = driver.next_page().expect("spatial command first page");
    let mut response = None;
    let mut complete = false;
    for _ in 0..MAXIMUM_TURNS {
        let turn = native_host_turn_with_page(runtime, state, None, &mut carried, host);
        for effect in &turn.effects {
            let Effect::SendMessage { target: MessageEndpoint::Shell { instance }, payload  , .. } = effect else { continue; };
            if instance.0 != "1" { continue; }
            let answer = match semio_os_kernel::channel::decode_app_frame(payload).await {
                Ok(AppFrame::DocumentArchiveLoad { in_reply_to, status }) if in_reply_to == seq => Ok(status),
                Ok(AppFrame::Error { in_reply_to, fault, .. }) if in_reply_to == Some(seq) => Err(decode_fault(&fault)),
                _ => continue,
            };
            assert!(response.replace(answer).is_none(), "one spatial command publishes one outcome");
        }
        match &turn.command_ingress {
            accepted @ (CommandIngressStatus::PageAccepted(_) | CommandIngressStatus::Backpressure(_)) => {
                driver.observe(accepted, COMMAND_PAGE_MAXIMUM_BYTES).expect("spatial input page progress");
                carried = driver.next_page().expect("spatial input remaining page");
            }
            accepted @ CommandIngressStatus::CommandPending(_) => {
                driver.observe(accepted, COMMAND_PAGE_MAXIMUM_BYTES).expect("spatial input wait");
            }
            accepted @ CommandIngressStatus::CommandComplete(_) => {
                driver.observe(accepted, COMMAND_PAGE_MAXIMUM_BYTES).expect("spatial input completion");
                complete = true;
            }
            failed @ CommandIngressStatus::Fault { fault, .. } => {
                driver.observe(failed, COMMAND_PAGE_MAXIMUM_BYTES).expect("spatial input refusal");
                for _ in 0..MAXIMUM_TURNS {
                    if driver.close_step(COMMAND_PAGE_MAXIMUM_BYTES).0 {
                        return response.unwrap_or_else(|| Err(decode_fault(fault)));
                    }
                }
                panic!("spatial command driver kept the refused batch");
            }
            _ => {}
        }
        if complete {
            if let Some(response) = response.take() { return response; }
        }
    }
    panic!("spatial MediaIn did not publish its archive receipt")
}

#[semio_framework_async_macros::async_test]
async fn spatial_media_in_rejects_missing_members_and_installs_the_exact_typed_children() {
    use pack::snapshot::ArtifactPack;
    use semio_plugin::PluginApp;
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
    use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot;

    let _arena = FixtureUiArena::admit();
    let mut host = OriginalFixtureCaller::admit().unwrap();
    let runtime = PluginRuntime::<SqliteApps>::new(MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
    let state = std::pin::pin!(ReactorTurnState::new());
    let lifetime = reactor::open(&runtime, state.as_ref(), &mut host, MAXIMUM_TURNS).await;
    let before = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let fixture = include_str!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗺️spatial/🧪️tests/🧫️fixtures/🔣️.json");
    let malformed = fixture.replace("\"brepId\": \"topology-a\"", "\"brepId\": \"missing\"");
    assert_ne!(malformed, fixture);
    let fault = media_in(&runtime, state.as_ref(), &mut host, 320, malformed.into_bytes()).await.expect_err("the original spatial reference is unresolved");
    assert!(fault.contains("spatial model references unavailable topology"), "{fault:?}");
    let after_refusal = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    assert_eq!((&after_refusal.pack, &after_refusal.spr), (&before.pack, &before.spr));

    let status = media_in(&runtime, state.as_ref(), &mut host, 321, fixture.as_bytes().to_vec()).await.expect("authored spatial input is admitted");
    assert_eq!(status.operation, 321);
    assert_eq!(status.state, DocumentArchiveLoadState::Pending);
    let operation = status.operation;
    let mut ready = false;
    for _ in 0..MAXIMUM_TURNS {
        native_host_turn(&runtime, state.as_ref(), None, &mut host);
        let status = host.host_turn(|cx| Ok(semio_framework_async::poll::resolve_ready(plugin_runtime::plugin_poll_document_archive_load(&runtime, 1, operation, &mut fixture_identity(), cx)))).unwrap().unwrap();
        match status.state {
            DocumentArchiveLoadState::Ready => { ready = true; break; }
            DocumentArchiveLoadState::Cancelled | DocumentArchiveLoadState::Fault => panic!("spatial archive terminal refusal: {status:?}"),
            _ => {}
        }
    }
    assert!(ready);
    let restored = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let snapshot = CadSnapshot::decode_pack(&restored.pack).unwrap();
    assert_eq!(cad_pane_model(&snapshot, CadPaneId::Shape).expect("authored model").child_id, "shape-original");
    assert_eq!(snapshot.breps[0].child_id, "topology-a");
    let archive = {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected mounted CAD editor"); };
        assert!(app.child_store("shapeModel", "shape-original").await.is_some());
        assert!(app.child_store("breps", "topology-a").await.is_some());
        app.document_archive().await.unwrap()
    };
    let (model, _) = semio_os_kernel::os_store::serialization::decode_document_pack_bytes(&archive.members.iter().find(|member| member.reference.artifact_id == "shape-original").unwrap().envelope_pack).await.unwrap();
    let (topology, _) = semio_os_kernel::os_store::serialization::decode_document_pack_bytes(&archive.members.iter().find(|member| member.reference.artifact_id == "topology-a").unwrap().envelope_pack).await.unwrap();
    let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(fixture, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let model_value = value.get("models").unwrap().as_array().unwrap()[0].get("semioModel").unwrap().clone();
    let brep_value = value.get("breps").unwrap().as_array().unwrap()[0].get("snapshot").unwrap().clone();
    assert_eq!(SemioModelSnapshot::decode_pack(&model).unwrap(), SemioModelSnapshot::from_value(model_value).unwrap());
    assert_eq!(SemioBrepSnapshot::decode_pack(&topology).unwrap(), SemioBrepSnapshot::from_value(brep_value).unwrap());
    plugin_runtime::plugin_acknowledge_document_archive_load(&runtime, 1, operation).await.unwrap();
    reactor::close(&runtime, state.as_ref(), &mut host, lifetime);
    host.retire_host().unwrap();
}

/// 🔁️ What `saveInPlay` and `saveSelected` download is accepted by the very route a picked or dropped spatial file takes: the bundled forest document's own export, whole or selected, is admitted through the typed `spatial:in` archive, settles `Ready`, and installs exactly the exported pane models and topology members as children.
async fn reimport_forest_export(selected: bool, seq: u64) {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_cad_cad_model::snapshot::cad_pane_from_model_definition_id;

    let _arena = FixtureUiArena::admit();
    let mut host = OriginalFixtureCaller::admit().unwrap();
    let runtime = PluginRuntime::<SqliteApps>::new(MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
    let state = std::pin::pin!(ReactorTurnState::new());
    let lifetime = reactor::open(&runtime, state.as_ref(), &mut host, MAXIMUM_TURNS).await;
    let bytes = semio_s_artifact_cad_cad_editor::testing::cad_forest_spatial_export_bytes(selected).expect("the forest document exports its spatial file");
    let exported: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(std::str::from_utf8(&bytes).expect("exported spatial text"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(exported.get("schema").and_then(semio_framework_value::DslValue::as_str), Some(FORMAT));
    let status = media_in(&runtime, state.as_ref(), &mut host, seq, bytes).await.unwrap_or_else(|fault| panic!("the exported spatial file is refused (selected: {selected}): {fault}"));
    assert_eq!(status.operation, seq);
    assert_eq!(status.state, DocumentArchiveLoadState::Pending);
    let mut ready = false;
    for _ in 0..MAXIMUM_TURNS {
        native_host_turn(&runtime, state.as_ref(), None, &mut host);
        let status = host.host_turn(|cx| Ok(semio_framework_async::poll::resolve_ready(plugin_runtime::plugin_poll_document_archive_load(&runtime, 1, seq, &mut fixture_identity(), cx)))).unwrap().unwrap();
        match status.state {
            DocumentArchiveLoadState::Ready => { ready = true; break; }
            DocumentArchiveLoadState::Cancelled | DocumentArchiveLoadState::Fault => panic!("exported spatial archive terminal refusal (selected: {selected}): {status:?}"),
            _ => {}
        }
    }
    assert!(ready, "the exported spatial archive settles (selected: {selected})");
    let restored = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let snapshot = CadSnapshot::decode_pack(&restored.pack).unwrap();
    let models = exported.get("models").and_then(semio_framework_value::DslValue::as_array).expect("exported models");
    let breps = exported.get("breps").and_then(semio_framework_value::DslValue::as_array).expect("exported topology members");
    assert!(!models.is_empty() && !breps.is_empty(), "the export carries modelled geometry (selected: {selected})");
    for member in models {
        let pane = cad_pane_from_model_definition_id(member.get("id").and_then(semio_framework_value::DslValue::as_str).expect("exported pane id")).expect("exported pane is known");
        let expected = member.get("childId").and_then(semio_framework_value::DslValue::as_str).expect("exported model child id");
        assert_eq!(cad_pane_model(&snapshot, pane).expect("exported pane model is installed").child_id, expected);
    }
    for member in breps {
        let expected = member.get("childId").and_then(semio_framework_value::DslValue::as_str).expect("exported topology child id");
        assert!(snapshot.breps.iter().any(|child| child.child_id == expected), "{expected} is installed as a topology child");
    }
    plugin_runtime::plugin_acknowledge_document_archive_load(&runtime, 1, seq).await.unwrap();
    reactor::close(&runtime, state.as_ref(), &mut host, lifetime);
    host.retire_host().unwrap();
}

#[semio_framework_async_macros::async_test]
async fn spatial_export_of_the_whole_model_space_re_imports_through_the_spatial_archive_route() {
    reimport_forest_export(false, 330).await;
}

#[semio_framework_async_macros::async_test]
async fn spatial_export_of_the_selection_re_imports_through_the_spatial_archive_route() {
    reimport_forest_export(true, 331).await;
}
