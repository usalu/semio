//! 📂️ Issues the document-bound retained original image picker.
use super::*;
use semio_plugin::original_media::{issue::issue_args,OriginalMediaLoan,RawMediaIntent,ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES};
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::RetainedCloneProgress;

pub const TOOL:&str="pickImage";
pub const STEP_WORK:u64=RawMediaIntent::ISSUE_WORK+5;
pub fn contract()->ToolExecutionContract{ToolExecutionContract::resumable(8192,131_072,STEP_WORK,33_554_432,2_000,64,1)}

pub struct LayoutImagePickerFactory{keys:Vec<ToolFactoryKey>}
impl LayoutImagePickerFactory{pub fn new(controller:&str)->Self{Self{keys:vec![ToolFactoryKey::new(controller,TOOL)]}}}
impl semio_framework::ToolJobFactory for LayoutImagePickerFactory{
 type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<LayoutPlayApp>>;
 type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<LayoutPlayApp>>;
 fn keys(&self)->&[ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{"layout.layout.tool-command.v1"}
 fn classification(&self)->InteractiveJobClassification{InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->ToolExecutionContract{contract()}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:8192,checkpoint_resume:false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for LayoutImagePickerFactory{
 type Owner=EditorApp<LayoutPlayApp>;
 const TOOL_IDS:&'static[&'static str]=&[TOOL];
 const DOCUMENT_SCHEMA:&'static str=semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract]=&[ArtifactToolPublicationContract{tool_id:TOOL,lanes:&[ArtifactToolPublicationLane::HostOnly]}];
}

#[derive(Default)]
pub struct LayoutImagePickerWork{page_index:usize}
impl ArtifactCommandWork<EditorApp<LayoutPlayApp>> for LayoutImagePickerWork{
 fn tool_id(&self)->&'static str{TOOL}
 fn extent(&self,command:&LayoutCommand,_:&LayoutSnapshot,_:&protocol::InteractionState,_:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<LayoutPlayApp>>>)->Option<usize>{matches!(command,LayoutCommand::PickImage(_)).then_some(1)}
 fn reports_progress(&self)->bool{false}
 fn terminal_frame_release_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self>())}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,EditorApp<LayoutPlayApp>>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<EditorApp<LayoutPlayApp>>,OriginalTurnFailure>{
  if !matches!(input.command,LayoutCommand::PickImage(_)){return Err(Fault::from("layout picker command changed").into())}
  let window=input.context.and_then(|context|context.window_config.as_ref()).ok_or_else(||Fault::from("layout image picker requires its issuing window"))?;
  let page_id=crate::canvas::window_active_page_id(window).ok_or_else(||Fault::from("layout image picker requires an active page"))?;
  let page=input.snapshot.pages.get(self.page_index).ok_or_else(||Fault::from("layout image picker page is absent"))?;
  if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0{return Ok(ArtifactCommandWorkStep::Pending{stage:"picker-page",preview:b""})}
  if page.id!=page_id {
   let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<usize>(),..Default::default()};
   if cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(ArtifactCommandWorkStep::Pending{stage:"picker-page",preview:b""})}
   let next=self.page_index.checked_add(1).ok_or_else(||Fault::from("layout image picker page index overflow"))?;
   cx.consume_retained(progress)?;cx.consume_fuel(1);self.page_index=next;
   return Ok(ArtifactCommandWorkStep::Pending{stage:"picker-page",preview:b""});
  }
  let target=picker_page_target(self.page_index)?;
  let operation=input.operation;
  let loan=OriginalMediaLoan{operation_id:operation.operation_id,generation:operation.generation,instance_id:operation.app_instance_id,document_id:&operation.parent_document_id,base_revision:&operation.canonical_base_revision};
  match picker_effect(loan,target,cx)? {Some(emit)=>Ok(ArtifactCommandWorkStep::Complete(emit)),None=>Ok(ArtifactCommandWorkStep::Pending{stage:"picker-admission",preview:b""})}
 }
}

fn picker_page_target(index:usize)->Result<[u64;8],Fault>{
 let page=u64::try_from(index).ok().and_then(|value|value.checked_add(1)).ok_or_else(||Fault::from("layout image picker page index overflow"))?;
 Ok([page,0,0,0,0,0,0,0])
}

