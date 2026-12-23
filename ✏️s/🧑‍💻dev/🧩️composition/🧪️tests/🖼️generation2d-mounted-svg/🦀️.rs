//! 🖼️ Mounted Demo edit, evaluation and segmented SVG publication.
use semio_framework::{ViewModel, ViewWindowInstance};
use semio_framework_job::{Generation, OriginalJobFixtureCaller, allocate_operation_id};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::{App, EditorApp, PluginApp, VcsArtifactApp};
use semio_plugin::artifact_app_laws::{self as laws, PendingExtensionInvocation};
use semio_s_artifact_procedural_2d_editor::{create_generation2d_app, Generation2dPlayApp};
use std::sync::Arc;

type Mounted = VcsArtifactApp<EditorApp<Generation2dPlayApp>>;
const TURN: RetainedCloneGrant=RetainedCloneGrant {maximum_items:256,maximum_copy_bytes:65536,maximum_capacity_bytes:256<<20,maximum_release_bytes:512<<20,maximum_depth:4096};
const STOCK: RetainedCloneGrant=RetainedCloneGrant {maximum_items:1_000_000,maximum_copy_bytes:1<<30,..TURN};

fn manifest()->App { App {definition:create_generation2d_app(),examples:Vec::new()} }
fn views()->ViewModel {
 let view=ViewModel {window_instances:vec![ViewWindowInstance{id:"flow-1".into(),window_kind_id:"generation2d-main".into()},ViewWindowInstance{id:"preview-1".into(),window_kind_id:"generation2d-preview".into()}],..ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native)};
 view.for_window_instance("flow-1").unwrap()
}

