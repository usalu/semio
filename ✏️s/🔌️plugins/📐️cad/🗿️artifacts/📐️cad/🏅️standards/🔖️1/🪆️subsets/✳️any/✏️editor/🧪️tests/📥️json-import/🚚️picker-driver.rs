//! 🚚️ The shell's side of the raw original-media picker over native reactor turns: issue the pick, then send its controls and pages.
use super::apps::SqliteApps;
use semio_framework::kernel::{CommandIngressStatus, CommandPageCursor, Effect, Event, FixedCommandPage, MountedUiActionOrigin, OriginalMediaControlEvent, OriginalMediaWireControl, OriginalMediaWireLoan, OriginalMediaWirePhase, OriginalMediaWireResult, RequestId, COMMAND_PAGE_MAXIMUM_BYTES, ORIGINAL_MEDIA_COMMAND_KIND};
use semio_framework_value::FromValue;
use semio_plugin::{artifact_app_laws::OriginalFixtureCaller, original_media::{OriginalMediaLoan, RawMediaIntent, issue::{issue_args, pending_picker_effect}}, plugin_runtime::PluginRuntime, reactor_turn_laws::{native_host_turn, native_host_turn_with_page, ReactorTurnState}, PluginApp};
use semio_plugin_instance_jobs::jobs_components::{HostEffectOwner, OwnedHostEffect};
use std::pin::Pin;

pub(super) const MAXIMUM: usize = 131_072;
const REQUEST: u64 = 116;

pub(super) fn issue(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, activation: u64, action_sequence: u64) -> OriginalMediaWireLoan {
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

pub(super) fn control(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, loan: &OriginalMediaWireLoan, sequence: u64, extent: u32, action: OriginalMediaWireControl, phase: OriginalMediaWirePhase) -> semio_framework::kernel::OriginalMediaWireAck {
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

pub(super) fn pages(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, loan: &OriginalMediaWireLoan, sequence: u64, bytes: &[u8]) {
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