fn picker_effect(loan:OriginalMediaLoan<'_>,target:[u64;8],cx:&mut StepContext<'_>)->Result<Option<Emit<LayoutMutation,LayoutConfigMutation>>,OriginalTurnFailure>{
  let charge=RetainedCloneProgress{copied_items:4,copied_bytes:8192,retained_capacity_bytes:4096,..Default::default()};
  if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()<STEP_WORK||cx.retained_grant().maximum_depth<2||!charge.fits(cx.retained_grant()){return Ok(None)}
  let mut intent=None;
  if !RawMediaIntent::issue(loan,target,ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES,&mut intent,cx)?{return Ok(None)}
  let args=issue_args(intent.as_ref().expect("admitted original picker"),cx)?.ok_or_else(||Fault::from("layout picker exhausted its emission grant"))?;
  let accept="image/png,image/jpeg,image/gif,image/webp,.png,.jpg,.jpeg,.gif,.webp".to_owned();let import_action="import-media".to_owned();let lexical=accept.capacity()+import_action.capacity();
  let emit=Emit::effect(Effect::RequestFileOpen{req:semio_plugin::RequestId(0x4c494d47),accept,read_as:None,import_action,multiple:false,args:Some(args),max_file_bytes:Some(u32::try_from(RAW_MEDIA_BYTES).map_err(|_|Fault::from("layout picker extent exceeds u32"))?)});
  let bytes=lexical+emit.effects.capacity()*std::mem::size_of::<Effect>();cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);
  Ok(Some(emit))
}

pub struct LayoutImagePickerProof;
impl LayoutImagePickerProof{
 semio_plugin::bounded_first_step_tool_proofs!{
  owner:EditorApp<LayoutPlayApp>,
  owner_file:"✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
  controller:"s.layout.layout@1/*#editor",artifact_schema:"layout.layout",
  factory:"LayoutImagePickerFactory",factory_type:LayoutImagePickerFactory,contract:contract(),tools:["pickImage"]
 }
}

/// 🪪️ Returns the picker tool proof from the factory's own scope.
pub(super) fn layout_image_picker_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    LayoutImagePickerProof::bounded_first_step_tool_proofs()
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 #[test]
 fn retained_image_picker_emits_exact_document_bound_intent(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
  let proofs=layout_image_picker_tool_proofs();
  assert_eq!(proofs.len(),1);
  assert_eq!(proofs[0].tool_id(),law["action"].as_str().unwrap());
  assert_eq!(proofs[0].factory_type_id,Some(std::any::TypeId::of::<LayoutImagePickerFactory>()));
  let grant=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(law["operation"].as_u64().unwrap()),Generation(law["generation"].as_u64().unwrap()),grant,semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
  let revision=[law["revisionByte"].as_u64().unwrap() as u8;32];
  let loan=OriginalMediaLoan{operation_id:law["operation"].as_u64().unwrap(),generation:law["generation"].as_u64().unwrap(),instance_id:law["instance"].as_u64().unwrap() as u32,document_id:law["document"].as_str().unwrap(),base_revision:&revision};
  let emit=caller.turn(grant,|cx|picker_effect(loan,picker_page_target(law["pageIndex"].as_u64().unwrap() as usize).unwrap(),cx)).unwrap().unwrap();
  assert_eq!(emit.effects.len(),1);let effect=&emit.effects[0];
  let decoded=semio_plugin::original_media::issue::decode_picker_effect(effect).unwrap();assert_eq!(decoded.loan(),loan);
  let mut received=None;assert!(caller.turn(grant,|cx|decoded.prepare(&mut received,cx)).unwrap());
  assert_eq!(received.as_ref().unwrap().target(),picker_page_target(law["pageIndex"].as_u64().unwrap() as usize).unwrap());
  let Effect::RequestFileOpen{req,accept,read_as,import_action,multiple,max_file_bytes,..}=effect else{panic!("picker emitted another effect")};
  assert_eq!(u64::from(req.0),law["requestId"].as_u64().unwrap());assert_eq!(accept,law["accept"].as_str().unwrap());assert_eq!(import_action,law["importAction"].as_str().unwrap());assert!(!multiple);assert!(read_as.is_none());assert_eq!(*max_file_bytes,Some(RAW_MEDIA_BYTES as u32));
  assert_eq!(STEP_WORK,law["work"].as_u64().unwrap());
  drop(emit);caller.retire(grant);
 }
}
