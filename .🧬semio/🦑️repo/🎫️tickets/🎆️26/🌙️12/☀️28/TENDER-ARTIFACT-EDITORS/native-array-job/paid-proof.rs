//! 🧪️ Runs the actual funded PDF attachment proof with the real original job scheduler.
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_pdf_model;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] struct ObjRef { num:u32,gen:u16 }
pub enum PdfStreamFilter { AsciiHex }
enum PdfObject { Null,Int(i64),Ref(ObjRef),Dict(Vec<PdfDictEntry>),Array(Vec<PdfObject>),Str(Vec<u8>),Text(String),Name(String),Stream{dict:Vec<PdfDictEntry>,data:standards::v1_7::subsets::base::schema::snapshot::model::PdfStreamBytes,filters:Vec<PdfStreamFilter>} }
struct PdfIndirectObject { id:ObjRef,value:PdfObject }
struct PdfDictEntry { key:String,value:PdfObject }
impl PdfDictEntry { fn new(key:impl Into<String>,value:PdfObject)->Self{Self{key:key.into(),value}} }
pub mod standards { pub mod v1_7 { pub mod subsets { pub mod base { pub mod io {
 #[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🔤️text-string/🦀️.rs"] pub mod text_string;
} pub mod schema { pub mod snapshot { pub mod model { pub use crate::PdfStreamFilter; pub type PdfStreamBytes=semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>; pub fn stream_bytes(bytes:&[u8])->PdfStreamBytes{PdfStreamBytes::try_from_slice(bytes).unwrap()} } } } } } } }
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🔎️strict-lookup.rs"] mod strict_lookup;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/📎️filespec-proof.rs"] mod filespec_proof;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🌳️name-tree.rs"] mod name_tree;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🗃️name-index.rs"] mod name_index;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/📦️attachment-proof.rs"] mod attachment_proof;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/💰️funded-name-index.rs"] mod funded_name_index;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/💰️funded-attachment-proof.rs"] mod funded_attachment_proof;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🧭️attachment-root.rs"] mod attachment_root;
pub use name_tree::PdfNameTreeLimits;pub use name_index::PdfNameIndexLimits;pub use filespec_proof::PdfFileSpecLimits;
use attachment_proof::{PdfAttachmentProofError,PdfAttachmentProofEvent,PdfAttachmentProofLimits};
use funded_attachment_proof::PdfFundedAttachmentProofState;
use semio_framework_job::{default_now_us,Generation,OperationId,OriginalJobFixtureCaller,OriginalTurnFailure,StepContext,receive_original_retained_work};
use semio_framework_value_control_contract::{OriginalEffectReply,RetainedCloneGrant,RetirementDemand,ValueError};

#[test]
fn funded_proof_is_send() { fn requires_send<T: Send>() {} requires_send::<PdfFundedAttachmentProofState>(); }

