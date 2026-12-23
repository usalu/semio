//! 🔤️ A handcrafted Generation2D Text graph through the registered Draw actor and native preview.
use semio_framework::{ViewModel, ViewWindowInstance};
use semio_framework_job::{Generation, OriginalJobFixtureCaller, allocate_operation_id};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::{App, EditorApp, PluginApp, VcsArtifactApp};
use semio_plugin::artifact_app_laws::{self as laws, PendingExtensionInvocation};
use semio_s_artifact_procedural_2d_editor::{create_generation2d_app, Generation2dPlayApp};
use std::sync::Arc;

type Mounted = VcsArtifactApp<EditorApp<Generation2dPlayApp>>;
const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 65536, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 30, ..TURN };
fn manifest() -> App { App { definition: create_generation2d_app(), examples: Vec::new() } }
fn views() -> (ViewModel, ViewModel) {
    let all = ViewModel { window_instances: vec![ViewWindowInstance { id: "flow-1".into(), window_kind_id: "generation2d-main".into() }, ViewWindowInstance { id: "preview-1".into(), window_kind_id: "generation2d-preview".into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    (all.for_window_instance("flow-1").unwrap(), all.for_window_instance("preview-1").unwrap())
}
struct DrawHost { bundle: semio_plugin::ExtensionBundle, caller: OriginalJobFixtureCaller, reads: Vec<serde_json::Value>, evaluations: usize }
impl DrawHost {
    fn new() -> Self {
        let mut caller = OriginalJobFixtureCaller::admit(allocate_operation_id(), Generation(1), STOCK, || Some(1000), 1500, 50_000_000);
        caller.bind_source_epoch(1); caller.retain_dispatch().expect("original Draw Source dispatch");
        Self { bundle: semio_s_plugin_flow_draw::extension_guest::bundle(), caller, reads: Vec::new(), evaluations: 0 }
    }
    fn serve(&mut self, invocation: &PendingExtensionInvocation) -> Result<Vec<u8>, semio_plugin::Fault> {
        assert_eq!(invocation.extension_id, "flow-extension-draw");
        assert!(matches!(invocation.capability.as_str(), "evaluate" | "readScene" | "readText" | "readTextCancel" | "evaluateCancel"), "unexpected Draw capability: {}", invocation.capability);
        for _ in 0..250_000 {
            let step = self.caller.refreshed_turn(TURN, |cx| self.bundle.invoke(&invocation.capability, invocation.request_json.as_bytes(), cx).map_err(Into::into)).expect("original registered Draw turn");
            if let Some(failure) = step.refusal { panic!("registered Draw capability refused: {failure:?}"); }
            if let Some(bytes) = step.payload {
                if invocation.capability == "evaluate" { self.evaluations += 1; }
                if invocation.capability == "readText" {
                    let value = pack::record::decode_value_record_body_exact(&bytes, 1, &pack::record::DecodeOptions::default().limits).expect("text reply Pack");
                    let json = semio_framework_pack_json::from_dsl_value(&value);
                    let reply: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&json)).expect("text reply JSON");
                    let request: serde_json::Value = serde_json::from_str(&invocation.request_json).expect("text request JSON");
                    for field in ["windowId", "windowKindId", "generation", "revision", "handle", "cancellationId"] {
                        assert_eq!(reply[field].as_str(), Some(request[field].as_str().expect("text request binding")), "text reply binding {field}");
                    }
                    self.reads.push(reply);
                }
                return Ok(bytes);
            }
        }
        panic!("registered Draw capability did not complete")
    }
    fn close(mut self) {
        self.bundle.begin_close();
        for _ in 0..250_000 {
            if self.bundle.terminal_is_empty() { break; }
            let demand = self.bundle.retirement_demands(TURN.maximum_copy_bytes).expect("Draw bundle close quote");
            let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes.max(TURN.maximum_copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1), ..TURN };
            self.caller.turn(grant, |cx| self.bundle.close_step(cx)).expect("Draw bundle close");
        }
        assert!(self.bundle.terminal_is_empty()); let stock = self.caller.stock(); self.caller.retire(stock);
    }
}
async fn drive(app: &mut Mounted, view: &ViewModel, cx: &mut semio_framework_job::StepContext<'_>, draw: &mut DrawHost) {
    let meta = semio_plugin::ActionMeta { view_state: Some(Arc::new(view.clone())), ..laws::meta("local") }; let mut effects = Vec::new();
    for _ in 0..100_000 {
        laws::fixture_succeed_event_stock(cx, laws::OriginalFixtureCaller::event_stock()).expect("fresh host stock");
        effects.extend(laws::fixture_pending_effects(app, Some(view)).await.expect("pending effects").unwrap_or_default());
        if app.has_pending_typed_operations() { effects.extend(laws::settle_registered_typed_operation(app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), cx).await.expect("settle typed operation").effects); }
        let settled = laws::settle_extension_invocations(app, meta.instance_id, &meta, &mut |pending| draw.serve(pending), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), cx).await.expect("registered Draw round trip");
        effects.extend(settled.effects);
        let actions: Vec<_> = std::mem::take(&mut effects).into_iter().filter_map(|effect| match effect { semio_plugin::Effect::DispatchAction { action, args, delay_ms: 0, .. } => Some((action, args)), _ => None }).collect();
        let state = app.tool_run_presence().map(|presence| presence.state.wire_name().to_owned());
        let preview_answered = draw.reads.iter().any(|reply| reply["kind"] == "readTextResult" && reply["windowId"] == "preview-1" && reply["windowKindId"] == "generation2d-preview");
        if preview_answered && actions.is_empty() && settled.answered == 0 && !app.has_pending_typed_operations() && state.as_deref().is_none_or(|value| matches!(value, "complete" | "aborted" | "faulted" | "finalized")) { return; }
        for (action, args) in actions {
            if semio_plugin::is_tool_run_action_id(&action) { laws::dispatch_fixture_action(app, &action, args, &meta, &mut laws::fixture_identity(), cx, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("run action"); continue; }
            let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: app.app_id().await.to_string() }, command_id: action };
            laws::dispatch_fixture_command(app, &address, args, None, &meta, &mut laws::fixture_identity(), cx, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("preview command");
            effects.extend(laws::settle_registered_typed_operation(app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), cx).await.expect("preview publication").effects);
        }
    }
    panic!("mounted text preview did not settle through readText")
}
#[semio_framework_async_macros::async_test]
async fn authored_text_graph_reaches_registered_preview_canvas() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔐️scene-read/📝️text/🧪️tests/🔣️.json")).unwrap();
    let manifest_json = semio_s_plugin_flow_draw::extension_manifest_json();
    let manifest_value: serde_json::Value = serde_json::from_str(&manifest_json).unwrap();
    semio_os_flow::install_flow_extension_manifest("flow-extension-draw", &manifest_json).expect("Draw contribution");
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = laws::new_app_with_registry::<EditorApp<Generation2dPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity()).await;
    app.bind_instance_id(1).await;
    let mut files = app.document_text().await.expect("original document text");
    files.dsl = include_str!("🗣️.dsl.semio").to_owned();
    laws::load_document_text(&mut app, &files, &mut laws::fixture_identity(), scope.cx()).await.expect("load authored Text graph");
    if let Some(output) = std::env::var_os("SEMIO_G2D_TEXT_ARCHIVE_OUT") {
        let archive = PluginApp::document_archive(&mut app).await.expect("export authored Text archive");
        let bytes = semio_os_kernel::os_spr::encode_document_archive_bytes(&archive).expect("encode authored Text archive");
        std::fs::write(output, bytes).expect("write authored Text archive");
    }
    let (flow, preview) = views(); let mut draw = DrawHost::new();
    drive(&mut app, &flow, scope.cx(), &mut draw).await;
    assert!(draw.evaluations > 0 && !draw.reads.is_empty());
    let expected = fixture["text"]["content"].as_str().unwrap();
    let reply = draw.reads.iter().find(|reply| reply["kind"] == "readTextResult" && reply["windowId"] == "preview-1" && reply["windowKindId"] == "generation2d-preview" && reply["text"]["content"] == expected && reply["text"]["family"] == "Noto Emoji" && reply["text"]["transform"] == serde_json::json!([2.0, 0.0, 0.0, 3.0, 10.0, 18.0])).expect("registered transformed Text reply for the mounted preview window");
    let handle = reply["handle"].as_str().expect("reply handle");
    semio_os_flow::dispose_drawing(handle);
    assert!(semio_os_flow::render_scene_json(handle).contains("error"), "the local fallback no longer owns this handle");
    let rendered = laws::render_registered_fixture_app(&mut app, "generation2d.play.preview", &preview, scope.cx()).await.expect("render native preview window");
    let scene: semio_plugin::Canvas2dScene = laws::decode_fixture_scene_with_lanes(&rendered).expect("assembled canvas scene");
    let layers: serde_json::Value = serde_json::from_str(&scene.layers_json).expect("canvas layer JSON");
    let layer = layers.as_array().unwrap().iter().find(|layer| layer["text"]["content"] == expected && layer["transform"] == serde_json::json!([2.0, 0.0, 0.0, 3.0, 10.0, 18.0])).expect("painted authored text layer from retained reply");
    assert_eq!(layer["text"]["fontFamily"], "Noto Emoji"); assert_eq!(layer["text"]["size"], 14.0);
    assert_eq!(layer["x"], 10.0); assert_eq!(layer["y"], 6.0);
    assert_eq!(layer["transform"], serde_json::json!([2.0, 0.0, 0.0, 3.0, 10.0, 18.0]));
    laws::close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("close mounted app");
    draw.close();
    semio_os_flow::uninstall_flow_extension(manifest_value["id"].as_str().unwrap()).expect("remove Draw contribution");
}
