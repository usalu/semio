//! 🎟️ Exercises CAD's actual mounted raw picker and typed completion over native reactor turns.
use super::{apps::SqliteApps, reactor};
use semio_framework::kernel::{CommandIngressStatus, CommandPageCursor, Effect, Event, FixedCommandPage, MountedUiActionOrigin, OriginalMediaControlEvent, OriginalMediaWireControl, OriginalMediaWireLoan, OriginalMediaWirePhase, OriginalMediaWireResult, RequestId, COMMAND_PAGE_MAXIMUM_BYTES, ORIGINAL_MEDIA_COMMAND_KIND};
use semio_framework_value::FromValue;
use semio_plugin::{artifact_app_laws::{FixtureUiArena, OriginalFixtureCaller}, original_media::{OriginalMediaLoan, RawMediaIntent, issue::{issue_args, pending_picker_effect}}, plugin_runtime::{self, PluginRuntime}, reactor_turn_laws::{native_host_turn, native_host_turn_with_page, ReactorTurnState}, MountedOwnerPolicyV1, PluginApp};
use semio_plugin_instance_jobs::jobs_components::{HostEffectOwner, OwnedHostEffect};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_model, CadPaneId, CadSnapshot};
use std::pin::Pin;

const MAXIMUM: usize = 131_072;
const REQUEST: u64 = 116;

fn issue(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, activation: u64, action_sequence: u64) -> OriginalMediaWireLoan {
    let cell = runtime.instances.borrow().get(1).expect("mounted CAD instance").clone();
    host.host_turn(|cx| {
        if cx.original_source_epoch().is_none() { cx.bind_original_source_epoch(1)?; }
        let mut mounted = cell.instance.try_lock().expect("available CAD actor");
        let (document, revision) = mounted.app.original_media_live_document().expect("live CAD identity");
        let loan = OriginalMediaLoan { operation_id: REQUEST, generation: cx.generation().0, instance_id: 1, document_id: &document, base_revision: &revision };
        let mut intent = None;
        if !RawMediaIntent::issue(loan, [0; 8], ORIGINAL_MEDIA_COMMAND_KIND, 8 * 1024 * 1024, &mut intent, cx)? { return Err(semio_framework_value::ValueError::invariant("picker intent did not receive its grant").into()); }
        let args = issue_args(intent.as_ref().unwrap(), cx)?.ok_or_else(|| semio_framework_value::ValueError::invariant("picker intent did not produce arguments"))?;
        let marked = Effect::RequestFileOpen { req: RequestId(REQUEST), accept: "application/json".into(), read_as: Some("bytes".into()), import_action: "import-media".into(), args: Some(args), multiple: false, max_file_bytes: Some(8 * 1024 * 1024) };
        let SqliteApps::Editor(app) = &mut mounted.app else { panic!("expected mounted CAD editor") };
        app.tools.typed_effect_outbox.push(OwnedHostEffect { effect: marked, owner: HostEffectOwner::Mounted { origin: Some(MountedUiActionOrigin { activation_generation: activation, action_sequence }), operation: REQUEST, generation: cx.generation().0, instance: 1 } }).expect("picker outbox capacity");
        Ok(())
    }).expect("funded mounted picker");
    for _ in 0..MAXIMUM {
        let turn = native_host_turn(runtime, state, None, host);
        for effect in turn.effects {
            assert!(!pending_picker_effect(&effect), "private marker cannot cross the host boundary");
            if let Effect::RequestFileOpen { req, args: Some(args), .. } = effect {
                if req.0 == REQUEST {
                    return OriginalMediaWireLoan::from_value(args.get("originalMedia").and_then(|value| value.get("loan")).expect("issued original loan").clone()).expect("typed original loan");
                }
            }
        }
    }
    panic!("mounted picker was not issued")
}

