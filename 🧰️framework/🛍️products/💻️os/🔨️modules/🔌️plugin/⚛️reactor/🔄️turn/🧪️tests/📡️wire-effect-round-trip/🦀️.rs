use semio_framework_value::ToValue;
use semio_plugin_reactor_turn::decode_wire_effect;
use semio_framework::kernel::{Effect, RequestId};

#[test]
fn request_file_open_survives_wire_effect_round_trip() {
    let effect = Effect::RequestFileOpen { max_file_bytes: None, req: RequestId(121), accept: "application/json,.json".into(), read_as: Some("text".into()), import_action: "importSnapshot".into(), multiple: false, args: None };
    let bytes = store::pack_rt::encode_wire_value(&effect.to_value());
    let decoded = decode_wire_effect(&bytes).expect("RequestFileOpen must survive the browser wire table");
    match decoded {
        Effect::RequestFileOpen { accept, read_as, import_action, multiple, .. } => {
            assert!(accept.contains("json"), "{accept}");
            assert_eq!(read_as.as_deref(), Some("text"));
            assert_eq!(import_action, "importSnapshot");
            assert!(!multiple);
        }
        other => panic!("wire dropped RequestFileOpen: {other:?}"),
    }
}

fn effect_wire_kind(effect: &Effect) -> &'static str {
    match effect {
        Effect::OpenWindow { .. } => "openWindow",
        Effect::CloseWindow { .. } => "closeWindow",
        Effect::Notify { .. } => "notify",
        Effect::ClipboardWrite { .. } => "clipboardWrite",
        Effect::RequestSync => "requestSync",
        Effect::Navigate { .. } => "navigate",
        Effect::LoadDocument { .. } => "loadDocument",
        Effect::LoadOperationDocument { .. } => "loadOperationDocument",
        Effect::OpenExternalUrl { .. } => "openExternalUrl",
        Effect::SetPanel { .. } => "setPanel",
        Effect::DownloadMediaExport { .. } => "downloadMediaExport",
        Effect::IconRenderExport { .. } => "iconRenderExport",
        Effect::VideoRenderExport { .. } => "videoRenderExport",
        Effect::RequestFileOpen { .. } => "requestFileOpen",
        Effect::RequestMediaFrames { .. } => "requestMediaFrames",
        Effect::SpawnPluginInstance { .. } => "spawnPluginInstance",
        Effect::OpenPluginInstance { .. } => "openPluginInstance",
        Effect::SetActiveUtility { .. } => "setActiveUtility",
        Effect::SetActiveTool { .. } => "setActiveTool",
        Effect::OpenDialog { .. } => "openDialog",
        Effect::DispatchAction { .. } => "dispatchAction",
        Effect::ReplayShellCommand { .. } => "replayShellCommand",
        Effect::InvokeExtension { .. } => "invokeExtension",
        Effect::SendMessage { .. } => "sendMessage",
        Effect::PublishEvent { .. } => "publishEvent",
        Effect::BlobWrite { .. } => "blobWrite",
        Effect::BlobLoad { .. } => "blobLoad",
        Effect::HttpRequest { .. } => "httpRequest",
        Effect::DocumentRead { .. } => "documentRead",
        Effect::DocumentWrite { .. } => "documentWrite",
        Effect::LinkResolve { .. } => "linkResolve",
        Effect::CurrentByteRange { .. } => "currentByteRange",
        Effect::DocumentOriginalOpen { .. } => "documentOriginalOpen",
        Effect::DocumentOriginalPoll { .. } => "documentOriginalPoll",
        Effect::DocumentOriginalRead { .. } => "documentOriginalRead",
        Effect::HostRequestCompletionAck { .. } => "hostRequestCompletionAck",
        Effect::DocumentOriginalClose { .. } => "documentOriginalClose",
        Effect::DocumentOriginalAbandon { .. } => "documentOriginalAbandon",
        Effect::DocumentOriginalUploadOpen { .. } => "documentOriginalUploadOpen",
        Effect::DocumentOriginalUploadPoll { .. } => "documentOriginalUploadPoll",
        Effect::DocumentOriginalUploadPage { .. } => "documentOriginalUploadPage",
        Effect::DocumentOriginalUploadCommit { .. } => "documentOriginalUploadCommit",
        Effect::DocumentOriginalUploadCancel { .. } => "documentOriginalUploadCancel",
        Effect::RegistryQuery { .. } => "registryQuery",
        Effect::IoCompose { .. } => "ioCompose",
        Effect::IoRun { .. } => "ioRun",
        Effect::CacheDerive { .. } => "cacheDerive",
        Effect::CacheRead { .. } => "cacheRead",
        Effect::SetTimer { .. } => "setTimer",
        Effect::SpawnJob { .. } => "spawnJob",
        Effect::CancelJob { .. } => "cancelJob",
        Effect::Respond { .. } => "respond",
        Effect::StorageRead { .. } => "storageRead",
        Effect::StorageWrite { .. } => "storageWrite",
        Effect::StorageDelete { .. } => "storageDelete",
        Effect::RequestCapability { .. } => "requestCapability",
        Effect::ReleaseCapability { .. } => "releaseCapability",
        Effect::Subscribe { .. } => "subscribe",
        Effect::Unsubscribe { .. } => "unsubscribe",
        Effect::RequestServiceOperation { .. } => "requestServiceOperation",
    }
}