#[test]
fn funded_proof_state_sizes() {
 println!("proof={} option_proof={} root={} option_root={} payload={} option_payload={}",
  std::mem::size_of::<PdfFundedAttachmentProofState>(),std::mem::size_of::<Option<PdfFundedAttachmentProofState>>(),
  std::mem::size_of::<attachment_root::PdfAttachmentRootState>(),std::mem::size_of::<Option<attachment_root::PdfAttachmentRootState>>(),
  std::mem::size_of::<attachment_root::PdfAttachmentPayloadState>(),std::mem::size_of::<Option<attachment_root::PdfAttachmentPayloadState>>());
}

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:16}}
fn drive(cx:&mut StepContext<'_>,demand:RetirementDemand,proof:&mut PdfFundedAttachmentProofState,objects:&[PdfIndirectObject],root:&PdfObject,name:&str)->Result<(),OriginalTurnFailure>{
 cx.admit_supply(demand)?;let grant=cx.retained_grant();
 let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{let mut reply=None;drop(proof.advance_into(objects,root,name,effect,OriginalEffectReply::borrow(&mut reply)?)?);reply.take().ok_or_else(||ValueError::invariant("missing funded proof reply"))?.map(|step|step.progress())})? else{return Ok(())};
 cx.consume_fuel(u64::try_from(work).map_err(|_|ValueError::invariant("proof Work overflow"))?);let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(())
}
#[test]
fn actual_funded_proof_uses_original_job_and_closes(){
 let r=|num|ObjRef{num,gen:0};let entry=|key:&str,value|PdfDictEntry::new(key,value);let name="layout.layout.json";
 let root=PdfObject::Dict(vec![entry("Names",PdfObject::Array(vec![PdfObject::Str(name.as_bytes().to_vec()),PdfObject::Ref(r(3))]))]);
 let objects=vec![PdfIndirectObject{id:r(3),value:PdfObject::Dict(vec![entry("F",PdfObject::Text(name.into())),entry("EF",PdfObject::Dict(vec![entry("F",PdfObject::Ref(r(4)))]))])},PdfIndirectObject{id:r(4),value:PdfObject::Stream{dict:vec![entry("Type",PdfObject::Name("EmbeddedFile".into())),entry("Subtype",PdfObject::Name("application/json".into())),entry("Length",PdfObject::Ref(r(5)))],data:standards::v1_7::subsets::base::schema::snapshot::model::stream_bytes(b"{}"),filters:vec![]}},PdfIndirectObject{id:r(5),value:PdfObject::Int(2)}];
 let limits=PdfAttachmentProofLimits{tree:PdfNameTreeLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_depth:8,maximum_references:8,maximum_pairs:8},names:PdfNameIndexLimits{maximum_names:8,maximum_name_bytes:64,maximum_total_bytes:512,slots:16},file:PdfFileSpecLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_name_bytes:64}};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(1803),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut proof=PdfFundedAttachmentProofState::new(&objects,&root,name,limits,PdfFundedAttachmentProofState::birth_bytes()).unwrap().unwrap();
 for _ in 0..30000{if !matches!(proof.event(),PdfAttachmentProofEvent::Pending){break}let(d,_)=proof.next_demand().unwrap();caller.turn(grant(),|cx|drive(cx,d,&mut proof,&objects,&root,name)).unwrap();}
 assert!(matches!(proof.event(),PdfAttachmentProofEvent::Complete(stream) if stream.reference==r(4)));
 caller.turn(grant(),|cx|{
  let mut limited=grant();limited.maximum_copy_bytes=0;
  let Some((result,work))=cx.with_original_source_effect(limited,|_,effect|proof.admit_payload_paid(&objects,&root,name,"application/json",2,effect))? else{return Ok(())};
  assert_eq!(work,0);let(value,progress)=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;assert!(value.unwrap().is_none());assert_eq!(progress.copied_bytes,0);Ok(())
 }).unwrap();
 let changed:Vec<PdfIndirectObject>=Vec::new();
 caller.turn(grant(),|cx|{
  let(d,_)=PdfFundedAttachmentProofState::payload_admission_demand();cx.admit_supply(d)?;let g=cx.retained_grant();
  let mut refusal=None;
  let Some((turn,work))=cx.with_original_source_effect(g,|_,effect|{
   let before=effect.performed_work();
   let result:Result<semio_framework_value::RetainedCloneStep,ValueError>=(||{let (value,progress)=proof.admit_payload_paid(&changed,&root,name,"application/json",2,effect)?;refusal=value.err();Ok(semio_framework_value::RetainedCloneStep::Progress(progress))})();
   semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_work()-before}
  })? else{return Ok(())};
  assert_eq!(work,1);assert_eq!(turn.work,work);let settled=receive_original_retained_work(cx,turn)?;assert_eq!(settled.progress().copied_bytes,0);assert!(matches!(refusal,Some(attachment_root::PdfAttachmentPayloadError::Unproven)));Ok(())
 }).unwrap();
 let mut paid_payload=None;
 caller.turn(grant(),|cx|{
  let(d,_)=PdfFundedAttachmentProofState::payload_admission_demand();cx.admit_supply(d)?;let g=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(g,|_,effect|proof.admit_payload_paid(&objects,&root,name,"application/json",2,effect))? else{return Ok(())};
  cx.consume_fuel(work as u64);let (value,progress)=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;paid_payload=value.unwrap();Ok(())
 }).unwrap();
 let mut paid_payload=paid_payload.unwrap();let mut paid_found=false;
 for _ in 0..8{caller.turn(grant(),|cx|{
  let g=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(g,|_,effect|{let turn=paid_payload.advance_paid(&objects,effect)?;Ok::<_,ValueError>(turn.result.map(|value|value.is_some()))})? else{return Ok(())};
  cx.consume_fuel(work as u64);paid_found=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?.unwrap();Ok(())
 }).unwrap();if paid_found{break}}assert!(paid_found);
 #[cfg(feature="combined-copy")]
 {
  use semio_framework_value::RetainedWorkPoll;
  let mut copy=pdf_attachment_copy_proof::AttachmentCopy::new(2);
  for _ in 0..32{
   if copy.completed().is_some(){break}
   caller.turn(grant(),|cx|{
    let d=copy.next_demand_bound()?;cx.admit_supply(d)?;let g=cx.retained_grant();
    let Some((turn,work))=cx.with_original_source_effect(g,|_,effect|{
     let before=effect.performed_work();let turn=paid_payload.advance_paid(&objects,effect)?;let bytes=turn.result.map_err(|_|ValueError::invariant("payload refused"))?.ok_or_else(||ValueError::invariant("payload not ready"))?;
     let mut copied=copy.advance(bytes,effect);copied.work=effect.performed_work()-before;Ok::<_,ValueError>(copied)
    })? else{return Ok(())};
    let turn=turn.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(())
   }).unwrap();
  }
  assert_eq!(copy.completed(),Some(b"{}".as_slice()));
  caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{
   let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|copy.begin_close(effect))? else{return Ok(())};assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(())
  })).unwrap();
  for _ in 0..10000{if copy.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{
   let Some((poll,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|copy.close_step(4096,effect))? else{return Ok(())};
   match poll{RetainedWorkPoll::Complete(turn)=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;},RetainedWorkPoll::Pending{work:pending}=>{assert_eq!(pending,work);cx.consume_work(work);}}Ok(())
  })).unwrap();}assert!(copy.terminal_is_empty());
 }
 #[cfg(feature="combined-copy")]
 {
  let mut copy=pdf_attachment_copy_proof::AttachmentCopy::new(2);
  for copying in [false,true] {
   caller.turn(grant(),|cx|{
    let mut refusal=None;let mut loan=false;let g=cx.retained_grant();
    let Some((turn,work))=cx.with_original_source_effect(g,|_,effect|{
     let before=effect.performed_work();
     let result:Result<semio_framework_value::RetainedCloneStep,ValueError>=(||{
      match paid_payload.advance_paid(&changed,effect)?.result {
       Ok(Some(source)) if copying=>copy.advance(source,effect).result,
       Ok(Some(_))=>{loan=true;Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))},
       Ok(None)=>Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),
       Err(error)=>{refusal=Some(error);Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}
      }
     })();
     semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_work()-before}
    })? else{return Ok(())};
    assert_eq!(work,1);assert_eq!(turn.work,work);let settled=receive_original_retained_work(cx,turn)?;
    assert_eq!(settled.progress(),Default::default());assert!(matches!(refusal,Some(attachment_root::PdfAttachmentPayloadError::Unproven)));assert!(!loan);assert_eq!(copy.copied_bytes(),0);Ok(())
   }).unwrap();
  }
  caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{
   let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|copy.begin_close(effect))? else{return Ok(())};assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(())
  })).unwrap();
  for _ in 0..10000{if copy.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{
   let Some((poll,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|copy.close_step(4096,effect))? else{return Ok(())};
   match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>{assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;},semio_framework_value::RetainedWorkPoll::Pending{work:pending}=>{assert_eq!(pending,work);cx.consume_work(work);}}Ok(())
  })).unwrap();}assert!(copy.terminal_is_empty());
 }
 let mut payload=proof.unfiltered_payload_state(&objects,&root,name,"application/json",2,attachment_root::PdfAttachmentPayloadState::birth_bytes()).unwrap().unwrap();
 assert!(matches!(payload.advance(&objects,0).result,Ok(None)));
 let mut matched=false;for _ in 0..8{let turn=payload.advance(&objects,1);if let Ok(Some(bytes))=turn.result{assert_eq!(bytes.contiguous_at(0).unwrap(),b"{}");matched=true;break}}assert!(matched);
 assert!(proof.unfiltered_payload_state(&changed,&root,name,"application/json",2,attachment_root::PdfAttachmentPayloadState::birth_bytes()).is_err());
 proof.begin_close();for _ in 0..10000{if proof.terminal_is_empty(){break}let(d,_)=proof.next_demand().unwrap();caller.turn(grant(),|cx|cx.with_original_retirement(|cx|drive(cx,d,&mut proof,&objects,&root,name))).unwrap();}assert!(proof.terminal_is_empty());caller.retire(grant());
}