fn control(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, loan: &OriginalMediaWireLoan, sequence: u64, extent: u32, action: OriginalMediaWireControl, phase: OriginalMediaWirePhase) -> semio_framework::kernel::OriginalMediaWireAck {
    let event = Event::OriginalMediaControl(OriginalMediaControlEvent { loan: loan.clone(), owner: u64::from(loan.instance_id), seq: sequence, kind: ORIGINAL_MEDIA_COMMAND_KIND, extent, control: action });
    let mut offer = true;
    for _ in 0..MAXIMUM {
        let turn = native_host_turn(runtime, state, offer.then(|| event.clone()), host);
        offer = false;
        if let CommandIngressStatus::OriginalMediaAck(ack) = turn.command_ingress {
            assert_eq!((&ack.loan, ack.owner, ack.seq, ack.extent), (loan, u64::from(loan.instance_id), sequence, extent));
            if ack.phase != phase {
                assert_eq!(ack.result, OriginalMediaWireResult::Pending, "another picker phase settled while this control was active");
                continue;
            }
            match ack.result {
                OriginalMediaWireResult::Accepted => return ack,
                OriginalMediaWireResult::Retry => offer = true,
                OriginalMediaWireResult::Pending => {},
                other => panic!("picker control refused: {other:?}"),
            }
        }
    }
    panic!("picker control did not settle")
}

fn pages(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, loan: &OriginalMediaWireLoan, sequence: u64, bytes: &[u8]) {
    let generation = u64::from_str_radix(&loan.generation, 16).expect("loan generation");
    let count = bytes.len().div_ceil(COMMAND_PAGE_MAXIMUM_BYTES);
    for (index, chunk) in bytes.chunks(COMMAND_PAGE_MAXIMUM_BYTES).enumerate() {
        let cursor = CommandPageCursor { owner: u64::from(loan.instance_id), generation, command_index: 0, command_count: 1, instance: loan.instance_id, seq: sequence, kind: ORIGINAL_MEDIA_COMMAND_KIND, page_index: index as u32, page_count: count as u32, item_count: 1, metadata: bytes.len() as u32 };
        let mut page = Some((cursor.clone(), FixedCommandPage::try_copy_from(chunk).expect("bounded source page")));
        let mut accepted = false;
        for _ in 0..MAXIMUM {
            let turn = native_host_turn_with_page(runtime, state, None, &mut page, host);
            match turn.command_ingress {
                CommandIngressStatus::OriginalMediaAck(ack) if ack.phase == OriginalMediaWirePhase::Page && ack.page_index == Some(index as u32) => {
                    match ack.result {
                        OriginalMediaWireResult::Accepted => { assert!(page.is_none(), "accepted page must transfer its original owner"); accepted = true; break; },
                        OriginalMediaWireResult::Pending => {},
                        OriginalMediaWireResult::Retry => if page.is_none() { page = Some((cursor.clone(), FixedCommandPage::try_copy_from(chunk).expect("bounded retry page"))); },
                        other => panic!("picker page refused: {other:?}"),
                    }
                }
                CommandIngressStatus::Backpressure(back) if back == cursor => {
                    if page.is_none() { page = Some((cursor.clone(), FixedCommandPage::try_copy_from(chunk).expect("bounded backpressure retry"))); }
                }
                _ => {}
            }
        }
        assert!(accepted, "picker page must be acknowledged");
    }
}

fn complete_with_archive(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, loan: &OriginalMediaWireLoan, sequence: u64, extent: u32, require_armed: bool) -> (semio_framework::kernel::OriginalMediaWireAck, u64) {
    let event = Event::OriginalMediaControl(OriginalMediaControlEvent { loan: loan.clone(), owner: u64::from(loan.instance_id), seq: sequence, kind: ORIGINAL_MEDIA_COMMAND_KIND, extent, control: OriginalMediaWireControl::Complete });
    let mut offer = true;
    let mut operation = None;
    let mut armed = false;
    let (base_revision, base_witness) = {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        (app.stores.store.content_revision_now(), app.document_witness_state().expect("mounted CAD witness"))
    };
    for _ in 0..MAXIMUM {
        let turn = native_host_turn(runtime, state, offer.then(|| event.clone()), host);
        offer = false;
        {
            let instances = runtime.instances.borrow();
            let instance = instances.get(1).unwrap().host_instance().unwrap();
            let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
            if let Some((id, load)) = (0..64).find_map(|index| app.ingest.document_archive_loads.entry(index)) {
                if let Some(previous) = operation { assert_eq!(previous, *id, "one picker owns one archive operation"); }
                operation = Some(*id);
                if let (Some(authority), Some(handle)) = (load.mounted_archive, load.replacement) {
                    if let Some(replacement) = app.ingest.store_replacement_jobs.get(handle.operation.0) {
                        if replacement.mounted_archive == Some(authority) {
                            let picker = app.media.original_picker.as_ref().expect("armed picker retains its source");
                            assert_eq!((authority.0, authority.1, authority.3), (picker.mount_id.expect("mounted picker operation"), *id, picker.source));
                            assert_eq!((authority.2, authority.4), (base_revision, base_witness));
                            assert_eq!((replacement.operation, replacement.generation), (handle.operation, handle.generation));
                            armed = true;
                        }
                    }
                }
            }
        }
        if let CommandIngressStatus::OriginalMediaAck(ack) = turn.command_ingress {
            assert_eq!((&ack.loan, ack.owner, ack.seq, ack.extent, ack.phase), (loan, u64::from(loan.instance_id), sequence, extent, OriginalMediaWirePhase::Complete));
            match ack.result {
                OriginalMediaWireResult::Accepted => {
                    assert!(!require_armed || armed, "the exact mounted archive authority must arm its linked replacement before Ready");
                    return (ack, operation.expect("published picker exposed its actual archive owner"));
                },
                OriginalMediaWireResult::Retry => offer = true,
                OriginalMediaWireResult::Pending => {},
                other => panic!("picker completion refused: {other:?}"),
            }
        }
    }
    panic!("picker completion did not settle")
}

