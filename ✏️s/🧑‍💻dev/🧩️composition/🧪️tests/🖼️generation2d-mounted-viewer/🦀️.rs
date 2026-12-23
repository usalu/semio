//! 👁️ A mounted 2D viewer evaluates the bundled demo with the real Draw extension and retires.
use semio_framework::{ViewModel, ViewWindowInstance};
use semio_framework_job::{Generation, OriginalJobFixtureCaller, allocate_operation_id};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::{App, PluginApp, ViewerApp, VcsArtifactApp};
use semio_plugin::artifact_app_laws::{self as laws, PendingExtensionInvocation};
use semio_s_artifact_procedural_2d_viewer::{create_generation2d_viewer, Generation2dViewer};
use std::sync::Arc;

type Mounted = VcsArtifactApp<ViewerApp<Generation2dViewer>>;
const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 65536, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 30, ..TURN };
fn manifest() -> App { App { definition: create_generation2d_viewer(), examples: Vec::new() } }
fn view() -> ViewModel {
    let view = ViewModel { window_instances: vec![ViewWindowInstance { id: "preview-1".into(), window_kind_id: "generation2d-view-preview".into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    view.for_window_instance("preview-1").unwrap()
}

struct DrawHost { bundle:semio_plugin::ExtensionBundle, caller:OriginalJobFixtureCaller, evaluations:usize, pages:usize }
impl DrawHost {
 fn new()->Self {
  let mut caller=OriginalJobFixtureCaller::admit(allocate_operation_id(),Generation(1),STOCK,||Some(1000),1500,50_000_000);
  caller.bind_source_epoch(1); caller.retain_dispatch().expect("original Draw Source dispatch");
  Self {bundle:semio_s_plugin_flow_draw::extension_guest::bundle(),caller, evaluations:0, pages:0}
 }
 fn serve(&mut self,invocation:&PendingExtensionInvocation)->Result<Vec<u8>,semio_plugin::Fault>{
  assert_eq!(invocation.extension_id,"flow-extension-draw"); assert!(matches!(invocation.capability.as_str(),"evaluate"|"readScene"),"unexpected Draw capability: {}",invocation.capability);
  for _ in 0..250_000 {
   let step=self.caller.refreshed_turn(TURN,|cx|self.bundle.invoke(&invocation.capability,invocation.request_json.as_bytes(),cx).map_err(Into::into)).expect("original registered Draw turn");
   if let Some(failure)=step.refusal {panic!("Draw extension refused: {failure:?}")}
   if let Some(bytes)=step.payload{
    if invocation.capability=="evaluate" { self.evaluations += 1; } else { self.pages += 1; }
    return Ok(bytes)
   }
  }
  panic!("Draw extension failed to publish its canonical reply")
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
async fn drive(app:&mut Mounted,view:&ViewModel,cx:&mut semio_framework_job::StepContext<'_>,draw:&mut DrawHost,initial:Vec<semio_plugin::Effect>){
 let meta=semio_plugin::ActionMeta {view_state:Some(Arc::new(view.clone())),..laws::meta("local")}; let mut effects=initial;
 for _ in 0..100_000 {
  laws::fixture_succeed_event_stock(cx,laws::OriginalFixtureCaller::event_stock()).expect("fresh host stock");
  effects.extend(laws::fixture_pending_effects(app,Some(view)).await.expect("pending effects").unwrap_or_default());
  if app.has_pending_typed_operations(){effects.extend(laws::settle_registered_typed_operation(app,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut laws::fixture_identity(),cx).await.expect("settle typed operation").effects);}
  let settled=laws::settle_extension_invocations(app,meta.instance_id,&meta,&mut |pending|draw.serve(pending),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut laws::fixture_identity(),cx).await.expect("Draw extension round trip");
  effects.extend(settled.effects);
  let actions:Vec<_>=std::mem::take(&mut effects).into_iter().filter_map(|effect|match effect {semio_plugin::Effect::DispatchAction{action,args,delay_ms:0,..}=>Some((action,args)),_=>None}).collect();
  let state=app.tool_run_presence().map(|presence|presence.state.wire_name().to_owned());
  if actions.is_empty() && settled.answered==0 && !app.has_pending_typed_operations() && state.as_deref().is_none_or(|s|matches!(s,"complete"|"aborted"|"faulted"|"finalized")){
   assert!(!matches!(state.as_deref(), Some("aborted" | "faulted")), "viewer preview run ended {state:?}");
   return
  }
  for (action,args) in actions {
   if semio_plugin::is_tool_run_action_id(&action){effects.extend(laws::dispatch_fixture_action(app,&action,args,&meta,&mut laws::fixture_identity(),cx,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("run action").requested_effects);continue}
   let address=semio_framework::manifest::CommandAddress {owner:semio_framework::manifest::CommandOwnerAddress::App {plugin_id:String::new(),app_id:app.app_id().await.to_string()},command_id:action};
   effects.extend(laws::dispatch_fixture_command(app,&address,args,None,&meta,&mut laws::fixture_identity(),cx,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("preview command").requested_effects);
   effects.extend(laws::settle_registered_typed_operation(app,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut laws::fixture_identity(),cx).await.expect("preview publication").effects);
  }
 }
 panic!("mounted preview did not settle")
}


fn is_rectangle(layer: &serde_json::Value, width: f64, height: f64) -> bool {
    let Some(segments) = layer["segments"].as_array() else { return false };
    let [start, right, bottom, left, close] = segments.as_slice() else { return false };
    let coordinates = |segment: &serde_json::Value| Some([segment["to"][0].as_f64()?, segment["to"][1].as_f64()?]);
    let Some([x, y]) = coordinates(start) else { return false };
    start["kind"] == "move"
        && close["kind"] == "close"
        && [right, bottom, left].into_iter().zip([[x + width, y], [x + width, y + height], [x, y + height]])
            .all(|(segment, expected)| segment["kind"] == "line" && coordinates(segment) == Some(expected))
}

#[semio_framework_async_macros::async_test]
async fn mounted_demo_viewer_evaluates_draws_and_closes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🖼️generation2d-mounted-svg/🔣️.json")).expect("shared geometry fixture");
    let manifest_json = semio_s_plugin_flow_draw::extension_manifest_json();
    let manifest_value: serde_json::Value = serde_json::from_str(&manifest_json).expect("Draw manifest");
    semio_os_flow::install_flow_extension_manifest("flow-extension-draw", &manifest_json).expect("Draw contribution");
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = laws::new_app_with_registry::<ViewerApp<Generation2dViewer>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity()).await;
    app.bind_instance_id(1).await;
    let view = view();
    let mut draw = DrawHost::new();
    drive(&mut app, &view, scope.cx(), &mut draw, Vec::new()).await;
    assert!(draw.evaluations > 0, "viewer must invoke the registered Draw operator");
    assert!(draw.pages > 0, "the viewer reads the drawing in pages from the Draw extension");
    let rendered = laws::render_registered_fixture_app(&mut app, "generation2d.view.preview", &view, scope.cx()).await.expect("mounted viewer render");
    let scene: semio_plugin::Canvas2dScene = laws::decode_fixture_scene_with_lanes(&rendered).expect("canvas scene");
    let layers: serde_json::Value = serde_json::from_str(&scene.layers_json).expect("drawing layers");
    let layers = layers.as_array().expect("layer array");
    assert!(!layers.is_empty(), "evaluated demo must produce geometry");
    let width = fixture["steps"][0]["width"].as_f64().unwrap();
    let height = fixture["height"].as_f64().unwrap();
    assert!(layers.iter().any(|layer| is_rectangle(layer, width, height)), "demo rectangle dimensions {width} x {height}: {layers:?}");
    laws::close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("close mounted viewer");
    draw.close();
    semio_os_flow::uninstall_flow_extension(manifest_value["id"].as_str().expect("Draw id")).expect("remove Draw contribution");
}