#[test]
fn funded_proof_rejects_duplicate_tree_and_retires_at_cancellation_frontiers(){
 let r=|num|ObjRef{num,gen:0};let entry=|key:&str,value|PdfDictEntry::new(key,value);let name="layout.layout.json";
 let root=PdfObject::Dict(vec![entry("Names",PdfObject::Array(vec![PdfObject::Str(name.as_bytes().to_vec()),PdfObject::Ref(r(3)),PdfObject::Str(name.as_bytes().to_vec()),PdfObject::Ref(r(3))]))]);
 let objects=vec![PdfIndirectObject{id:r(3),value:PdfObject::Dict(vec![entry("F",PdfObject::Text(name.into())),entry("EF",PdfObject::Dict(vec![entry("F",PdfObject::Ref(r(4)))]))])},PdfIndirectObject{id:r(4),value:PdfObject::Stream{dict:vec![],data:Default::default(),filters:vec![]}}];
 let limits=PdfAttachmentProofLimits{tree:PdfNameTreeLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_depth:8,maximum_references:8,maximum_pairs:8},names:PdfNameIndexLimits{maximum_names:8,maximum_name_bytes:64,maximum_total_bytes:512,slots:16},file:PdfFileSpecLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_name_bytes:64}};
 for cut in [0,1,3,7,30,80,200,usize::MAX]{
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(1804),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut proof=PdfFundedAttachmentProofState::new(&objects,&root,name,limits,PdfFundedAttachmentProofState::birth_bytes()).unwrap().unwrap();
  let mut turns=0;while turns<cut&&matches!(proof.event(),PdfAttachmentProofEvent::Pending){let(d,_)=proof.next_demand().unwrap();caller.turn(grant(),|cx|drive(cx,d,&mut proof,&objects,&root,name)).unwrap();turns+=1;assert!(turns<30000);}
  if cut==usize::MAX{assert!(matches!(proof.event(),PdfAttachmentProofEvent::Refused(PdfAttachmentProofError::Duplicate)));}else{caller.cancel().cancel_now();}
  proof.begin_close();for _ in 0..10000{if proof.terminal_is_empty(){break}let(d,_)=proof.next_demand().unwrap();caller.turn(grant(),|cx|cx.with_original_retirement(|cx|drive(cx,d,&mut proof,&objects,&root,name))).unwrap();}assert!(proof.terminal_is_empty(),"cut {cut}");caller.retire(grant());
 }
}