fn all_effect_wire_fixtures() -> Vec<Effect> {
    use semio_framework::kernel::{
        ArtifactHandle, CapabilityId, CapabilityRequest, ClipboardFragment, IconRenderExportItem, JobPlacement, MessageEndpoint, RequestOutcome, VideoRenderProgram, VideoRenderRun, VideoRenderScene, WindowHandle, WindowKindId,
    };
    use semio_framework::{MediaClass, MediaForm, MediaType};
    let req = RequestId(7);
    let media = MediaType { class: MediaClass::Data, form: MediaForm::Value };
    vec![
        Effect::OpenWindow { req, kind: WindowKindId("main".into()), params: semio_framework_value::DslValue::Null },
        Effect::CloseWindow { window: WindowHandle(1) },
        Effect::Notify { message: "n".into() },
        Effect::ClipboardWrite { fragment: ClipboardFragment { schema: "s".into(), media_type: media.clone(), dsl_text: "{}".into(), pack_bytes: None, source_app: "a".into(), label: "l".into() } },
        Effect::RequestSync,
        Effect::Navigate { uri: "semio://x".into() },
        Effect::LoadDocument { pack: vec![1], spr: vec![2] },
        Effect::LoadOperationDocument { pack: vec![3], spr: vec![4], origin: semio_framework::kernel::HostEffectOrigin { receiver: 7, operation: u64::MAX.to_string(), generation: "9007199254740993".into(), sequence: 2, attempt: 1 } },
        Effect::OpenExternalUrl { url: "https://example.test".into() },
        Effect::SetPanel { panel_json: "{}".into() },
        Effect::DownloadMediaExport { filename: "a.bin".into(), mime_type: "application/octet-stream".into(), data: "AA==".into(), encoding: None },
        Effect::IconRenderExport { items: vec![IconRenderExportItem { filename: "i.png".into(), request: semio_framework_value::DslValue::Null }] },
        Effect::VideoRenderExport {
            filename: "v.mp4".into(),
            program: VideoRenderProgram {
                schema: semio_framework::kernel::VIDEO_RENDER_PROGRAM_SCHEMA.into(),
                width: 32,
                height: 16,
                fps: 30,
                background: [0.0, 0.0, 0.0, 1.0],
                paths: Vec::new(),
                images: Vec::new(),
                scenes: vec![VideoRenderScene::default()],
                timeline: vec![VideoRenderRun { scene: 0, frames: 1 }],
            },
        },
        Effect::RequestFileOpen { max_file_bytes: None, req, accept: "*".into(), read_as: None, import_action: "import".into(), multiple: false, args: None },
        Effect::RequestMediaFrames {
            req,
            accept: "video/*".into(),
            frame_action: "frame".into(),
            done_action: "done".into(),
            fallback_action: "fallback".into(),
            sample_stride: 0,
            max_frames: 0,
            max_long_edge_px: 0,
            fps_hint: 0.0,
            payload: None,
            args: None,
        },
        Effect::SpawnPluginInstance { req, plugin_id: "p".into(), app_id: "a".into(), os_instance_id: None, label: None, document_json: None },
        Effect::OpenPluginInstance { plugin_id: "p".into(), app_id: "a".into(), os_instance_id: Some("node-1".into()), document: Some(semio_framework::kernel::PluginDocumentTarget { document_id: "artifact-1".into(), schema: "artifact".into(), space_id: Some("space-1".into()) }) },
        Effect::SetActiveUtility { window_id: "w".into(), utility_id: "u".into() },
        Effect::SetActiveTool { tool_id: "t".into() },
        Effect::OpenDialog { req, dialog_id: "d".into(), args: None },
        Effect::DispatchAction { req, action: "act".into(), args: None, delay_ms: 0 },
        Effect::ReplayShellCommand { action_id: "panelTab".into(), args: None },
        Effect::invoke_extension(req, "ext".into(), "cap".into(), "{}".into()),
        Effect::SendMessage { target: MessageEndpoint::Topic { name: "t".into() }, payload: vec![1] , origin: None },
        Effect::PublishEvent { topic: "t".into(), payload: vec![1] },
        Effect::BlobWrite { req, media_type: media, bytes: vec![1] },
        Effect::BlobLoad { req, hash: "h".into() },
        Effect::HttpRequest { req, method: "GET".into(), url: "https://example.test".into(), headers: Vec::new(), body: None, stream: false },
        Effect::DocumentRead { req, doc: ArtifactHandle(1), lane: "main".into() },
        Effect::DocumentWrite { req, doc: ArtifactHandle(1), lane: "main".into(), ops: vec![1] },
        Effect::LinkResolve { req, link: "l".into() },
        Effect::CurrentByteRange { req, operation: 9, generation: 3, revision: [1; 32], url: format!("semio-blob:{}:16b", "a".repeat(64)), offset: 1, length: 4 },
        Effect::DocumentOriginalOpen { req, document_id:"doc".into(), link:"l".into(), expected_hash:vec![1;32] },
        Effect::DocumentOriginalPoll { req, owner:7 },
        Effect::DocumentOriginalRead { req, owner:7, offset:0, length:128 },
        Effect::HostRequestCompletionAck { req: semio_framework::kernel::HostRequestCompletionId(u64::MAX), accepted: false },
        Effect::DocumentOriginalClose { req, owner:7 },
        Effect::DocumentOriginalAbandon { req: semio_framework::kernel::HostRequestCompletionId(u64::MAX), open_req: semio_framework::kernel::HostRequestCompletionId(9007199254740993) },
        Effect::DocumentOriginalUploadOpen { req, document_id: "doc".into(), length: 1, media_type: "image/png".into() },
        Effect::DocumentOriginalUploadPoll { req, owner: 7 },
        Effect::DocumentOriginalUploadPage { req, owner: 7, offset: 0, bytes: vec![1] },
        Effect::DocumentOriginalUploadCommit { req, owner: 7 },
        Effect::DocumentOriginalUploadCancel { req, owner: 7 },
        Effect::RegistryQuery { req, kind: "k".into(), filter: None },
        Effect::IoCompose { req, key: "k".into(), sources: vec!["s".into()] },
        Effect::IoRun { req, source: "a@1/*".into(), target: "b@1/*".into(), payload: vec![1] },
        Effect::CacheDerive { req, engine_id: "e".into(), input: vec![1] },
        Effect::CacheRead { req, engine_id: "e".into(), key: "k".into() },
        Effect::SetTimer { id: 1, after_ms: 1, repeat: false },
        Effect::SpawnJob { job: 1, kind: "framework.reserved.tool".into(), input: vec![1], placement: JobPlacement::Isolated },
        Effect::CancelJob { job: 1 },
        Effect::Respond { req, result: RequestOutcome::Ok(vec![1]) },
        Effect::StorageRead { req, key: "k".into() },
        Effect::StorageWrite { req, key: "k".into(), bytes: vec![1] },
        Effect::StorageDelete { req, key: "k".into() },
        Effect::RequestCapability { req, capability: CapabilityRequest { id: CapabilityId("c".into()), scope: "s".into(), reason: "r".into(), optional: false } },
        Effect::ReleaseCapability { id: CapabilityId("c".into()) },
        Effect::Subscribe { topic: "t".into() },
        Effect::Unsubscribe { topic: "t".into() },
        Effect::RequestServiceOperation { owner: "alpha".into(), service_id: "alpha.document.compute".into(), action: "propose".into(), payload: semio_framework::DslValue::Object(Vec::new()) },
    ]
}

