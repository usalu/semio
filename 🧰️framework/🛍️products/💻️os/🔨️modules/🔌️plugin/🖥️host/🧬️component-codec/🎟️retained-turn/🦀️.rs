//! 🎟️ Checks the exact original retained identity and receipt at the host component boundary.
use super::wit_reactor;
use semio_plugin_guest_contract::{PluginHostError, TurnFault};
use semio_framework::kernel::{RetainedTurnInput,RetainedTurnReceipt};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
#[path="💼️jobs/🦀️.rs"]
pub mod jobs;
pub fn input_to_wit(input:RetainedTurnInput)->wit_reactor::RetainedTurnInput{wit_reactor::RetainedTurnInput{operation:input.operation,generation:input.generation,epoch:input.epoch,work:wit_reactor::OriginalActorTurnWork{clock_binding:input.work.clock_binding,absolute_deadline_us:input.work.absolute_deadline_us,fuel:input.work.fuel},grant:grant_to_wit(input.grant)}}
pub fn grant_to_wit(grant:RetainedCloneGrant)->wit_reactor::RetainedGrant{wit_reactor::RetainedGrant{maximum_items:grant.maximum_items as u64,maximum_copy_bytes:grant.maximum_copy_bytes as u64,maximum_capacity_bytes:grant.maximum_capacity_bytes as u64,maximum_release_bytes:grant.maximum_release_bytes as u64,maximum_depth:grant.maximum_depth as u64}}
fn extent(value:u64)->Result<usize,TurnFault>{usize::try_from(value).map_err(|_|fault("retained component extent exceeds original native address space"))}
fn grant_from_wit(grant:wit_reactor::RetainedGrant)->Result<RetainedCloneGrant,TurnFault>{Ok(RetainedCloneGrant{maximum_items:extent(grant.maximum_items)?,maximum_copy_bytes:extent(grant.maximum_copy_bytes)?,maximum_capacity_bytes:extent(grant.maximum_capacity_bytes)?,maximum_release_bytes:extent(grant.maximum_release_bytes)?,maximum_depth:extent(grant.maximum_depth)?})}
pub fn receipt_from_wit(receipt:wit_reactor::RetainedTurnReceipt,original:RetainedTurnInput)->Result<RetainedTurnReceipt,TurnFault>{let input=RetainedTurnInput{operation:receipt.input.operation,generation:receipt.input.generation,epoch:receipt.input.epoch,work:semio_framework_actor::OriginalActorTurnWork{clock_binding:receipt.input.work.clock_binding,absolute_deadline_us:receipt.input.work.absolute_deadline_us,fuel:receipt.input.work.fuel},grant:grant_from_wit(receipt.input.grant)?};let spent=RetainedCloneProgress{copied_items:extent(receipt.spent.copied_items)?,copied_bytes:extent(receipt.spent.copied_bytes)?,retained_capacity_bytes:extent(receipt.spent.retained_capacity_bytes)?,released_bytes:extent(receipt.spent.released_bytes)?};let receipt=RetainedTurnReceipt{input,spent,work_units_spent:receipt.work_units_spent,remaining:grant_from_wit(receipt.remaining)?,remaining_fuel:receipt.remaining_fuel};receipt.validate_for(original).map_err(|_|fault("returned retained component receipt does not conserve its original supplied identity and currencies"))?;Ok(receipt)}
fn fault(message:&'static str)->TurnFault{TurnFault::Host(PluginHostError::Plugin(message.to_string()))}
fn input_from_wit(input:wit_reactor::RetainedTurnInput)->Result<RetainedTurnInput,TurnFault>{Ok(RetainedTurnInput{operation:input.operation,generation:input.generation,epoch:input.epoch,work:semio_framework_actor::OriginalActorTurnWork{clock_binding:input.work.clock_binding,absolute_deadline_us:input.work.absolute_deadline_us,fuel:input.work.fuel},grant:grant_from_wit(input.grant)?})}
fn progress_from_wit(spent:wit_reactor::RetainedProgress)->Result<RetainedCloneProgress,TurnFault>{Ok(RetainedCloneProgress{copied_items:extent(spent.copied_items)?,copied_bytes:extent(spent.copied_bytes)?,retained_capacity_bytes:extent(spent.retained_capacity_bytes)?,released_bytes:extent(spent.released_bytes)?})}
fn cause_from_wit(cause:wit_reactor::ActorAuthorityRefusal)->semio_framework_value::ValueRefusalKind{use semio_framework_value::ValueRefusalKind as Native;use wit_reactor::ActorAuthorityRefusal as Wire;match cause{Wire::InvalidValue=>Native::InvalidValue,Wire::Canceled=>Native::Canceled,Wire::OwnershipLimit=>Native::OwnershipLimit,Wire::AllocationFailed=>Native::AllocationFailed,Wire::WorkLimit=>Native::WorkLimit,Wire::DepthLimit=>Native::DepthLimit,Wire::UnsupportedOwner=>Native::UnsupportedOwner,Wire::InvariantViolated=>Native::InvariantViolated}}
/// 🌱️ Returns the raw admission tuple before any Host readiness or receipt validation.
pub fn admission_from_wit(call:wit_reactor::ActorAdmissionCall)->Result<semio_framework_actor::retained_context::OriginalActorAdmissionReply,TurnFault>{Ok(semio_framework_actor::retained_context::OriginalActorAdmissionReply{input:input_from_wit(call.input)?,spent:progress_from_wit(call.spent)?,work_units_spent:call.work_units_spent,ready:call.ready,refusal:call.refusal.map(cause_from_wit)})}
/// 📥️ An unmappable raw ingress keeps its actual returned vector beside the conversion refusal.
pub fn input_admission_from_wit(call:wit_reactor::ActorInputAdmissionCall)->Result<semio_framework_actor::retained_context::OriginalActorInputAdmissionReply,(TurnFault,wit_reactor::ActorInputAdmissionCall)>{
 use semio_framework_actor::retained_context::{OriginalActorInputDisposition as Native,OriginalActorInputAdmissionReply};
 let converted=(||Ok::<_,TurnFault>((RetainedTurnInput{operation:call.input.operation,generation:call.input.generation,epoch:call.input.epoch,work:semio_framework_actor::OriginalActorTurnWork{clock_binding:call.input.work.clock_binding,absolute_deadline_us:call.input.work.absolute_deadline_us,fuel:call.input.work.fuel},grant:RetainedCloneGrant{maximum_items:extent(call.input.grant.maximum_items)?,maximum_copy_bytes:extent(call.input.grant.maximum_copy_bytes)?,maximum_capacity_bytes:extent(call.input.grant.maximum_capacity_bytes)?,maximum_release_bytes:extent(call.input.grant.maximum_release_bytes)?,maximum_depth:extent(call.input.grant.maximum_depth)?}},RetainedCloneProgress{copied_items:extent(call.spent.copied_items)?,copied_bytes:extent(call.spent.copied_bytes)?,retained_capacity_bytes:extent(call.spent.retained_capacity_bytes)?,released_bytes:extent(call.spent.released_bytes)?})))();
 let(input,spent)=match converted{Ok(original)=>original,Err(error)=>return Err((error,call))};
 let disposition=match call.disposition{wit_reactor::ActorInputDisposition::Borrowed=>Native::Borrowed,wit_reactor::ActorInputDisposition::Retained=>Native::Retained,wit_reactor::ActorInputDisposition::Returned=>Native::Returned};
 Ok(OriginalActorInputAdmissionReply{input,spent,work_units_spent:call.work_units_spent,ready:call.ready,disposition,returned_wire:call.returned_wire,refusal:call.refusal.map(cause_from_wit)})
}
/// ♻️ A blocked or refused close keeps its exact actual child delta in the required receiving ABI.
pub fn close_from_wit(call:wit_reactor::ActorContextCloseCall)->Result<semio_framework_actor::retained_context::OriginalActorCloseReply,TurnFault>{Ok(semio_framework_actor::retained_context::OriginalActorCloseReply{input:input_from_wit(call.input)?,spent:progress_from_wit(call.spent)?,work_units_spent:call.work_units_spent,complete:call.complete,blocked:call.blocked,refusal:call.refusal.map(cause_from_wit)})}
/// 🧾️ Semantic failure is a scalar marker while the same typed Fault remains in guest custody.
pub fn failure_from_wit(call:wit_reactor::ActorCallRefusal)->TurnFault{let original=(||Ok::<_,TurnFault>(semio_plugin_guest_contract::original_actor_context::OriginalActorFixedCall{input:input_from_wit(call.input)?,spent:progress_from_wit(call.spent)?,work_units_spent:call.work_units_spent,kind:semio_plugin_guest_contract::original_actor_context::OriginalActorFixedKind::Failure{authority:match call.failure{wit_reactor::ActorCallFailure::Authority(cause)=>Some(cause_from_wit(cause)),wit_reactor::ActorCallFailure::Semantic=>None}}}))();match original{Ok(call)=>TurnFault::ActorCall(call),Err(error)=>error}}
/// 🎚️ One `actor-context-budget` crossing for a retained turn: the issued input, its policy, the funded work and the absolute deadline.
pub fn context_budget(input:RetainedTurnInput,policy:RetainedCloneGrant,fuel:u64,deadline_us:u64)->wit_reactor::ActorContextBudget{wit_reactor::ActorContextBudget{input:input_to_wit(input),retained_policy:grant_to_wit(policy),fuel,deadline_us,cancelled:false}}
/// 🏭️ The budget of a pure guest call (describe, checkpoint, restore, codec): its own self-issued operation, since those calls spend no kernel-issued retained turn.
pub fn self_issued_context_budget(deadline_us:u64)->wit_reactor::ActorContextBudget{let grant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:64<<20,maximum_capacity_bytes:64<<20,maximum_release_bytes:64<<20,maximum_depth:64};let fuel=1u64<<24;context_budget(RetainedTurnInput{operation:1,generation:1,epoch:1,work:semio_framework_actor::OriginalActorTurnWork{clock_binding:1,absolute_deadline_us:deadline_us,fuel},grant},grant,fuel,deadline_us)}
/// 🎟️ Encodes one actor input as the pack wire `reactor.admit-actor-input` admits.
pub fn wire_bytes(wire:&semio_plugin_guest_contract::actor_input_wire::ActorInputWire)->Result<Vec<u8>,TurnFault>{Ok(wire.encode())}
/// ➖️ The grant and work a later crossing keeps once an earlier admission crossing has spent its share.
pub fn remaining_after(policy:RetainedCloneGrant,fuel:u64,spent:RetainedCloneProgress,work_units:u64)->(RetainedCloneGrant,u64){(RetainedCloneGrant{maximum_items:policy.maximum_items.saturating_sub(spent.copied_items),maximum_copy_bytes:policy.maximum_copy_bytes.saturating_sub(spent.copied_bytes),maximum_capacity_bytes:policy.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes),maximum_release_bytes:policy.maximum_release_bytes.saturating_sub(spent.released_bytes),maximum_depth:policy.maximum_depth},fuel.saturating_sub(work_units))}
/// ➕️ The turn receipt charges the admission crossing once, beside the poll crossing the guest receipted.
pub fn receipt_after_admission(receipt:RetainedTurnReceipt,admission:(RetainedCloneProgress,u64))->RetainedTurnReceipt{RetainedTurnReceipt{spent:admission.0.saturating_add(receipt.spent),work_units_spent:admission.1.saturating_add(receipt.work_units_spent),..receipt}}
/// 🌀️ The tagged poll input: the lowered events of one turn with the fixed result extents `actor-context-budget` does not bound.
pub fn poll_wire(events:&[wit_reactor::Event],shape:semio_plugin_guest_contract::actor_input_wire::TurnShape)->semio_plugin_guest_contract::actor_input_wire::ActorInputWire{semio_plugin_guest_contract::actor_input_wire::ActorInputWire::Poll{events:events.iter().map(|event|semio_framework_value::DslValue::from(event_to_wire(event))).collect(),shape}}
/// ✅️ A wire is admitted only when the guest retained it without refusal.
pub fn input_admitted(call:&wit_reactor::ActorInputAdmissionCall)->Result<(),TurnFault>{if call.refusal.is_some()||!call.ready||matches!(call.disposition,wit_reactor::ActorInputDisposition::Returned){return Err(fault("the guest refused the admitted actor input"))}Ok(())}
fn wire_surface(surface:&crate::wit_ui::SurfaceRef)->serde_json::Value{serde_json::json!({"instance":surface.instance,"surface":surface.surface})}
fn wire_lifetime(lifetime:&crate::wit_lifetime::Lifetime)->serde_json::Value{serde_json::json!({"activationGeneration":lifetime.activation_generation,"instanceId":lifetime.instance_id,"guestLifetime":lifetime.guest_lifetime})}
fn wire_patch_receipt(receipt:&crate::wit_lifetime::UiPatchReceipt)->serde_json::Value{serde_json::json!({"lifetime":wire_lifetime(&receipt.lifetime),"patchSequence":receipt.patch_sequence})}
fn wire_endpoint(endpoint:&crate::wit_types::MessageEndpoint)->serde_json::Value{use crate::wit_types::MessageEndpoint as E;match endpoint{E::Shell(id)=>serde_json::json!({"tag":"shell","val":id}),E::Backbone(uri)=>serde_json::json!({"tag":"backbone","val":uri}),E::PluginInstance(id)=>serde_json::json!({"tag":"plugin-instance","val":id}),E::Extension(id)=>serde_json::json!({"tag":"extension","val":id}),E::Topic(name)=>serde_json::json!({"tag":"topic","val":name})}}
fn wire_completion(result:&crate::wit_events::CompletionResult)->serde_json::Value{match result{crate::wit_events::CompletionResult::Ok(bytes)=>serde_json::json!({"tag":"ok","val":bytes}),crate::wit_events::CompletionResult::Fault(bytes)=>serde_json::json!({"tag":"fault","val":bytes})}}
fn wire_grant(grant:&crate::wit_capabilities::CapabilityGrant)->serde_json::Value{serde_json::json!({"token":{"id":grant.token.id,"token":grant.token.token},"scope":grant.scope,"expiresMs":grant.expires_ms})}
fn wire_activation(reason:&crate::wit_events::ActivationEvent)->serde_json::Value{use crate::wit_events::ActivationEvent as A;match reason{A::OnCommand(id)=>serde_json::json!({"tag":"on-command","val":id}),A::OnViewVisible(id)=>serde_json::json!({"tag":"on-view-visible","val":id}),A::OnFileType(ext)=>serde_json::json!({"tag":"on-file-type","val":ext}),A::OnArtifactKind(kind)=>serde_json::json!({"tag":"on-artifact-kind","val":kind}),A::OnExtensionRequest(point)=>serde_json::json!({"tag":"on-extension-request","val":point}),A::OnStartupFinished=>serde_json::json!({"tag":"on-startup-finished"})}}
fn wire_capability_change(change:&crate::wit_capabilities::CapabilityChange)->serde_json::Value{use crate::wit_capabilities::CapabilityChange as C;match change{C::Granted(grant)=>serde_json::json!({"tag":"granted","val":wire_grant(grant)}),C::Revoked(id)=>serde_json::json!({"tag":"revoked","val":id}),C::Narrowed(grant)=>serde_json::json!({"tag":"narrowed","val":wire_grant(grant)})}}
fn wire_natural_declaration(declaration: &crate::wit_events::NaturalSourceDeclaration) -> serde_json::Value {
    serde_json::json!({"formatKind":declaration.format_kind,"extension":declaration.extension,"mediaType":declaration.media_type,"binary":declaration.binary})
}