#[test]
fn allocation_error_receipt_is_settled_then_backing_is_retired(){
 let name="layout.layout.json";let root=PdfObject::Dict(vec![]);let objects=vec![];
 let limits=PdfAttachmentProofLimits{tree:PdfNameTreeLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_depth:8,maximum_references:8,maximum_pairs:8},names:PdfNameIndexLimits{maximum_names:8,maximum_name_bytes:64,maximum_total_bytes:512,slots:16},file:PdfFileSpecLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_name_bytes:64}};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(1805),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut proof=PdfFundedAttachmentProofState::new(&objects,&root,name,limits,PdfFundedAttachmentProofState::birth_bytes()).unwrap().unwrap();
 caller.turn(grant(),|cx|{
  let(d,_)=proof.next_demand().unwrap();cx.admit_supply(d)?;let g=cx.retained_grant();let before=cx.retained_progress().retained_capacity_bytes;
  let Some((result,work))=cx.with_original_source_effect(g,|_,effect|{let mut reply=None;let token=OriginalEffectReply::borrow(&mut reply)?;
   #[cfg(feature="allocator-refusal")] let (turn,heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||proof.fail_after_first_allocation(effect,token));
   #[cfg(not(feature="allocator-refusal"))] let turn=proof.fail_after_first_allocation(effect,token);
   drop(turn?);
   #[cfg(feature="allocator-refusal")] assert_eq!(heap,(65536,0));
   assert_eq!(*effect.actual(),Some(65536));reply.take().ok_or_else(||ValueError::invariant("missing injected proof reply"))?})? else{panic!("Source effect unavailable")};
  let error=receive_original_retained_work(cx,semio_framework_value::retained_clone::RetainedWorkOutcome{result,work}).expect_err("injected allocation failure");
  assert_eq!(error.effects.retained_capacity_bytes,65536);assert_eq!(cx.retained_progress().retained_capacity_bytes-before,65536);Ok(())
 }).unwrap();
 let mut released=0;proof.begin_close();for _ in 0..10000{if proof.terminal_is_empty(){break}let(d,_)=proof.next_demand().unwrap();caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let before=cx.retained_progress().released_bytes;drive(cx,d,&mut proof,&objects,&root,name)?;released+=cx.retained_progress().released_bytes-before;Ok(())})).unwrap();}assert!(proof.terminal_is_empty());assert_eq!(released,65536);caller.retire(grant());
}

