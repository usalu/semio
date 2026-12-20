//! 🧰️ Opens and retires the production CAD editor through real reactor receipts.
use super::cad_io_sqlite_snapshot::SqliteApps;
use semio_framework::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt, ActorInstanceLifetime, ActorInstanceOpenPurpose, ActorInstanceOpenRequest, AppInstanceId, Event};
use semio_plugin::{artifact_app_laws::OriginalFixtureCaller, plugin_runtime::PluginRuntime, reactor_turn_laws::{native_host_turn, ReactorTurnState}};
use std::pin::Pin;

pub(super) async fn open(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, maximum: usize) -> ActorInstanceLifetime {
    let bundle = semio_plugin::PluginBuilder::<_, SqliteApps>::new("cad").label(semio_plugin::LocalizedLabel::native("CAD", "CAD")).version("0.0.1").package_id("semio:cad").artifact(semio_s_artifact_cad_cad::declaration().unwrap()).editor::<semio_s_artifact_cad_cad_editor::CadPlayApp>(semio_s_artifact_cad_cad_editor::create_cad_app()).try_build().unwrap();
    semio_plugin::plugin_runtime::install_plugin_bundle(runtime, bundle);
    let open = Event::InstanceOpen { purpose: ActorInstanceOpenPurpose::Ordinary, request: ActorInstanceOpenRequest { activation_generation: 41, instance_id: 1, request_sequence: 8 }, app_id: AppInstanceId("s.cad.cad@1/*#editor".into()), actor: "folder-test".into(), config: Vec::new(), assets: Vec::new(), capabilities: Vec::new(), quotas: Default::default() };
    let mut turn = native_host_turn(runtime, state, Some(open), host);
    for _ in 0..maximum { if turn.lifecycle_receipt.is_some() { break; } turn = native_host_turn(runtime, state, None, host); }
    let captured = turn.lifecycle_receipt.expect("captured CAD instance");
    let Receipt::Captured { lifetime, .. } = captured else { panic!("expected captured instance") };
    native_host_turn(runtime, state, Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: captured })), host);
    for _ in 0..maximum {
        if !semio_plugin::plugin_runtime::plugin_store_constructor_pending(runtime, 1).await.unwrap() { break; }
        native_host_turn(runtime, state, None, host);
    }
    assert!(!semio_plugin::plugin_runtime::plugin_store_constructor_pending(runtime, 1).await.unwrap());
    lifetime
}

pub(super) fn close(runtime: &PluginRuntime<SqliteApps>, state: Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, lifetime: ActorInstanceLifetime) {
    let close = ActorInstanceCloseRequest { lifetime, request_sequence: 9 };
    let accepted = native_host_turn(runtime, state, Some(Event::InstanceClose(close)), host).lifecycle_receipt.expect("accepted close");
    assert!(matches!(accepted, Receipt::Accepted { .. }));
    native_host_turn(runtime, state, Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: accepted })), host);
    let mut retired = None;
    for _ in 0..OriginalFixtureCaller::maximum_close_turns() {
        let result = native_host_turn(runtime, state, None, host);
        if matches!(result.lifecycle_receipt, Some(Receipt::Retired { .. })) { retired = result.lifecycle_receipt; break; }
    }
    let retired = retired.expect("paid native instance retirement");
    for _ in 0..8 {
        native_host_turn(runtime, state, Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: retired })), host);
        if runtime.guest_lifetimes.borrow().get(1).is_none() { break; }
    }
    assert!(runtime.guest_lifetimes.borrow().get(1).is_none(), "final acknowledgement releases the instance owner");
    host.host_turn(|cx| semio_plugin::plugin_runtime::dispose_plugin_bundle_cold(runtime, cx)).expect("paid plugin definition retirement");
}