#[semio_framework_async_macros::async_test]
async fn mounted_cad_picker_cancels_then_publishes_spatial_archive_with_exact_receipt() {
    use pack::snapshot::ArtifactPack;
    let _arena = FixtureUiArena::admit();
    let mut host = OriginalFixtureCaller::admit().unwrap();
    let runtime = PluginRuntime::<SqliteApps>::new(MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
    let state = std::pin::pin!(ReactorTurnState::new());
    let lifetime = reactor::open(&runtime, state.as_ref(), &mut host, MAXIMUM).await;
    let before = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let before_members = {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        (app.child_store("shapeModel", "shape-original").await.is_some(), app.child_store("breps", "topology-a").await.is_some())
    };
    let input = include_bytes!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗺️spatial/🧪️tests/🧫️fixtures/🔣️.json");
    let loan = issue(&runtime, state.as_ref(), &mut host, lifetime.activation_generation, 7);
    let extent = input.len() as u32;
    control(&runtime, state.as_ref(), &mut host, &loan, 701, extent, OriginalMediaWireControl::Begin { name: "scene.spatial.json".into(), media_type: "application/json".into() }, OriginalMediaWirePhase::Begin);
    pages(&runtime, state.as_ref(), &mut host, &loan, 701, input);
    let cancelled = control(&runtime, state.as_ref(), &mut host, &loan, 701, extent, OriginalMediaWireControl::Cancel, OriginalMediaWirePhase::Cancel);
    assert!(cancelled.commit.is_none(), "cancelled picker cannot report a commit");
    let after_cancel = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    assert_eq!((&before.pack, &before.spr), (&after_cancel.pack, &after_cancel.spr));
    {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        assert_eq!((app.child_store("shapeModel", "shape-original").await.is_some(), app.child_store("breps", "topology-a").await.is_some()), before_members);
    }
    let loan = issue(&runtime, state.as_ref(), &mut host, lifetime.activation_generation, 8);
    control(&runtime, state.as_ref(), &mut host, &loan, 702, extent, OriginalMediaWireControl::Begin { name: "scene.spatial.json".into(), media_type: "application/json".into() }, OriginalMediaWirePhase::Begin);
    pages(&runtime, state.as_ref(), &mut host, &loan, 702, input);
    let complete = Event::OriginalMediaControl(OriginalMediaControlEvent { loan: loan.clone(), owner: u64::from(loan.instance_id), seq: 702, kind: ORIGINAL_MEDIA_COMMAND_KIND, extent, control: OriginalMediaWireControl::Complete });
    let mut offer = true;
    let mut admitted = false;
    for _ in 0..MAXIMUM {
        let turn = native_host_turn(&runtime, state.as_ref(), offer.then(|| complete.clone()), &mut host);
        offer = false;
        if let CommandIngressStatus::OriginalMediaAck(ack) = turn.command_ingress {
            if ack.phase == OriginalMediaWirePhase::Complete {
                match ack.result { OriginalMediaWireResult::Retry => offer = true, OriginalMediaWireResult::Pending => {}, other => panic!("archive finished before cancellation witness: {other:?}") }
            }
        }
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        if let Some((id, _)) = (0..64).find_map(|index| app.ingest.document_archive_loads.entry(index)) {
            assert!(app.tools.operation_progress_snapshot().iter().any(|progress| progress.operation_id == *id), "the active archive remains visible as a cancellable operation");
            admitted = true;
            break;
        }
    }
    assert!(admitted, "picker must transfer the actual archive before cancellation");
    let cancelled = control(&runtime, state.as_ref(), &mut host, &loan, 702, extent, OriginalMediaWireControl::Cancel, OriginalMediaWirePhase::Cancel);
    assert!(cancelled.commit.is_none(), "cancelled admitted archive cannot report a commit");
    let after_admitted_cancel = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    assert_eq!((&before.pack, &before.spr), (&after_admitted_cancel.pack, &after_admitted_cancel.spr));
    {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        assert_eq!((app.child_store("shapeModel", "shape-original").await.is_some(), app.child_store("breps", "topology-a").await.is_some()), before_members);
    }
    let loan = issue(&runtime, state.as_ref(), &mut host, lifetime.activation_generation, 9);
    control(&runtime, state.as_ref(), &mut host, &loan, 703, extent, OriginalMediaWireControl::Begin { name: "scene.spatial.json".into(), media_type: "application/json".into() }, OriginalMediaWirePhase::Begin);
    pages(&runtime, state.as_ref(), &mut host, &loan, 703, input);
    let (accepted, archive_operation) = complete_with_archive(&runtime, state.as_ref(), &mut host, &loan, 703, extent, false);
    let commit = accepted.commit.expect("published picker has its actual store receipt");
    assert_eq!(commit.operation, archive_operation, "picker receipt names its actual mounted archive operation");
    let result = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let snapshot = CadSnapshot::decode_pack(&result.pack).unwrap();
    assert_eq!(cad_pane_model(&snapshot, CadPaneId::Shape).unwrap().child_id, "shape-original");
    assert_eq!(snapshot.breps[0].child_id, "topology-a");
    let sqlite = super::apps::file(&snapshot);
    let script = r#"import{Database}from'bun:sqlite';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));const model=db.query("SELECT child_id FROM cad_model_child WHERE slot='shapeModel'").get();const brep=db.query('SELECT child_id FROM cad_brep_child ORDER BY ordinal LIMIT 1').get();await Bun.write(Bun.stdout,JSON.stringify([model.child_id,brep.child_id]));db.close()"#;
    let independently_read: Vec<String> = serde_json::from_slice(&super::apps::oracle(script, &sqlite)).unwrap();
    assert_eq!(independently_read, ["shape-original", "topology-a"]);
    {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        assert_eq!(commit.revision, u64::from_be_bytes(app.stores.store.content_revision_now()[..8].try_into().unwrap()));
        assert!(app.child_store("shapeModel", "shape-original").await.is_some());
        assert!(app.child_store("breps", "topology-a").await.is_some());
    }
    let empty = include_bytes!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗺️spatial/🧪️tests/🧫️fixtures/🫙️empty.json");
    let empty_extent = empty.len() as u32;
    let loan = issue(&runtime, state.as_ref(), &mut host, lifetime.activation_generation, 10);
    control(&runtime, state.as_ref(), &mut host, &loan, 704, empty_extent, OriginalMediaWireControl::Begin { name: "empty.spatial.json".into(), media_type: "application/json".into() }, OriginalMediaWirePhase::Begin);
    pages(&runtime, state.as_ref(), &mut host, &loan, 704, empty);
    let (accepted, operation) = complete_with_archive(&runtime, state.as_ref(), &mut host, &loan, 704, empty_extent, true);
    let commit = accepted.commit.expect("empty archive publishes its actual store receipt");
    assert_eq!(commit.operation, operation);
    let result = plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let snapshot = CadSnapshot::decode_pack(&result.pack).unwrap();
    assert!(snapshot.shape_model.is_none() && snapshot.building_model.is_none() && snapshot.energy_model.is_none() && snapshot.structure_classic_model.is_none());
    assert!(snapshot.drawings.is_empty() && snapshot.breps.is_empty());
    {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        assert_eq!(commit.revision, u64::from_be_bytes(app.stores.store.content_revision_now()[..8].try_into().unwrap()));
        assert!(app.child_store("shapeModel", "shape-original").await.is_none());
        assert!(app.child_store("breps", "topology-a").await.is_none());
    }
    reactor::close(&runtime, state.as_ref(), &mut host, lifetime);
    host.retire_host().unwrap();
}