#[test]
#[cfg(feature="allocator-refusal")]
fn allocator_refusal_returns_zero_capacity_and_closes(){
 let name="layout.layout.json";let root=PdfObject::Dict(vec![]);let objects=vec![];
 let limits=PdfAttachmentProofLimits{tree:PdfNameTreeLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_depth:8,maximum_references:8,maximum_pairs:8},names:PdfNameIndexLimits{maximum_names:8,maximum_name_bytes:64,maximum_total_bytes:512,slots:16},file:PdfFileSpecLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_name_bytes:64}};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(1806),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut proof=PdfFundedAttachmentProofState::new(&objects,&root,name,limits,PdfFundedAttachmentProofState::birth_bytes()).unwrap().unwrap();
 caller.turn(grant(),|cx|{
  let(d,_)=proof.next_demand().unwrap();cx.admit_supply(d)?;let g=cx.retained_grant();let before=cx.retained_progress().retained_capacity_bytes;
  let Some((result,work))=cx.with_original_source_effect(g,|_,effect|{let mut reply=None;let token=OriginalEffectReply::borrow(&mut reply)?;let(result,attempts)=semio_framework_value_testing_allocator::refuse_one_allocation_on_this_thread(||proof.advance_into(&objects,&root,name,effect,token));drop(result?);assert_eq!(attempts,1);assert_eq!(*effect.actual(),Some(0));reply.take().ok_or_else(||ValueError::invariant("missing refused allocation reply"))?})? else{panic!("Source effect unavailable")};
  let error=receive_original_retained_work(cx,semio_framework_value::retained_clone::RetainedWorkOutcome{result,work}).expect_err("allocator refusal");
  assert_eq!(error.effects.retained_capacity_bytes,0);assert_eq!(cx.retained_progress().retained_capacity_bytes,before);Ok(())
 }).unwrap();
 proof.begin_close();assert!(proof.terminal_is_empty());caller.retire(grant());
}

