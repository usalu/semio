//! 🗺️ Real GIS guest projection capture through the native sequenced command channel.
use super::*;
use semio_os_mcp_catalog::plugin_paths_and_descriptor::{find_plugin_entry, find_repo_root, load_plugin_model_descriptor, load_plugin_registry, resolve_plugin_wasm_path};
use semio_os_mcp_port::channel_port::ArtifactChannel;

fn issue(channel: &mut PluginArtifactChannel, scope: &ActivationScope, make: impl FnOnce(u64) -> store::AppCommand) -> store::AppFrame {
    assert!(scope.deadline.is_some_and(|deadline| std::time::Instant::now() < deadline), "GIS projection law exceeded its shared deadline");
    let seq = channel.take_seq();
    channel.exchange_sequenced_scoped(PluginArtifactChannel::FIRST_GUEST_INSTANCE, &make(seq), seq, scope).expect("guest command settles")
}

#[test]
#[ignore = "requires a published GIS component"]
fn gis_projection_capture_acknowledgement_and_cancellation_on_real_guest() {
    let law: serde_json::Value = serde_json::from_str(include_str!("projection-gis.json")).expect("projection lifecycle fixture");
    let scope = ActivationScope::detached().with_deadline(std::time::Instant::now() + std::time::Duration::from_secs(law["maximumSeconds"].as_u64().unwrap()));
    let root = find_repo_root().expect("repository root");
    let plugin = law["pluginId"].as_str().unwrap(); let app_id = law["appId"].as_str().unwrap();
    let registry = load_plugin_registry(&root).expect("native plugin registry");
    let entry = find_plugin_entry(&registry, plugin).expect("GIS registry entry").clone();
    let descriptor = load_plugin_model_descriptor(&root, &entry).expect("published GIS descriptor");
    assert!(descriptor.manifest.apps.iter().any(|app| app.id == app_id), "GIS map editor is published");
    let config = root.join("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎚️config");
    let driver = serde_json::from_slice(&std::fs::read(config.join("🏛️host-driver-policy.json")).expect("host driver policy")).expect("host driver policy JSON");
    let operation = serde_json::from_slice(&std::fs::read(config.join("💡️host-operation-policy.json")).expect("host operation policy")).expect("host operation policy JSON");
    let runtime = shared_plugin_runtime().expect("native plugin runtime");
    let wasm = resolve_plugin_wasm_path(&root, &entry).expect("published GIS component");
    let compiled = scoped_compiled_component(runtime.as_ref(), plugin, ComponentBytes::File(&wasm), &scope).expect("compile published GIS component");
    let app_ref = semio_framework::AppRef { plugin_id: plugin.into(), app_id: app_id.into() };
    let mut channel = PluginArtifactChannel::from_compiled(runtime, compiled, plugin.into(), descriptor, app_ref, "agent:gis-projection-law".into(), driver, operation);
    let instance = PluginArtifactChannel::FIRST_GUEST_INSTANCE; channel.activate(instance, &scope).expect("real GIS guest activates");
    let reference = match issue(&mut channel, &scope, |seq| store::AppCommand::ReadDocument { seq }) {
        store::AppFrame::Document { pack, .. } => pack, other => panic!("expected GIS document, got {other:?}"),
    };
    let receipt: [u8; 32] = serde_json::from_value(law["firstReceipt"].clone()).unwrap();
    let second_receipt: [u8; 32] = serde_json::from_value(law["secondReceipt"].clone()).unwrap();
    assert_ne!(receipt, second_receipt);
    let maximum = law["maximumBytes"].as_u64().unwrap(); let page_size = law["pageBytes"].as_u64().unwrap() as u32;
    let mut capture = 0;
    let begin = issue(&mut channel, &scope, |seq| { capture = seq; store::AppCommand::BeginProjectionCapture { seq, receipt, maximum_bytes: maximum } });
    assert!(matches!(&begin, store::AppFrame::Done { in_reply_to } if *in_reply_to == capture), "begin returned {begin:?}");
    let early = issue(&mut channel, &scope, |seq| store::AppCommand::AcknowledgeProjectionCapture { seq, operation: capture });
    assert!(matches!(&early, store::AppFrame::Error { .. }), "early ACK must refuse: {early:?}");
    let mut ready = None;
    for _ in 0..law["maximumPolls"].as_u64().unwrap() {
        match issue(&mut channel, &scope, |seq| store::AppCommand::PollProjectionCapture { seq, operation: capture }) {
            store::AppFrame::ProjectionCaptureStatus { operation, state: 2, total, receipt: actual, .. } => { assert_eq!(operation, capture); assert_eq!(actual.as_slice(), receipt.as_slice()); ready = Some(total); break; }
            store::AppFrame::ProjectionCaptureStatus { operation, state: 0 | 1, .. } => assert_eq!(operation, capture),
            other => panic!("projection poll refused: {other:?}"),
        }
    }
    let total = ready.expect("GIS projection reaches Ready"); assert!(total > 0 && total <= maximum);
    let mut bytes = Vec::new();
    loop {
        let offset = bytes.len() as u64;
        match issue(&mut channel, &scope, |seq| store::AppCommand::ReadProjectionCapturePage { seq, operation: capture, offset, maximum_bytes: page_size }) {
            store::AppFrame::ProjectionCapturePage { operation, offset: actual, data, terminal, .. } => {
                assert_eq!((operation, actual), (capture, offset)); assert!(!data.is_empty() || terminal); bytes.extend_from_slice(&data);
                if terminal { break; }
                assert!((bytes.len() as u64) < total, "page stream exceeded its declared total");
            }
            other => panic!("projection page refused: {other:?}"),
        }
    }
    assert_eq!(bytes.len() as u64, total); assert_eq!(bytes, reference, "projection Pack must match the unedited GIS genesis");
    assert!(matches!(issue(&mut channel, &scope, |seq| store::AppCommand::AcknowledgeProjectionCapture { seq, operation: capture }), store::AppFrame::Done { .. }), "paid ACK closes the first capture");
    let mut second = 0;
    assert!(matches!(issue(&mut channel, &scope, |seq| { second = seq; store::AppCommand::BeginProjectionCapture { seq, receipt: second_receipt, maximum_bytes: maximum } }), store::AppFrame::Done { .. }));
    assert_ne!(second, capture);
    assert!(matches!(issue(&mut channel, &scope, |seq| store::AppCommand::CancelProjectionCapture { seq, operation: second }), store::AppFrame::Done { .. }), "paid cancellation closes the second capture");
    channel.discard_instance(instance);
    assert!(!channel.instances.contains_key(&instance), "guest Source must retire after both captures");
}
