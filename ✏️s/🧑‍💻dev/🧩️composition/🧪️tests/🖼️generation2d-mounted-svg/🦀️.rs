//! 🖼️ Mounted Demo edit, evaluation and segmented SVG publication.
use semio_framework::{ViewModel, ViewWindowInstance};
use semio_framework_job::{Generation, OriginalJobFixtureCaller, allocate_operation_id};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::{App, EditorApp, ExtensionResourceOwner, PluginApp, VcsArtifactApp};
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

struct DrawHost { resources:semio_os_flow::ExtensionEvaluationResources, caller:OriginalJobFixtureCaller }
impl DrawHost {
 fn new()->Self {let mut registry=semio_os_flow::neural::Registry::new();semio_s_plugin_flow_draw::register(&mut registry);Self {resources:semio_os_flow::ExtensionEvaluationResources::new(registry),caller:OriginalJobFixtureCaller::admit(allocate_operation_id(),Generation(1),STOCK,||Some(1000),1500,50_000_000)}}
 fn serve(&mut self,invocation:&PendingExtensionInvocation)->Result<Vec<u8>,semio_plugin::Fault>{
  assert_eq!(invocation.extension_id,"flow-extension-draw"); assert_eq!(invocation.capability,"evaluate");
  for _ in 0..250_000 {
   let step=self.caller.refreshed_turn(TURN,|cx|semio_os_flow::evaluate_invoke_json(&mut self.resources,invocation.request_json.as_bytes(),cx).map_err(Into::into)).expect("original Draw turn");
   if let Some(failure)=step.refusal {panic!("Draw extension refused: {failure:?}")}
   if let Some(bytes)=step.payload{return Ok(bytes)}
  }
  panic!("Draw extension failed to publish its canonical reply")
 }
 fn close(mut self){
  self.resources.begin_close();
  for _ in 0..250_000 {
   if self.resources.terminal_is_empty(){break}
   let demand=self.resources.retirement_demands(TURN.maximum_copy_bytes).expect("Draw resource close quote");
   let grant=RetainedCloneGrant {maximum_copy_bytes:demand.copy_bytes.max(TURN.maximum_copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1),..TURN};
   self.caller.turn(grant,|cx|self.resources.close_step(cx)).expect("Draw resource close");
  }
  assert!(self.resources.terminal_is_empty()); let stock=self.caller.stock(); self.caller.retire(stock);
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
  let actions:Vec<_>=std::mem::take(&mut effects).into_iter().filter_map(|effect|match effect {semio_plugin::Effect::DispatchAction{action,args,..}=>Some((action,args)),_=>None}).collect();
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

async fn export(app:&mut Mounted,cx:&mut semio_framework_job::StepContext<'_>)->Vec<u8>{
 let handle=laws::submit_fixture_media_export(app,"drawing:svg",cx).await.expect("submit SVG export");
 let mut result=None;
 for _ in 0..100_000 {match laws::poll_fixture_media_export(app,&handle,cx).await.expect("poll SVG export") {
  semio_plugin::ArtifactMediaExportPoll::Running{..}=>{},
  semio_plugin::ArtifactMediaExportPoll::Complete(done)=>{result=Some(done);break},
  semio_plugin::ArtifactMediaExportPoll::Cancelled=>panic!("SVG export cancelled"),
  semio_plugin::ArtifactMediaExportPoll::Failed(reason)=>panic!("SVG export failed: {reason}"),
 }}
 let result=result.expect("SVG export must settle");
 let status=laws::retain_fixture_media_export_result(app,&handle,result,cx).await.expect("publish SVG download");
 assert_eq!(status.mime_type,"image/svg+xml"); let mut output=Vec::new();let mut terminal=false;
 for _ in 0..100_000 {if terminal {break} if let Some(chunk)=laws::take_fixture_media_export_chunk(app,&handle,&mut terminal,cx).await.expect("download SVG chunk"){output.extend(chunk);}}
 assert!(terminal,"segmented SVG download must terminate");
 assert_eq!(output.len() as u64,status.total_bytes); output
}

#[semio_framework_async_macros::async_test]
async fn committed_demo_history_exports_current_svg_bytes(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let declaration=create_generation2d_app();
 let command=declaration.commands.iter().map(|command|serde_json::to_value(command).unwrap()).find(|command|command["id"]=="exportMediaFile").expect("registered export command");
 assert!(command["args"].as_array().unwrap().iter().any(|arg|arg["id"]=="outputPort" && arg["default"]=="drawing:svg"));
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
  let svg=String::from_utf8(export(&mut app,scope.cx()).await).expect("UTF-8 SVG");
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