#[test]
fn paid_payload_params_match_neutral_vectors(){
 let r=|num|ObjRef{num,gen:0};let entry=|key:&str,value|PdfDictEntry::new(key,value);let name="layout.layout.json";
 let limits=PdfAttachmentProofLimits{tree:PdfNameTreeLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_depth:8,maximum_references:8,maximum_pairs:8},names:PdfNameIndexLimits{maximum_names:8,maximum_name_bytes:64,maximum_total_bytes:512,slots:16},file:PdfFileSpecLimits{maximum_objects:8,maximum_entries:8,maximum_key_bytes:32,maximum_name_bytes:64}};
 for row in include_str!("../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/unfiltered-payload.tsv").lines().filter(|row|row.starts_with("params-")){
  let(case,expected)=row.split_once('\t').unwrap();let n=|s:&str|PdfObject::Name(s.into());
  let root=PdfObject::Dict(vec![entry("Names",PdfObject::Array(vec![PdfObject::Str(name.as_bytes().to_vec()),PdfObject::Ref(r(3))]))]);
  let media=if case=="params-long-media"{"m".repeat(127)}else{"application/json".into()};
  let length=if case=="params-indirect"||case=="params-indirect-wrong-length"{PdfObject::Ref(r(5))}else{PdfObject::Int(2)};
  let mut dict=vec![entry("Type",n("EmbeddedFile")),entry("Subtype",n(&media)),entry("Length",length)];
  let params=match case{
   "params-exact"|"params-long-media"|"params-indirect"|"params-indirect-wrong-length"|"params-duplicate"|"params-filtered"|"params-filtered-array"=>PdfObject::Dict(vec![entry("Size",PdfObject::Int(2))]),
   "params-wrong-size"=>PdfObject::Dict(vec![entry("Size",PdfObject::Int(3))]),
   "params-negative"=>PdfObject::Dict(vec![entry("Size",PdfObject::Int(-1))]),
   "params-noninteger"=>PdfObject::Dict(vec![entry("Size",PdfObject::Text("2".into()))]),
   "params-wrong-key"=>PdfObject::Dict(vec![entry("Other",PdfObject::Int(2))]),
   "params-duplicate-size"=>PdfObject::Dict(vec![entry("Size",PdfObject::Int(2)),entry("Size",PdfObject::Int(2))]),
   "params-empty"=>PdfObject::Dict(vec![]),"params-reference"=>PdfObject::Ref(r(4)),
   "params-extra"=>PdfObject::Dict(vec![entry("Size",PdfObject::Int(2)),entry("Other",PdfObject::Int(0))]),_=>panic!("unknown case")};
  dict.push(entry("Params",params));if case=="params-duplicate"{dict.push(entry("Params",PdfObject::Dict(vec![entry("Size",PdfObject::Int(2))])))}if case=="params-filtered"{dict.push(entry("Filter",n("FlateDecode")))}
  let filters=if case=="params-filtered-array"{vec![PdfStreamFilter::AsciiHex]}else{vec![]};
  let mut objects=vec![PdfIndirectObject{id:r(3),value:PdfObject::Dict(vec![entry("F",PdfObject::Text(name.into())),entry("EF",PdfObject::Dict(vec![entry("F",PdfObject::Ref(r(4)))]))])},PdfIndirectObject{id:r(4),value:PdfObject::Stream{dict,data:standards::v1_7::subsets::base::schema::snapshot::model::stream_bytes(b"{}"),filters}}];
  if case=="params-indirect"||case=="params-indirect-wrong-length"{objects.push(PdfIndirectObject{id:r(5),value:PdfObject::Int(if case=="params-indirect-wrong-length"{3}else{2})}); }
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(1810),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut proof=PdfFundedAttachmentProofState::new(&objects,&root,name,limits,PdfFundedAttachmentProofState::birth_bytes()).unwrap().unwrap();
  for _ in 0..30000{if !matches!(proof.event(),PdfAttachmentProofEvent::Pending){break}let(d,_)=proof.next_demand().unwrap();caller.turn(grant(),|cx|drive(cx,d,&mut proof,&objects,&root,name)).unwrap();}assert!(matches!(proof.event(),PdfAttachmentProofEvent::Complete(_)),"{case}");
  let mut detected=None;let mut admitted=None;caller.turn(grant(),|cx|{let(d,bound)=PdfFundedAttachmentProofState::payload_admission_demand();cx.admit_supply(d)?;let g=cx.retained_grant();
   let Some((result,work))=cx.with_original_source_effect(g,|_,effect|proof.admit_payload_paid(&objects,&root,name,&media,2,effect))? else{return Ok(())};
   assert!(work<=bound as u128);cx.consume_fuel(work as u64);let(value,progress)=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;detected=Some(match value{Ok(Some(state))=>{admitted=Some(state);"payload"},Err(attachment_root::PdfAttachmentPayloadError::Shape)=>"shape",_=>"unexpected"});Ok(())}).unwrap();
  if admitted.is_some(){let mut ready=false;for _ in 0..8{caller.turn(grant(),|cx|{let g=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(g,|_,effect|{let turn=admitted.as_mut().unwrap().advance_paid(&objects,effect)?;let result=match turn.result{Ok(Some(bytes))=>Some(if bytes.contiguous_at(0)==Some(b"{}".as_slice()){ "payload" }else{ "unexpected" }),Ok(None)=>None,Err(attachment_root::PdfAttachmentPayloadError::Shape)=>Some("shape"),Err(_)=>Some("unexpected")};Ok::<_,ValueError>((turn.work,result))})? else{return Ok(())};cx.consume_fuel(work as u64);let(paid,terminal)=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;assert_eq!(paid as u128,work);if let Some(terminal)=terminal{detected=Some(terminal);ready=true;}Ok(())}).unwrap();if ready{break}}assert!(ready,"{case}");
   caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let bytes=std::mem::size_of::<Option<attachment_root::PdfAttachmentPayloadState>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};cx.admit_supply(d)?;let g=cx.retained_grant();
    let Some((turn,work))=cx.with_original_source_effect(g,|_,effect|{let before=effect.performed_work();let result:Result<semio_framework_value::RetainedCloneStep,ValueError>=(||{if !effect.performed(1)?{return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}admitted=None;Ok(semio_framework_value::RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))})();semio_framework_value::RetainedWorkOutcome{result,work:effect.performed_work()-before}})? else{return Ok(())};assert_eq!(turn.work,work);receive_original_retained_work(cx,turn)?;Ok(())})).unwrap();assert!(admitted.is_none());}
  proof.begin_close();for _ in 0..10000{if proof.terminal_is_empty(){break}let(d,_)=proof.next_demand().unwrap();caller.turn(grant(),|cx|cx.with_original_retirement(|cx|drive(cx,d,&mut proof,&objects,&root,name))).unwrap();}assert!(proof.terminal_is_empty());caller.retire(grant());assert_eq!(detected,Some(expected),"{case}");
 }
}