fn wire_open_purpose(purpose: &crate::wit_events::ActorInstanceOpenPurpose) -> serde_json::Value {
    use crate::wit_events::ActorInstanceOpenPurpose;
    match purpose {
        ActorInstanceOpenPurpose::Ordinary => serde_json::json!({"tag":"ordinary"}),
        ActorInstanceOpenPurpose::NaturalSource(source) => serde_json::json!({"tag":"natural-source","val":{"declaration":wire_natural_declaration(&source.declaration),"extent":source.extent}}),
    }
}

/// 🎟️ The lowered form of one WIT `event` (`{ tag, val }`, camelCase fields) that the guest lifts back into its generated type.
pub fn event_to_wire(event:&wit_reactor::Event)->serde_json::Value{
 use wit_reactor::Event as W;
 match event{
  W::InstanceOpen(open)=>serde_json::json!({"tag":"instance-open","val":{"instance":open.instance,"purpose":wire_open_purpose(&open.purpose),"activationGeneration":open.activation_generation,"requestSequence":open.request_sequence,"appId":open.app_id,"actor":open.actor,"config":open.config,"assets":open.assets.iter().map(|(name,bytes)|serde_json::json!([name,bytes])).collect::<Vec<_>>(),"capabilities":open.capabilities.iter().map(wire_grant).collect::<Vec<_>>(),"quotas":open.quotas}}),
  W::InstanceClose(close)=>serde_json::json!({"tag":"instance-close","val":{"lifetime":wire_lifetime(&close.lifetime),"requestSequence":close.request_sequence}}),
  W::InstanceLifecycleAck(receipt)=>{use crate::wit_lifetime::Receipt as R;let (tag,lifetime,request_sequence,close_generation)=match receipt{R::Captured(value)=>("captured",&value.lifetime,value.request_sequence,None),R::Accepted(value)=>("accepted",&value.lifetime,value.request_sequence,Some(value.close_generation)),R::Retired(value)=>("retired",&value.lifetime,value.request_sequence,Some(value.close_generation))};serde_json::json!({"tag":"instance-lifecycle-ack","val":{"tag":tag,"val":{"lifetime":wire_lifetime(lifetime),"requestSequence":request_sequence,"closeGeneration":close_generation}}})}
  W::Activate(activate)=>serde_json::json!({"tag":"activate","val":{"instance":activate.instance,"reason":wire_activation(&activate.reason)}}),
  W::SuspendRequest(suspend)=>serde_json::json!({"tag":"suspend-request","val":{"instance":suspend.instance}}),
  W::CapabilityChanged(changed)=>serde_json::json!({"tag":"capability-changed","val":{"instance":changed.instance,"change":wire_capability_change(&changed.change)}}),
  W::QuotaChanged(changed)=>serde_json::json!({"tag":"quota-changed","val":{"instance":changed.instance,"quotas":changed.quotas}}),
  W::UiIntent(intent)=>serde_json::json!({"tag":"ui-intent","val":{"instance":intent.instance,"intent":intent.intent,"origin":intent.origin.as_ref().map(|origin|serde_json::json!({"activationGeneration":origin.activation_generation,"actionSequence":origin.action_sequence}))}}),
  W::SurfaceVisible(visible)=>serde_json::json!({"tag":"surface-visible","val":{"surface":wire_surface(&visible.surface),"bodyKey":visible.body_key,"viewState":visible.view_state}}),
  W::StagedFormRequested(staged)=>serde_json::json!({"tag":"staged-form-requested","val":{"instance":staged.instance,"surface":staged.surface,"bodyKey":staged.body_key,"request":staged.request}}),
  W::SurfaceHidden(hidden)=>serde_json::json!({"tag":"surface-hidden","val":{"surface":wire_surface(&hidden.surface)}}),
  W::SurfaceResized(resized)=>serde_json::json!({"tag":"surface-resized","val":{"surface":wire_surface(&resized.surface),"width":resized.width,"height":resized.height}}),
  W::PatchAck(ack)=>serde_json::json!({"tag":"patch-ack","val":{"receipt":wire_patch_receipt(&ack.receipt),"surface":wire_surface(&ack.surface),"revision":ack.revision}}),
  W::PatchRejected(rejected)=>serde_json::json!({"tag":"patch-rejected","val":{"receipt":wire_patch_receipt(&rejected.receipt),"surface":wire_surface(&rejected.surface),"revision":rejected.revision,"reason":rejected.reason}}),
  W::Completed(completed)=>serde_json::json!({"tag":"completed","val":{"req":completed.req,"outcome":wire_completion(&completed.outcome)}}),
  W::DocumentOriginalCompleted(completed)=>serde_json::json!({"tag":"document-original-completed","val":{"req":completed.req,"outcome":wire_completion(&completed.outcome)}}),
  W::HttpChunk(chunk)=>serde_json::json!({"tag":"http-chunk","val":{"req":chunk.req,"params":{"bytes":chunk.params.bytes,"done":chunk.params.done}}}),
  W::JobProgress(progress)=>serde_json::json!({"tag":"job-progress","val":{"job":progress.job,"progress":progress.progress}}),
  W::JobCompleted(completed)=>serde_json::json!({"tag":"job-completed","val":{"job":completed.job,"outcome":wire_completion(&completed.outcome)}}),
  W::RunJob(run)=>serde_json::json!({"tag":"run-job","val":{"job":run.job,"kind":run.kind,"input":run.input}}),
  W::Message(message)=>serde_json::json!({"tag":"message","val":{"source":wire_endpoint(&message.source),"payload":message.payload}}),
  W::Timer(timer)=>serde_json::json!({"tag":"timer","val":{"id":timer.id}}),
  W::OriginalMediaControl(event)=>{
   use crate::wit_events::OriginalMediaControl;
   let control=match &event.control{
    OriginalMediaControl::Begin(begin)=>serde_json::json!({"tag":"begin","val":{"name":begin.name,"mediaType":begin.media_type}}),
    OriginalMediaControl::Complete(complete)=>serde_json::json!({"tag":"complete","val":{"preview":complete.preview}}),
    OriginalMediaControl::Cancel=>serde_json::json!({"tag":"cancel"}),
    OriginalMediaControl::CustodyPage=>serde_json::json!({"tag":"custody-page"}),
    OriginalMediaControl::CustodyAck(origin)=>serde_json::json!({"tag":"custody-ack","val":{"activationGeneration":origin.activation_generation,"actionSequence":origin.action_sequence}}),
   };
   serde_json::json!({"tag":"original-media-control","val":{
    "loan":{"operationId":event.loan.operation_id,"generation":event.loan.generation,"instanceId":event.loan.instance_id,
     "documentId":event.loan.document_id,"baseRevision":event.loan.base_revision},
    "owner":event.owner,"seq":event.seq,"kind":event.kind,"extent":event.extent,"control":control,
   }})
  }
  W::NaturalSourcePrepare(event)=>{
   let mut prepare=serde_json::json!({"instanceId":event.instance_id,"seq":event.seq,"declaration":wire_natural_declaration(&event.declaration),"extent":event.extent});
   if let Some(action)=&event.action{prepare["action"]=serde_json::json!({"id":action.id,"args":action.args});}
   serde_json::json!({"tag":"natural-source-prepare","val":prepare})
  },
  W::NaturalSourceControl(event)=>{
   use crate::wit_events::NaturalSourceControl;
   let control=match event.control { NaturalSourceControl::Begin=>"begin", NaturalSourceControl::Complete=>"complete", NaturalSourceControl::Cancel=>"cancel" };
   serde_json::json!({"tag":"natural-source-control","val":{
    "loan":{"operationId":event.loan.operation_id,"generation":event.loan.generation,"instanceId":event.loan.instance_id,
     "declaration":wire_natural_declaration(&event.loan.declaration),"extent":event.loan.extent},
    "owner":event.owner,"seq":event.seq,"kind":event.kind,"extent":event.extent,"control":control,
   }})
  }
  W::MountedDownloadControl(event)=>serde_json::json!({"tag":"mounted-download-control","val":{"instance":event.instance,"activationGeneration":event.activation_generation,"operationId":event.operation_id,"generation":event.generation,"offset":event.offset,"action":event.action,"length":event.length}}),
  W::WindowSelectionControl(event)=>serde_json::json!({"tag":"window-selection-control","val":{"instance":event.instance,"activationGeneration":event.activation_generation,"actionSequence":event.action_sequence,"operation":event.operation,"operationGeneration":event.operation_generation,"pageGeneration":event.page_generation,"sequence":event.sequence,"attempt":event.attempt,"requestId":event.request_id,"phase":event.phase}}),
  W::FolderArchiveLoad(event)=>serde_json::json!({"tag":"folder-archive-load","val":{"instance":event.instance,"request":event.request}}),
  W::Wake=>serde_json::json!({"tag":"wake"}),
  W::Request(request)=>serde_json::json!({"tag":"request","val":{"req":request.req,"params":{"origin":wire_endpoint(&request.params.origin),"capability":request.params.capability,"payload":request.params.payload}}}),
 }
}
#[cfg(test)]
mod input_tests{
 use super::*;
 #[test]
 fn original_media_control_preserves_all_wire_fields(){
  use crate::wit_events::{OriginalMediaBegin,OriginalMediaControl,OriginalMediaControlEvent,OriginalMediaLoan};
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/media-control.json")).unwrap();
  let common=&law["common"];
  let loan=&common["loan"];
  let text=|key:&str|loan[key].as_str().unwrap().to_owned();
  for case in law["cases"].as_array().unwrap(){
   let control=match case["tag"].as_str().unwrap(){
    "begin"=>OriginalMediaControl::Begin(OriginalMediaBegin{name:case["val"]["name"].as_str().unwrap().to_owned(),media_type:case["val"]["mediaType"].as_str().unwrap().to_owned()}),
    "complete"=>OriginalMediaControl::Complete(crate::wit_events::OriginalMediaComplete{preview:case["val"]["preview"].as_bool().unwrap()}),
    "cancel"=>OriginalMediaControl::Cancel,
    "custody-page"=>OriginalMediaControl::CustodyPage,
    "custody-ack"=>OriginalMediaControl::CustodyAck(crate::wit_events::PickerCustodyIdentity{activation_generation:case["val"]["activationGeneration"].as_u64().unwrap(),action_sequence:case["val"]["actionSequence"].as_u64().unwrap()}),
    _=>panic!("unknown original media control fixture"),
   };
   let event=wit_reactor::Event::OriginalMediaControl(OriginalMediaControlEvent{
    loan:OriginalMediaLoan{operation_id:text("operationId"),generation:text("generation"),instance_id:loan["instanceId"].as_u64().unwrap() as u32,document_id:text("documentId"),base_revision:text("baseRevision")},
    owner:common["owner"].as_u64().unwrap(),seq:common["seq"].as_u64().unwrap(),kind:common["kind"].as_u64().unwrap() as u8,extent:common["extent"].as_u64().unwrap() as u32,control,
   });
   let mut expected=common.clone();
   expected["control"]=case.clone();
   assert_eq!(event_to_wire(&event),serde_json::json!({"tag":"original-media-control","val":expected}));
  }
 }
 #[test]
 fn folder_archive_load_preserves_its_instance_and_exact_request(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/folder-archive-load.json")).unwrap();
  for case in law["cases"].as_array().unwrap(){
   let request:Vec<u8>=case["request"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap() as u8).collect();
   let event=wit_reactor::Event::FolderArchiveLoad(crate::wit_events::FolderArchiveLoadEvent{instance:case["instance"].as_u64().unwrap() as u32,request});
   assert_eq!(event_to_wire(&event),serde_json::json!({"tag":"folder-archive-load","val":case}));
  }
 }
 #[test]
 fn wit_actor_input_returns_its_same_vector_even_when_disposition_is_malformed(){
  for disposition in[wit_reactor::ActorInputDisposition::Borrowed,wit_reactor::ActorInputDisposition::Retained,wit_reactor::ActorInputDisposition::Returned]{let wire=vec![0,1,255];let pointer=wire.as_ptr();let returned=matches!(&disposition,wit_reactor::ActorInputDisposition::Returned);let input=RetainedTurnInput{operation:1,generation:1,epoch:1,work:semio_framework_actor::OriginalActorTurnWork{clock_binding:1,absolute_deadline_us:1,fuel:1},grant:Default::default()};let call=wit_reactor::ActorInputAdmissionCall{input:input_to_wit(input),spent:wit_reactor::RetainedProgress{copied_items:0,copied_bytes:0,retained_capacity_bytes:0,released_bytes:0},work_units_spent:0,ready:true,disposition,returned_wire:Some(wire),refusal:Some(wit_reactor::ActorAuthorityRefusal::InvalidValue)};let reply=match input_admission_from_wit(call){Ok(reply)=>reply,Err(_)=>panic!("native-addressable raw WIT reply maps without replacing its wire")};assert_eq!(reply.returned_wire.as_ref().unwrap().as_ptr(),pointer);assert_eq!(reply.returned_wire.as_deref(),Some(&[0,1,255][..]));assert_eq!(reply.disposition_is_well_formed(),returned);assert!(reply.ready);assert_eq!(reply.refusal,Some(semio_framework_value::ValueRefusalKind::InvalidValue));}
 }
}