/// 🧪 W-G3 §8.21 — every `Effect` kind survives leftover `pack_rt` encode / `decode_wire_effect`.
/// A new variant that is not in `effect_wire_kind` fails compile; a fixture gap fails this count.
#[test]
fn every_effect_kind_survives_wire_effect_round_trip() {
    let fixtures = all_effect_wire_fixtures();
    let mut seen = std::collections::BTreeSet::new();
    for effect in &fixtures {
        let kind = effect_wire_kind(effect);
        assert!(seen.insert(kind), "duplicate wire-table fixture {kind}");
        let bytes = store::pack_rt::encode_wire_value(&effect.to_value());
        let decoded = decode_wire_effect(&bytes).unwrap_or_else(|_| panic!("wire table dropped {kind}"));
        assert_eq!(effect_wire_kind(&decoded), kind, "{kind} decoded as a different arm");
        if matches!(kind, "openPluginInstance" | "loadOperationDocument" | "hostRequestCompletionAck" | "documentOriginalAbandon") {
            assert_eq!(&decoded, effect);
        }
    }
    assert_eq!(seen.len(), fixtures.len(), "wire-table completeness fixtures must be unique");
    assert_eq!(fixtures.len(), 58, "every Effect kind must have a leftover wire-table fixture");
}

#[test]
fn host_request_completion_identity_is_exact_in_json() {
    let effect = Effect::HostRequestCompletionAck { req: semio_framework::kernel::HostRequestCompletionId(u64::MAX), accepted: false };
    let expected = serde_json::json!({"hostRequestCompletionAck":{"req":"18446744073709551615","accepted":false}});
    assert_eq!(serde_json::to_value(&effect).unwrap(), expected);
    assert_eq!(serde_json::from_value::<Effect>(expected).unwrap(), effect);
    for req in [serde_json::json!(9007199254740993_u64), serde_json::json!("0"), serde_json::json!("01"), serde_json::json!("18446744073709551616")] {
        assert!(serde_json::from_value::<Effect>(serde_json::json!({"hostRequestCompletionAck":{"req":req,"accepted":true}})).is_err());
    }
}

#[test]
fn typed_load_origin_matches_language_neutral_json() {
    let expected: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let effect = all_effect_wire_fixtures().into_iter().find(|effect| matches!(effect, Effect::LoadOperationDocument { .. })).unwrap();
    assert_eq!(serde_json::to_value(&effect).unwrap(), expected);
    assert_eq!(serde_json::from_value::<Effect>(expected).unwrap(), effect);
}

#[test]
fn backbone_origin_survives_effect_wire_round_trip() {
    let effect = Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Backbone { uri: "actor://same".into() }, payload: vec![0, 1, 255], origin: Some(semio_framework::kernel::BackboneEffectOrigin { operation: u64::MAX, admission_generation: 9_007_199_254_740_993, disposition: semio_framework::kernel::BackboneEffectDisposition::Message }) };
    let bytes = store::pack_rt::encode_wire_value(&effect.to_value());
    assert_eq!(decode_wire_effect(&bytes).unwrap(), effect);
}