struct DrawHost { bundle:semio_plugin::ExtensionBundle, caller:OriginalJobFixtureCaller }
impl DrawHost {
 fn new()->Self {
  let mut caller=OriginalJobFixtureCaller::admit(allocate_operation_id(),Generation(1),STOCK,||Some(1000),1500,50_000_000);
  caller.bind_source_epoch(1); caller.retain_dispatch().expect("original Draw Source dispatch");
  Self {bundle:semio_s_plugin_flow_draw::extension_guest::bundle(),caller}
 }
 fn serve(&mut self,invocation:&PendingExtensionInvocation)->Result<Vec<u8>,semio_plugin::Fault>{
  assert_eq!(invocation.extension_id,"flow-extension-draw"); assert!(matches!(invocation.capability.as_str(),"evaluate"|"readScene"),"unexpected Draw capability: {}",invocation.capability);
  for _ in 0..250_000 {
   let step=self.caller.refreshed_turn(TURN,|cx|self.bundle.invoke(&invocation.capability,invocation.request_json.as_bytes(),cx).map_err(Into::into)).expect("original registered Draw turn");
   if let Some(failure)=step.refusal {panic!("Draw extension refused: {failure:?}")}
   if let Some(bytes)=step.payload{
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
  if actions.is_empty() && settled.answered==0 && !app.has_pending_typed_operations() && state.as_deref().is_none_or(|s|matches!(s,"complete"|"aborted"|"faulted"|"finalized")){return}
  for (action,args) in actions {
   if semio_plugin::is_tool_run_action_id(&action){laws::dispatch_fixture_action(app,&action,args,&meta,&mut laws::fixture_identity(),cx,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("run action");continue}
   let address=semio_framework::manifest::CommandAddress {owner:semio_framework::manifest::CommandOwnerAddress::App {plugin_id:String::new(),app_id:app.app_id().await.to_string()},command_id:action};
   laws::dispatch_fixture_command(app,&address,args,None,&meta,&mut laws::fixture_identity(),cx,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("preview command");
   effects.extend(laws::settle_registered_typed_operation(app,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut laws::fixture_identity(),cx).await.expect("preview publication").effects);
  }
 }
 panic!("mounted preview did not settle")
}

async fn export(app:&mut Mounted,meta:&semio_plugin::ActionMeta,fixture:&serde_json::Value,cx:&mut semio_framework_job::StepContext<'_>)->String{
 let command=&fixture["command"]; let download=&fixture["download"];
 let args=semio_framework_value::DslValue::from(command["args"].clone());
 let dispatched=laws::dispatch_fixture_action(app,command["id"].as_str().unwrap(),Some(args),meta,&mut laws::fixture_identity(),cx,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("dispatch exportDocument");
 let mut effects=dispatched.requested_effects;
 for _ in 0..100_000 {
  if effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::DownloadMediaExport{..})){break}
  effects.extend(laws::settle_registered_typed_operation(app,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut laws::fixture_identity(),cx).await.expect("settle exportDocument").effects);
 }
 let mut downloads=effects.into_iter().filter_map(|effect|match effect {semio_plugin::Effect::DownloadMediaExport{filename,mime_type,data,encoding}=>Some((filename,mime_type,data,encoding)),_=>None});
 let (filename,mime_type,data,encoding)=downloads.next().expect("exportDocument must emit its DownloadMediaExport");
 assert!(downloads.next().is_none(),"exactly one download");
 assert_eq!(download["effect"],"DownloadMediaExport"); assert_eq!(filename,download["filename"].as_str().unwrap()); assert_eq!(mime_type,download["mimeType"].as_str().unwrap()); assert_eq!(encoding,None);
 data
}

#[semio_framework_async_macros::async_test]
async fn committed_demo_history_exports_current_svg_bytes(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let declaration=create_generation2d_app();
 let command=declaration.commands.iter().map(|command|serde_json::to_value(command).unwrap()).find(|command|command["id"]==fixture["command"]["id"]).expect("registered export command");
 let format=command["args"].as_array().unwrap().iter().find(|arg|arg["id"]=="format").expect("format argument");
 assert_eq!(format["default"],fixture["command"]["args"]["format"]);
 let draw_manifest=semio_s_plugin_flow_draw::extension_manifest_json();
 let draw_id:serde_json::Value=serde_json::from_str(&draw_manifest).expect("Draw manifest");
 semio_os_flow::install_flow_extension_manifest("flow-extension-draw",&draw_manifest).expect("Draw contribution");
 let mut scope=laws::OriginalFixtureScope::admit();
 let mut app=laws::new_app_with_registry::<EditorApp<Generation2dPlayApp>>(manifest,semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut laws::fixture_identity()).await;
 app.bind_instance_id(1).await; let view=views();let meta=semio_plugin::ActionMeta {view_state:Some(Arc::new(view.clone())),..laws::meta("local")};let mut draw=DrawHost::new();
 for step in fixture["steps"].as_array().unwrap(){
  let action=step["action"].as_str().unwrap();
  let initial=match action {
   "initial"=>Vec::new(),
   "apply"=>laws::dispatch_fixture_action(&mut app,"nodeGraphEdit",Some(serde_json::json!({"operations":[{"operation":"setSlider","widgetId":"slider","value":31.0}],"gesture":"export-fixture","commit":true}).into()),&meta,&mut laws::fixture_identity(),scope.cx(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("slider Apply").effects,
   "undo"|"redo"=>laws::dispatch_fixture_action(&mut app,action,None,&meta,&mut laws::fixture_identity(),scope.cx(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("history action").effects,
   _=>panic!("unknown history case"),
  };
  drive(&mut app,&view,scope.cx(),&mut draw,initial).await;
  let svg=export(&mut app,&meta,&fixture,scope.cx()).await;
  let width=step["width"].as_u64().unwrap();
  assert!(svg.contains(&format!("width=\"{}\"",width+32)) && svg.contains("height=\"42\""),"{action}: {svg}");
  assert_eq!(svg.matches("<path").count(),1,"{action}: {svg}");
  let path=svg.split("<path").nth(1).and_then(|part|part.split("d=\"").nth(1)).and_then(|part|part.split('"').next()).expect("SVG path data");
  assert!(path.split(|c:char|!c.is_ascii_digit()&&c!='.'&&c!='-').any(|value|value.parse::<u64>()==Ok(width)),"{action}: {path}");
 }
 laws::close_registered_fixture_app(&mut app,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,scope.cx()).expect("close mounted app");
 draw.close();
 semio_os_flow::uninstall_flow_extension(draw_id["id"].as_str().expect("Draw extension id")).expect("remove Draw contribution");
}
