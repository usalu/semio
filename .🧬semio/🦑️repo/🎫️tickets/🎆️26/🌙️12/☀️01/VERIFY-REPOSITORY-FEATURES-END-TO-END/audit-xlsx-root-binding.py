"""🧪 Exercise actual root, physical part lookup, and authored insertion with shaped Store ownership."""
from pathlib import Path
import re,runpy,shutil,subprocess,tempfile
root=Path(__file__).parent
parts=runpy.run_path(str(root/'audit-xlsx-sparse-worksheet-target.py'))
header,prefix,law=parts['header'],parts['prefix'],parts['law']
header=header.replace('pub struct XmlNodeDiff;pub struct XmlChildrenDiff;', 'pub use crate::{XmlNodeDiff,XmlChildrenDiff};')
header=header.replace("Some(retained_clone::Invocation)", "Some(retained_clone::Invocation(self.work==0))").replace("pub struct Invocation;impl Invocation{pub fn mode(self)->OriginalEffectCallbackMode{OriginalEffectCallbackMode::Receive}", "pub struct Invocation(pub bool);impl Invocation{pub fn mode(self)->OriginalEffectCallbackMode{if self.0{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}}")
law=law.replace("output.value=Some(std::ptr::NonNull::from(children));", "output.value=Some(std::ptr::NonNull::from(children));if SHAPED_ALIAS_PENDING.with(|flag|flag.replace(false)){output.id.3=usize::MAX;return Ok(reply.pending())}")
law=law.replace("*output=Some(Self{parent:parent.get() as *const _ as usize,available:true});", "*output=Some(Self{parent:parent.get() as *const _ as usize,available:!SHAPED_CLONE_DEFERRED.with(|flag|flag.replace(false))});")
header=header.replace("pub slot:&'a mut Option<Result<T,E>>}", "pub slot:&'a mut Option<Result<T,E>>,pub normalize:fn(T)->T}").replace("Ok(Self{slot})", "Ok(Self{slot,normalize:|value|value})").replace("*self.slot=Some(x);", "*self.slot=Some(x.map(self.normalize));")
header=header.replace('pub mod retained_clone{','pub mod retained_clone{pub use crate::RetainedCloneClose;',1)
law += "\npub mod capture_receiver{use super::*;#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetCaptureReceiveStage{Handback,Metadata(WorksheetCaptureMetadata),Semantic,Acknowledgement,TransferSemanticFailure}#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetCaptureMetadata{Bind}#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetCaptureCloseStage{Handback}#[derive(Default)]pub struct WorksheetCaptureReceiver(Option<RetainedXmlChildrenClone>);impl WorksheetCaptureReceiver{pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:9,depth:1}}pub fn receive_stage(&self)->Result<WorksheetCaptureReceiveStage,ValueError>{Ok(if SHAPED_METADATA_STAGE.with(|v|v.get()){WorksheetCaptureReceiveStage::Metadata(WorksheetCaptureMetadata::Bind)}else{WorksheetCaptureReceiveStage::Handback})}pub fn receive_quote(&self)->Result<(WorksheetCaptureReceiveStage,RetirementDemand,u64),ValueError>{Ok((self.receive_stage()?,Self::birth_demand(),1))}pub fn terminal_is_empty(&self)->bool{self.0.is_none()}pub fn original_source(&self)->Option<retained_clone::Turn>{self.0.as_ref().map(|_|retained_clone::Turn(1))}pub fn begin(&mut self,_:&commit_sources::WorksheetCommitSources,clone:&mut Option<RetainedXmlChildrenClone>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{self.0=clone.take();RetainedWorkOutcome{result:Ok(Some(Default::default())),work:1}}pub fn advance_receiving(&mut self,_:&commit_sources::WorksheetCommitSources,_:&mut native_decoding::NativeDecodeControl<'_>)->Result<native_decoding::NativeReceivingEffectState,ValueError>{unreachable!()}pub fn transfer_semantic_failure<'r>(&mut self,_:&mut Option<native_decoding::NativeReceivingEffectOutcome<ValueError>>,_:&mut RetainedAllocationEffect<'_>,_:retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{unreachable!()}pub fn close_quote(&self)->Result<(WorksheetCaptureCloseStage,RetirementDemand,u64),ValueError>{Ok((WorksheetCaptureCloseStage::Handback,Self::birth_demand(),1))}pub fn close_local(&mut self,_:&commit_sources::WorksheetCommitSources,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{unreachable!()}pub fn advance_local(&mut self,_:&commit_sources::WorksheetCommitSources,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{unreachable!()}pub fn handback(&mut self,_:&commit_sources::WorksheetCommitSources,clone:&mut Option<RetainedXmlChildrenClone>,accepted:&mut bool,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{*clone=self.0.take();*accepted=true;RetainedWorkOutcome{result:Ok(Some(Default::default())),work:1}}}}\n"
header=header.replace('pub struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}', 'pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}')
prefix=prefix.replace('pub struct OriginalRetirementPoll;', 'pub type OriginalRetirementPoll=RetainedWorkPoll<RetainedCloneStep,OriginalRetirementFailure>;')

header=header.replace('pub struct RetainedWorkOutcome<T>{', 'pub struct RetainedWorkOutcome<T=RetainedCloneStep>{').replace('pub mod retained_children_clone{pub struct RetainedXmlChildrenClone;', 'pub mod retained_children_clone{pub use crate::{RetainedXmlChildrenClone,RetainedXmlChildrenClose};').replace('pub mod retained_children_source{pub struct RetainedXmlChildrenSource;}', 'pub mod retained_children_source{pub use crate::RetainedXmlChildrenSource;}')
law=law.replace("pub struct WorksheetIndexedEdit{pub parent:usize,pub addition:usize,pub index:usize}", "pub struct WorksheetIndexedEdit{pub parent:usize,pub addition:usize,pub index:usize,pub planned:bool}")
law=law.replace("Some(Self{parent,addition:added.get() as *const _ as usize,index})","Some(Self{parent,addition:added.get() as *const _ as usize,index,planned:false})")
law=law.replace("WorksheetIndexedEdit{parent:0,addition:0,index:0}","WorksheetIndexedEdit{parent:0,addition:0,index:0,planned:false}")
law=law.replace("WorksheetIndexedEdit{parent:parent.get() as *const _ as usize,addition:authored_node.get() as *const _ as usize,index:1}","WorksheetIndexedEdit{parent:parent.get() as *const _ as usize,addition:authored_node.get() as *const _ as usize,index:1,planned:false}")
law=law.replace("WorksheetIndexedEdit{parent:edit.parent,addition:0,index:1}","WorksheetIndexedEdit{parent:edit.parent,addition:0,index:1,planned:false}")
law=law.replace("RetainedWorkOutcome{result:Ok(IndexedEditStep::Admitted(RetainedCloneProgress{copied_bytes:11,copied_items:1})),work:3}", "self.planned=true;RetainedWorkOutcome{result:Ok(IndexedEditStep::Admitted(RetainedCloneProgress{copied_bytes:11,copied_items:1})),work:3}")
law=law.replace('pub mod candidate_slot{pub struct WorksheetCandidateAllocation;}', 'pub mod candidate_slot{use super::*;pub struct WorksheetCandidateAllocation;pub struct WorksheetCandidateSlot;impl WorksheetCandidateSlot{pub fn new()->Self{Self}pub fn birth_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:9,depth:1}}pub fn birth_work_demand(&self)->u64{1}pub fn advance(&mut self,out:&mut Option<WorksheetCandidateAllocation>,effect:&mut RetainedAllocationEffect<\'_>)->RetainedWorkOutcome{assert!(effect.performed(1).unwrap());*out=Some(WorksheetCandidateAllocation);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:9})),work:1}}pub fn terminal_is_empty(&self)->bool{true}}}')
law=law.replace("pub mod indexed_insertion{", "pub mod indexed_insertion{pub struct WorksheetIndexedRetirement<'a>(pub std::marker::PhantomData<&'a ()>);")
law += r"""
pub struct RetainedCloneClose{active:bool,pending:bool}
impl RetainedCloneClose{
 pub fn vacant()->Self{Self{active:false,pending:false}}
 pub fn is_empty(&self)->bool{!self.active}
 pub fn next_owner_demands<T>(&self,present:bool,_:&Option<retained_clone::RetainedCloneBinding>,_:usize)->Result<RetirementDemand,ValueError>{assert!(self.active||present);Ok(RetirementDemand{copy_bytes:2,depth:1})}
 pub fn next_owner_work<T>(&self,present:bool,_:&Option<retained_clone::RetainedCloneBinding>,_:usize)->Result<u64,ValueError>{assert!(self.active||present);Ok(1)}
 pub fn begin_granted<T>(&mut self,value:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{
     assert!(self.is_empty());assert!(effect.performed(1).unwrap());assert!(value.take().is_some());self.active=true;
     RetainedWorkOutcome{result:Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:2}))),work:1}
 }
 pub fn requires_original_birth(&self)->bool{false}
 pub fn requires_original_control(&self)->bool{false}
 pub fn step_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{panic!("no birth in shaped retirement")}
 pub fn step_into<'r>(&mut self,_:usize,effect:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
     assert!(self.active&&!self.pending);assert!(effect.performed(1)?);self.pending=true;Ok(reply.pending())
 }
 pub fn recover_step_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{
     assert!(self.active&&self.pending);self.active=false;self.pending=false;Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))
 }
 pub fn step_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{panic!("no loan in shaped retirement")}
 pub fn recover_step_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>)->Result<indexed_edit::Done<'r>,ValueError>{panic!("no loan in shaped retirement")}
}
impl candidate_slot::WorksheetCandidateSlot{
 pub fn close_demand(&self)->RetirementDemand{Default::default()}
 pub fn close_work_demand(&self)->u64{0}
 pub fn close(&mut self,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{panic!("no slot in shaped retirement")}
}
impl<'a,E> retained_clone::OriginalEffectReply<'a,RetainedCloneStep,E>{pub fn progress(mut self)->Self{self.normalize=|step|RetainedCloneStep::Progress(step.progress());self}}
struct ShapedCaptureSelection;
impl ShapedCaptureSelection{
 fn demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}
 fn work(&self)->u64{1}
}
thread_local!{
 static SHAPED_ALIAS_PENDING:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
 static SHAPED_CLONE_DEFERRED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
pub enum RetainedXmlChildrenClose{Begin,Cursor,Source,Output,Owner}
impl RetainedXmlChildrenClone{
 fn close_stage(&self)->RetainedXmlChildrenClose{if self.available{RetainedXmlChildrenClose::Begin}else{RetainedXmlChildrenClose::Owner}}
 fn begin_close_demand(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((Self::release_demand(),1))}
 fn begin_close_into<'a>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'a>,recover:bool)->Result<indexed_edit::Done<'a>,ValueError>{
     assert!(!recover&&self.available);assert!(effect.performed(1)?);self.available=false;
     Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))
 }
 fn close_original_demand(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{panic!("no recursive child in shaped clone close")}
 fn close_demand(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{panic!("no recursive child in shaped clone close")}
 fn requires_original_control(&self)->bool{false}
 fn requires_original_birth(&self)->bool{false}
 fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{panic!("no birth in shaped clone")}
 fn source_retirement_ref(&self)->Option<&retained_clone::RetainedOwnedProjectionAdmission<Vec<XmlNode>>>{None}
 fn source_retirement(&mut self)->Option<&mut retained_clone::RetainedOwnedProjectionAdmission<Vec<XmlNode>>>{None}
 fn close_original_into<'a>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'a>,_:bool)->Result<indexed_edit::Done<'a>,ValueError>{panic!("no loan in shaped clone")}
 fn close_into<'a>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'a>,_:bool)->Result<indexed_edit::Done<'a>,ValueError>{panic!("no recursive child in shaped clone close")}
 fn retire_output(&mut self,_:&mut RetainedCloneClose,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{panic!("no output in shaped clone close")}
 fn release_demand()->RetirementDemand{RetirementDemand{copy_bytes:2,depth:1}}
 fn release(owner:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
     assert!(effect.performed(1).unwrap());assert!(!owner.take().unwrap().available);
     RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:2})),work:1}
 }
 fn selection(&self,_:usize,_:u64)->Result<ShapedCaptureSelection,ValueError>{Ok(ShapedCaptureSelection)}
 fn advance_into<'a>(&mut self,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'a>,recover:bool)->Result<indexed_edit::Done<'a>,ValueError>{
     assert_eq!(self.available,recover);
     if recover{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))));}
     assert!(effect.performed(1)?);self.available=true;Ok(reply.pending())
 }
}
impl RetainedXmlChildrenSource{
 fn recover_into<'a>(&self,alias:&mut retained_clone::RetainedOwnedProjectionAdmission<Vec<XmlNode>>,reply:retained_clone::OriginalEffectReply<'a,RetainedCloneStep,ValueError>)->Result<retained_clone::OriginalEffectReplyComplete<'a,RetainedCloneStep,ValueError>,ValueError>{
     assert_eq!(alias.id.3,usize::MAX);assert!(alias.value.is_some());alias.id.3=0;
     Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
 }
}
impl<T> retained_clone::RetainedOwnedProjectionAdmission<T> {
 pub fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:2,depth:1})}
 pub fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
 pub fn requires_original_control(&self)->bool{false}
 pub fn close_into<'a>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'a>)->Result<indexed_edit::Done<'a>,ValueError>{
   assert_ne!(self.id.3,usize::MAX);
   assert!(effect.performed(1)?);
   if body==13 {
     self.id.3=usize::MAX;
     return Ok(reply.pending());
   }
   assert!(self.value.take().is_some());
   Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:2}))))
 }
 pub fn recover_close_into<'a>(&mut self,body:usize,_:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'a>)->Result<indexed_edit::Done<'a>,ValueError>{
   assert_eq!(body,13);
   assert_eq!(self.id.3,usize::MAX);
   assert!(self.value.take().is_some());
   Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:2}))))
 }
 pub fn close_original_into<'a>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'a>)->Result<indexed_edit::Done<'a>,ValueError>{panic!("no loan in shaped alias")}
 pub fn recover_close_original_into<'a>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'a>)->Result<indexed_edit::Done<'a>,ValueError>{panic!("no loan in shaped alias")}
}
"""
law += """
impl candidate_slot::WorksheetCandidateAllocation{pub fn handback_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}pub fn handback(_:&mut Option<Self>,_:&mut Option<Box<Option<Vec<XmlNode>>>>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}}
impl indexed_insertion::WorksheetIndexedEdit{pub fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}pub fn begin_close(&mut self,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}pub fn retirement_demands(&self,_:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{Ok(None)}pub fn retirement<'a>(&'a mut self,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&RetainedAllocationEffect<'_>)->Result<Option<indexed_insertion::WorksheetIndexedRetirement<'a>>,ValueError>{Ok(None)}pub fn candidate_handback_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}pub fn handback_candidate(&mut self,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&mut Option<Box<Option<Vec<XmlNode>>>>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}}
"""
law=law.replace('pub const fn stage_swap_work()->u64{3}', 'pub fn terminal_is_empty(&self)->bool{true}pub const fn stage_swap_work()->u64{3}',1)
law=law.replace('impl RetainedXmlChildrenSource{', 'impl RetainedXmlChildrenSource{pub fn retire(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<\'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{assert!(effect.performed(2).unwrap());*out=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:9})),work:2}}',1)

prefix=prefix.replace('pub enum XmlNode{Element{children:Vec<XmlNode>},Text}', 'pub struct XmlAttr{name:String,value:String}pub enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text}')
law=law.replace('fn element(children:Vec<XmlNode>)->XmlNode{XmlNode::Element{children}}', 'fn element_named(name:&str,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:vec![XmlAttr{name:"xmlns".into(),value:SML_NS.into()}],children}} fn element(children:Vec<XmlNode>)->XmlNode{element_named("worksheet",children)}').replace('XmlNode::Element{children}', 'XmlNode::Element{children,..}')
names=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs').resolve()
rootname=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/worksheet-root-name.rs').resolve()
pathname=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/worksheet-path-name.rs').resolve()
law=law.replace('fn element(children:',r'''pub type RetainedCloneGrant=retained_clone::RetainedCloneGrant;
pub enum RetainedWorkPoll<T=RetainedCloneStep,E=OriginalRetirementFailure>{Complete(RetainedWorkOutcome<T,E>),Pending{work:u128}}
pub mod native_decoding{pub type NativeReceivingEffectOutcome<E>=crate::RetainedWorkOutcome<crate::RetainedCloneStep,E>;pub struct NativeDecodeControl<'a>(pub std::marker::PhantomData<&'a ()>);pub enum NativeReceivingEffectState{Pending{work:u128},Ready{work:u128}}impl NativeDecodeControl<'_>{pub fn actual_work(&self)->u128{0}}pub struct OriginalConstructionPostProof<'a>{p:std::marker::PhantomData<&'a()>}}
pub mod indexed_edit{pub type Reply<'a>=crate::retained_clone::OriginalEffectReply<'a,crate::RetainedCloneStep,crate::OriginalRetirementFailure>;pub type Done<'a>=crate::retained_clone::OriginalEffectReplyComplete<'a,crate::RetainedCloneStep,crate::OriginalRetirementFailure>;}
impl indexed_insertion::WorksheetIndexedEdit{
 pub fn receive_removal(_parent:retained_clone::RetainedCloneRef<'_,XmlNode>,_node:retained_clone::RetainedCloneRef<'_,XmlNode>,_capture:&mut RetainedXmlChildrenClone,_candidate:&mut Option<candidate_slot::WorksheetCandidateAllocation>,_index:usize,_output:&mut Option<Self>,_effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{unreachable!()}
 pub fn receive_replacement(_parent:retained_clone::RetainedCloneRef<'_,XmlNode>,_node:retained_clone::RetainedCloneRef<'_,XmlNode>,_capture:&mut RetainedXmlChildrenClone,_candidate:&mut Option<candidate_slot::WorksheetCandidateAllocation>,_index:usize,_output:&mut Option<Self>,_effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{unreachable!()}
pub fn preparation_is_ready(&self)->bool{self.planned}
pub fn commit_pending(&self)->bool{false}
pub fn commit_complete(&self)->bool{false}
pub fn retirement_started(&self)->bool{false}
pub fn edit_retired(&self)->bool{false}
pub fn retirement_control(&self)->Result<(bool,bool),ValueError>{Ok((false,false))}
pub fn retirement_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{panic!("no birth in shaped index")}
}
impl indexed_insertion::WorksheetIndexedRetirement<'_>{
pub fn close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:indexed_edit::Reply<'r>,_:bool,_:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<indexed_edit::Done<'r>,ValueError>{Err(ValueError::invariant("no close in shaped index"))}
}
impl swap_transaction::WorksheetSwapTransaction{pub fn post_is_unissued(&self)->bool{true}}
impl indexed_insertion::WorksheetIndexedEdit{pub fn commit_requires_original_birth(&self)->bool{false}pub fn commit_requires_original_control(&self)->bool{false}pub fn commit_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(OriginalRetirementFailure),work:0})}}
impl indexed_insertion::WorksheetIndexedCommit<'_,'_>{pub fn advance_into<'r>(&mut self,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,reply:indexed_edit::Reply<'r>,_:bool,_:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<indexed_edit::Done<'r>,ValueError>{assert!(effect.performed(1)?);Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_bytes:2,copied_items:1}))))}}
impl swap_transaction::WorksheetSwapTransaction{pub fn handback_for_close(_:&mut Option<Self>,_:&mut Option<Vec<XmlNode>>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{Ok(None).into()}pub fn application_demand(&self,_:bool)->(RetirementDemand,u64){(RetirementDemand{copy_bytes:1,depth:1},1)}pub fn set_applied<S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:bool,_:retained_clone::RetainedCloneRef<'_,S>,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&mut S,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{Ok(None).into()}pub fn settle_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}pub fn post_pending(&self)->bool{false}pub fn post_demand(&self)->Option<(RetirementDemand,u64)>{None}pub fn recover_post<S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:retained_clone::RetainedCloneRef<'_,S>,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&mut S,_:&native_decoding::OriginalConstructionPostProof<'_>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}pub fn settle<S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:retained_clone::RetainedCloneRef<'_,S>,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&mut S,_:&native_decoding::OriginalConstructionPostProof<'_>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}pub fn is_accepted(&self)->bool{false}pub fn handback_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}pub fn handback<S:sparse_swap::WorksheetChildrenStorage>(_:&mut Option<Self>,_:retained_clone::RetainedCloneRef<'_,S>,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&mut S,_:&mut Option<Vec<XmlNode>>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}}
fn element(children:''',1).replace('Ok(None).into()', 'RetainedWorkOutcome{result:Ok(None),work:0}')
law=law.replace('fn element(children:',f'extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;#[path="{names}"] mod names;pub use names::{{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor}};pub mod revision{{pub use crate::{{WorksheetChildInsertion,WorksheetChildRemoval}};}}pub const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";pub const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";#[path="{rootname}"] pub mod worksheet_root_name;#[path="{pathname}"] pub mod worksheet_path_name;#[path="COMMIT_FRONTIER"] pub mod commit_source_frontier;#[path="CANDIDATE_FRONTIER"] pub mod candidate_frontier;\nfn element(children:',1)
header=header.replace('pub struct XlsxXmlPart{path:String,document:', 'pub struct XlsxXmlPart{path:String,content_type:String,document:')
prefix=prefix.replace('pub struct XlsxDiff{xml_parts:', 'pub struct XlsxDiff{opc:Option<()>,xml_parts:').replace('pub struct Delta{modified:', 'pub struct Delta{removed:Vec<()>,inserted:Vec<()>,moved:Vec<()>,modified:')
law=law.replace('matches!(node.get(),XmlNode::Text)', 'matches!(node.get(),XmlNode::Element{..})')
law=law.replace('let row=element(vec![XmlNode::Text]);let sheet=element(vec![element(vec![]),row]);','let row=element_named("row",vec![XmlNode::Text]);let sheet=element_named("sheetData",vec![element(vec![]),row]);').replace('XmlChildAdded{index:1,item:XmlNode::Text}', 'XmlChildAdded{index:1,item:element_named(if existing{"c"}else{"row"},vec![])}')
law=law.replace('XlsxDiff{xml_parts:', 'XlsxDiff{opc:None,xml_parts:').replace('Delta{modified:', 'Delta{removed:vec![],inserted:vec![],moved:vec![],modified:').replace('XlsxXmlPart{path:', 'XlsxXmlPart{content_type:"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml".into(),path:')
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs').read_text().split('pub mod retained_parts {\n',1)[1].split('\n// END_RETAINED_PARTS',1)[0].rsplit('\n}',1)[0].split('pub mod retained_root {\n',1)[1].rsplit('\n}',1)[0].replace('use super::super::{','use super::{',1)
law=law.replace('fn main(){','#[path="ROOT_SOURCE"] mod root_preflight;\nfn main(){',1)
marker='let target=Target{part:0,issuer:1,site:'
proof=r'''let empty=XlsxDiff{opc:None,xml_parts:None};assert!(matches!(root_preflight::root_shape(&empty),root_preflight::RootShape::Empty));let mut mixed=XlsxDiff{opc:Some(()),xml_parts:None};assert!(matches!(root_preflight::root_shape(&mixed),root_preflight::RootShape::Other));mixed.opc=None;mixed.xml_parts=Some(Delta{removed:vec![()],inserted:vec![],moved:vec![],modified:vec![]});assert!(matches!(root_preflight::root_shape(&mixed),root_preflight::RootShape::Other));let denied=RetainedCloneRef{v:&mixed,id:(70,0,&mixed as *const _ as usize,0)};let mut unsupported=root_preflight::XlsxRootPreflight::default();assert!(matches!(unsupported.classify(denied,&mut effect(10000,2)).result.unwrap(),Some((root_preflight::RootShape::Other,_))));assert!(unsupported.source_demand(denied).is_err());unsupported.retire_root(&mut effect(10000,1)).result.unwrap().unwrap();assert!(unsupported.terminal_is_empty());let mut root=root_preflight::XlsxRootPreflight::default();assert!(matches!(root.classify(authored,&mut effect(10000,2)).result.unwrap(),Some((root_preflight::RootShape::WorksheetCandidate,_))));let mut reply=None;for _ in 0..2{let d=root.source_demand(authored).unwrap();let w=root.source_work(authored).unwrap();drop(root.source_into(authored,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut reply},false).unwrap());assert!(reply.take().unwrap().is_ok());}assert!(root.document().is_ok());root.begin_lookup(original,authored,&mut effect(10000,2)).result.unwrap().unwrap();for _ in 0..100{if root.lookup_demand().is_err(){break}let d=root.lookup_demand().unwrap();root.advance_lookup(original,authored,&mut effect(d.copy_bytes,2)).result.unwrap().unwrap();}assert!(root.project_insertion(original,authored,&mut effect(10000,1000)).result.is_err());root.begin_name(original,authored,&mut effect(10000,2)).result.unwrap().unwrap();for _ in 0..200{if root.name_is_proved(){break}root.advance_name(original,authored,&mut effect(10000,1)).result.unwrap().unwrap();}assert!(root.name_is_proved());assert!(root.project_insertion(original,authored,&mut effect(10000,1000)).result.is_err());let w=root_preflight::XlsxRootPreflight::path_birth_work().unwrap();assert!(root.begin_path(original,authored,&mut effect(100000,w)).result.unwrap().unwrap().copied_items==2);for _ in 0..1000{if root.path_is_proved(){break}let w=root.path_work().unwrap();assert!(root.advance_path(original,authored,&mut effect(100000,w)).result.unwrap().unwrap().copied_items<=1);}assert!(root.path_is_proved());for i in 0..3{let d=root.commit_demand(original,authored).unwrap();let w=root.commit_work(original,authored).unwrap();assert!(root.advance_commit_sources(original,authored,&mut effect(d.copy_bytes-1,w)).result.unwrap().is_none());assert!(root.advance_commit_sources(original,authored,&mut effect(d.copy_bytes,w-1)).result.unwrap().is_none());assert!(root.advance_commit_sources(original,authored,&mut effect(d.copy_bytes,w)).result.unwrap().is_some());if i<2{assert!(root.commit_sources().is_none());}}assert!(root.commit_sources().is_some());
{
 let(sources,candidate)=root.candidate_parts().unwrap();
 candidate.begin_source(sources,&mut effect(10000,2)).result.unwrap().unwrap();
 *candidate.held_retirement()=Some(vec![XmlNode::Text]);
 assert!(candidate.retire_source(&mut effect(10000,2)).result.is_err());
 let (d,w)=candidate.candidate_close_quote(10000).unwrap();
 let mut answer=None;
 drop(candidate.close_candidate_into(sources,None,10000,w,&mut effect(d.copy_bytes-1,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Progress(p) if p.copied_bytes==0));
 drop(candidate.close_candidate_into(sources,None,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Progress(p) if p.copied_bytes==d.copy_bytes));
 assert!(candidate.held_retirement().is_none());
 assert!(candidate.retire_source(&mut effect(10000,2)).result.is_err());
 let(d,w)=candidate.candidate_close_quote(10000).unwrap();
 drop(candidate.close_candidate_into(sources,None,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(answer.is_none());
 assert!(candidate.retire_source(&mut effect(10000,2)).result.is_err());
 drop(candidate.close_candidate_into(sources,None,10000,0,&mut effect(0,0),OriginalEffectReply{slot:&mut answer},true).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Progress(_)));
 let(d,w)=candidate.candidate_close_quote(10000).unwrap();
 drop(candidate.close_candidate_into(sources,None,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Complete(_)));
 assert!(candidate.terminal_is_empty());
}
{
 let(sources,candidate)=root.candidate_parts().unwrap();
 candidate.begin_source(sources,&mut effect(10000,2)).result.unwrap().unwrap();
 candidate.begin_alias(sources,&mut effect(10000,1)).result.unwrap().unwrap();
 candidate.admit_alias(sources,&mut effect(10000,4)).result.unwrap().unwrap();
 candidate.begin_capture(sources,&mut effect(10000,3)).result.unwrap().unwrap();
 let mut steps=0;
 while !candidate.terminal_is_empty(){
   let(d,w)=candidate.candidate_close_quote(10000).unwrap();let mut answer=None;
   drop(candidate.close_candidate_into(sources,None,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
   assert_eq!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Complete(_)),candidate.terminal_is_empty());
   steps+=1;assert!(steps<=3);
 }
 assert_eq!(steps,3);
}
{
 let(sources,candidate)=root.candidate_parts().unwrap();
 candidate.begin_source(sources,&mut effect(10000,2)).result.unwrap().unwrap();
 candidate.begin_alias(sources,&mut effect(10000,1)).result.unwrap().unwrap();
 candidate.admit_alias(sources,&mut effect(10000,4)).result.unwrap().unwrap();
 candidate.begin_capture(sources,&mut effect(10000,3)).result.unwrap().unwrap();
 candidate.begin_capture_receiver(sources,&mut effect(10000,1)).result.unwrap().unwrap();
 assert!(matches!(candidate.close_stage(),candidate_frontier::WorksheetCandidateCloseStage::Receiver));
 let(d,w)=candidate.candidate_close_quote(10000).unwrap();let mut reply=None;
 drop(candidate.close_candidate_into(sources,None,10000,w-1,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut reply},false).unwrap());
 assert!(matches!(reply.take().unwrap().unwrap(),RetainedCloneStep::Progress(p) if p.copied_bytes==0));
 assert!(matches!(candidate.close_stage(),candidate_frontier::WorksheetCandidateCloseStage::Receiver));
 drop(candidate.close_candidate_into(sources,None,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut reply},false).unwrap());
 assert!(matches!(reply.take().unwrap().unwrap(),RetainedCloneStep::Progress(_)));
 assert!(matches!(candidate.close_stage(),candidate_frontier::WorksheetCandidateCloseStage::Capture));
 candidate.capture_retirement().take();
 candidate.clear_capture_acceptance(sources,&mut effect(10000,1)).result.unwrap().unwrap();
 candidate.retire_source(&mut effect(10000,2)).result.unwrap().unwrap();
 assert!(candidate.terminal_is_empty());
}
for cut in 1..=4{{let(sources,candidate)=root.candidate_parts().unwrap();candidate.begin_source(sources,&mut effect(10000,2)).result.unwrap().unwrap();if cut>=2{candidate.begin_alias(sources,&mut effect(10000,1)).result.unwrap().unwrap();}if cut>=3{candidate.admit_alias(sources,&mut effect(10000,4)).result.unwrap().unwrap();}if cut>=4{candidate.begin_capture(sources,&mut effect(10000,3)).result.unwrap().unwrap();}assert!(!candidate.terminal_is_empty());}assert!(root.begin_commit_close(&mut effect(10000,3)).result.is_err());{let(sources,candidate)=root.candidate_parts().unwrap();if cut>=4{candidate.capture_retirement().take();}else if cut>=2{if let Some(alias)=candidate.alias_retirement(){alias.value=None;}candidate.release_alias(sources,&mut effect(10000,1)).result.unwrap().unwrap();}candidate.retire_source(&mut effect(10000,2)).result.unwrap().unwrap();assert!(candidate.terminal_is_empty());}}let mut stages=0;
assert!(root.indexed_preflight_quote(authored).is_err());
while !matches!(root.candidate_parts_ref().unwrap().1.capture_prefix_stage(),candidate_frontier::WorksheetCapturePrefixStage::ReceiverActive){
 let(stage,d,w)=root.worksheet_preflight_quote(original,authored,10000,1024).unwrap();
 assert_eq!(stage,root_preflight::WorksheetPreflightStage::CapturePrefix);
 let mut answer=None;
 drop(root.capture_preflight_into(authored,10000,w-1,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(p) if p.copied_bytes==0));
 if stages==2{SHAPED_ALIAS_PENDING.with(|flag|flag.set(true));}
 if stages==3{SHAPED_CLONE_DEFERRED.with(|flag|flag.set(true));}
 drop(root.capture_preflight_into(authored,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 if matches!(stages,2|4){
   assert!(answer.is_none());
   assert!(root.candidate_parts_ref().unwrap().1.capture_prefix_pending());
   assert!(root.capture_preflight_quote(authored,10000,w).is_err());
   assert!(root.source_close_quote(10000).is_err());
   drop(root.capture_preflight_into(authored,10001,w,&mut effect(d.copy_bytes,0),OriginalEffectReply{slot:&mut answer},true).unwrap());
   assert!(answer.take().unwrap().is_err());
   assert!(root.candidate_parts_ref().unwrap().1.capture_prefix_pending());
   drop(root.capture_preflight_into(authored,10000,w,&mut effect(d.copy_bytes,0),OriginalEffectReply{slot:&mut answer},true).unwrap());
 }
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(_)));
 assert!(!root.candidate_parts_ref().unwrap().1.capture_prefix_pending());
 stages+=1;assert!(stages<=6);
}
assert_eq!(stages,6);
let metadata=root_preflight::WorksheetPreflightStage::Receive(capture_receiver::WorksheetCaptureReceiveStage::Metadata(capture_receiver::WorksheetCaptureMetadata::Bind));
SHAPED_METADATA_STAGE.with(|v|v.set(true));
let mut receive=native_decoding::NativeDecodeControl(std::marker::PhantomData);
let(stage,d,w)=root.worksheet_preflight_quote(original,authored,10000,1024).unwrap();assert_eq!(stage,metadata);
assert!(root.capture_receiver_metadata(denied,10000,w,&mut effect(d.copy_bytes,w),&mut receive).is_err());
assert_eq!(root.capture_receiver_metadata(authored,10000,0,&mut effect(d.copy_bytes,w),&mut receive).unwrap().status,capture_metadata::WorksheetMetadataDriveStatus::Denied);
root.capture_receiver_metadata(authored,10000,w,&mut effect(d.copy_bytes,w),&mut receive).unwrap();
SHAPED_METADATA_STAGE.with(|v|v.set(false));
assert!(root.source_close_quote(10000).is_err());
assert!(root.capture_receiver_local(authored,10000,1,&mut effect(10000,1)).result.is_err());
let (_,d,w)=root.worksheet_preflight_quote(original,authored,10000,1024).unwrap();
SHAPED_METADATA_PENDING.with(|pending|pending.set(true));
let mut paid=effect(d.copy_bytes,w);let mut reply=None;
drop(root.worksheet_preflight_into(original,authored,10000,w,&mut paid,&mut receive,OriginalEffectReply{slot:&mut reply},false).unwrap());
assert!(reply.is_none());assert_eq!(paid.performed_work(),1);
for recover in [true,false]{
 let(stage,d,w)=root.worksheet_preflight_quote(original,authored,10000,1024).unwrap();assert_eq!(stage,metadata);
 let mut reply=None;
 drop(root.worksheet_preflight_into(original,authored,10000,w,&mut effect(d.copy_bytes,w),&mut receive,OriginalEffectReply{slot:&mut reply},recover).unwrap());
 assert!(matches!(reply.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(_)));
}

assert_eq!(root.worksheet_preflight_quote(original,authored,10000,1024).unwrap().0,root_preflight::WorksheetPreflightStage::Receive(capture_receiver::WorksheetCaptureReceiveStage::Handback));
assert!(root.worksheet_preflight_quote(original,denied,10000,1024).is_err());
assert!(root.indexed_preflight_quote(authored).is_err());
assert!(root.capture_receiver_local(authored,10000,0,&mut effect(10000,1)).result.unwrap().is_none());
assert!(root.capture_receiver_local(denied,10000,1,&mut effect(10000,1)).result.is_err());
root.capture_receiver_local(authored,10000,1,&mut effect(10000,1)).result.unwrap().unwrap();
assert!(root.indexed_preflight_quote(denied).is_err());
for phase in 0..3 {
 let(stage,d,w)=root.worksheet_preflight_quote(original,authored,10000,1024).unwrap();
 assert_eq!(stage,root_preflight::WorksheetPreflightStage::Indexed);
 assert!(w>0);
 let mut answer=None;
 let mut foreign=effect(d.copy_bytes,w);foreign.issued=99;
 assert!(root.indexed_preflight_into(authored,d.copy_bytes,w,&mut foreign,OriginalEffectReply{slot:&mut answer}).is_err());
 let mut too_short=effect(d.copy_bytes,w-1);
 drop(root.indexed_preflight_into(authored,d.copy_bytes,w,&mut too_short,OriginalEffectReply{slot:&mut answer}).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(p) if p.copied_bytes==0));
 assert_eq!(too_short.performed_work(),0);
 let mut exact=effect(d.copy_bytes,w);
 drop(root.indexed_preflight_into(authored,d.copy_bytes,w,&mut exact,OriginalEffectReply{slot:&mut answer}).unwrap());
 assert_eq!(matches!(answer.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Ready(_,true)),phase==2);
 assert_eq!(exact.performed_work(),u128::from(w));
}
assert!(root.candidate_parts_ref().unwrap().1.indexed_preparation_ready());
let mut post=XlsxSnapshot{xml_parts:vec![]};
let(d,w)=root.worksheet_commit_quote(authored,10000,1024).unwrap();assert_eq!(w,1);
assert!(root.worksheet_commit_quote(denied,10000,1024).is_err());
assert!(root.worksheet_commit_post_quote(authored).unwrap().is_none());
assert!(root.worksheet_commit_post_quote(denied).is_err());
let mut paid=effect(d.copy_bytes,w);let mut answer=None;
assert!(root.worksheet_commit_into(denied,original,&mut post,10000,w,&mut paid,ApplyCapability,OriginalEffectReply{slot:&mut answer},false,None).is_err());
assert_eq!(paid.performed_work(),0);
drop(root.worksheet_commit_into(authored,original,&mut post,10000,w,&mut paid,ApplyCapability,OriginalEffectReply{slot:&mut answer},false,None).unwrap());
assert_eq!(paid.performed_work(),1);
assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Progress(p) if p.copied_bytes==2));

assert!(!root.candidate_parts_ref().unwrap().1.terminal_is_empty());assert!(root.begin_commit_close(&mut effect(10000,3)).result.is_err());{let(sources,candidate)=root.candidate_parts().unwrap();candidate.release_insertion(sources,&mut effect(10000,1)).result.unwrap().unwrap();candidate.capture_retirement().take();candidate.clear_capture_acceptance(sources,&mut effect(10000,1)).result.unwrap().unwrap();candidate.retire_source(&mut effect(10000,2)).result.unwrap().unwrap();assert!(candidate.terminal_is_empty());}assert!(root.retire_binding(&mut effect(10000,1)).result.is_err());root.begin_commit_close(&mut effect(10000,3)).result.unwrap().unwrap();for _ in 0..2{root.commit_retirement(&effect(10000,1)).unwrap().unwrap().value=None;}assert!(root.commit_retirement(&effect(10000,1)).unwrap().is_none());root.finish_commit_close(&mut effect(10000,1)).result.unwrap().unwrap();let w=root_preflight::XlsxRootPreflight::insertion_work().unwrap();let result=root.project_insertion(original,authored,&mut effect(10000,w)).result.unwrap().unwrap();assert_eq!(result.1,if existing{WorksheetChildInsertion::Cell{sheet_data:1,row:1,cell:1}}else{WorksheetChildInsertion::Row{sheet_data:1,row:1}});assert!(root.retire_source(&mut effect(10000,2)).result.is_err());root.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();root.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();root.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();root.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();root.document_retirement().unwrap().value=None;root.retire_source(&mut effect(10000,2)).result.unwrap().unwrap();root.retire_root(&mut effect(10000,1)).result.unwrap().unwrap();assert!(root.terminal_is_empty());for paths in [vec!["xl/表.xml","xl/表.xml"],vec!["xl/別.xml"]]{let other=XlsxSnapshot{xml_parts:paths.iter().map(|path|XlsxXmlPart{path:(*path).into(),content_type:"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml".into(),document:schema::snapshot::XmlDocument{root:None}}).collect()};let other=RetainedCloneRef{v:&other,id:(91,0,&other as *const _ as usize,0)};let mut bad=root_preflight::XlsxRootPreflight::default();bad.classify(authored,&mut effect(10000,2)).result.unwrap().unwrap();for _ in 0..2{let d=bad.source_demand(authored).unwrap();let w=bad.source_work(authored).unwrap();drop(bad.source_into(authored,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut reply},false).unwrap());assert!(reply.take().unwrap().is_ok());}bad.begin_lookup(other,authored,&mut effect(10000,2)).result.unwrap().unwrap();let mut refused=false;for _ in 0..100{let d=bad.lookup_demand().unwrap();if bad.advance_lookup(other,authored,&mut effect(d.copy_bytes,2)).result.is_err(){refused=true;break}}assert!(refused);assert!(bad.project_insertion(other,authored,&mut effect(10000,1000)).result.is_err());bad.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();bad.document_retirement().unwrap().value=None;bad.retire_source(&mut effect(10000,2)).result.unwrap().unwrap();bad.retire_root(&mut effect(10000,1)).result.unwrap().unwrap();assert!(bad.terminal_is_empty());}let wrong=XlsxSnapshot{xml_parts:vec![XlsxXmlPart{path:"xl/表.xml".into(),content_type:"application/xml".into(),document:schema::snapshot::XmlDocument{root:Some(element(vec![]))}}]};let wrong=RetainedCloneRef{v:&wrong,id:(92,0,&wrong as *const _ as usize,0)};let mut bad=root_preflight::XlsxRootPreflight::default();bad.classify(authored,&mut effect(10000,2)).result.unwrap().unwrap();for _ in 0..2{let d=bad.source_demand(authored).unwrap();let w=bad.source_work(authored).unwrap();drop(bad.source_into(authored,10000,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut reply},false).unwrap());assert!(reply.take().unwrap().is_ok());}bad.begin_lookup(wrong,authored,&mut effect(10000,2)).result.unwrap().unwrap();for _ in 0..100{if bad.lookup_demand().is_err(){break}let d=bad.lookup_demand().unwrap();bad.advance_lookup(wrong,authored,&mut effect(d.copy_bytes,2)).result.unwrap().unwrap();}bad.begin_name(wrong,authored,&mut effect(10000,2)).result.unwrap().unwrap();for _ in 0..200{if bad.name_is_proved(){break}bad.advance_name(wrong,authored,&mut effect(10000,1)).result.unwrap().unwrap();}assert!(bad.name_is_proved());assert!(bad.project_insertion(wrong,authored,&mut effect(10000,1000)).result.is_err());bad.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();bad.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();bad.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap();bad.document_retirement().unwrap().value=None;bad.retire_source(&mut effect(10000,2)).result.unwrap().unwrap();bad.retire_root(&mut effect(10000,1)).result.unwrap().unwrap();'''
assert law.count(marker)==1
selection=r'''let mut scheduled=<XlsxDiff as RetainedDiff<XlsxSnapshot>>::Apply::new();
let mut native=native_decoding::NativeDecodeControl(std::marker::PhantomData);
for _ in 0..1024 {
 if scheduled.source_selection_complete(){break;}
 let(stage,d,w)=scheduled.worksheet_preflight_quote(original,authored,10000,1024).unwrap();
 assert_eq!(stage,root_preflight::WorksheetPreflightStage::SourceSelection);
 let mut answer=None;
 drop(scheduled.preflight_reply(authored,original,original,d.copy_bytes,w-1,&mut effect(d.copy_bytes,w),&mut native,OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(p) if p.copied_bytes==0));
 let mut exact=effect(d.copy_bytes,w);
 drop(scheduled.preflight_reply(authored,original,original,d.copy_bytes,w,&mut exact,&mut native,OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(p) if p.copied_bytes<=d.copy_bytes));
 assert!(exact.performed_work()>0&&exact.performed_work()<=u128::from(w));
}
assert!(scheduled.source_selection_complete());
assert!(scheduled.commit_sources().is_some());
let removed_leaf=XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{removed:vec![1],added:vec![],modified:vec![]})});
let removed_root=XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{removed:vec![],added:vec![],modified:vec![XmlChildModified{index:1,diff:removed_leaf}]})});
let removed_delta=XlsxDiff{opc:None,xml_parts:Some(Delta{removed:vec![],inserted:vec![],moved:vec![],modified:vec![XlsxXmlPartModification{id:"xl/表.xml".into(),patch:Patch{content_type:None,document:Some(XmlDiff{prolog:None,epilog:None,declaration:None,doctype:None,value:1,root:Some(removed_root)})}}]})};
let removed=RetainedCloneRef{v:&removed_delta,id:(77,0,&removed_delta as *const _ as usize,0)};
let mut remove_plan=<XlsxDiff as RetainedDiff<XlsxSnapshot>>::Apply::new();
for _ in 0..1024 {
 if remove_plan.source_selection_complete(){break;}
 let (_,d,w)=remove_plan.worksheet_preflight_quote(original,removed,10000,1024).unwrap();
 let mut reply=None;
 drop(remove_plan.preflight_reply(removed,original,original,10000,w,&mut effect(d.copy_bytes,w),&mut native,OriginalEffectReply{slot:&mut reply},false).unwrap());
 assert!(matches!(reply.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(_)));
}
assert!(remove_plan.source_selection_complete()&&remove_plan.commit_sources().unwrap().is_removal());
let(parent,removed_child)=remove_plan.commit_sources().unwrap().borrow(&effect(10000,1)).unwrap();
let XmlNode::Element{children,..}=parent.get()else{unreachable!()};
assert!(std::ptr::eq(&children[1],removed_child.get()));
for _ in 0..8{
 if matches!(remove_plan.candidate_parts_ref().unwrap().1.capture_prefix_stage(),candidate_frontier::WorksheetCapturePrefixStage::ReceiverActive){break;}
 let (_,d,w)=remove_plan.worksheet_preflight_quote(original,removed,10000,1024).unwrap();let mut reply=None;
 drop(remove_plan.preflight_reply(removed,original,original,10000,w,&mut effect(d.copy_bytes,w),&mut native,OriginalEffectReply{slot:&mut reply},false).unwrap());
 assert!(matches!(reply.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(_)));
}
SHAPED_METADATA_STAGE.with(|v|v.set(true));SHAPED_METADATA_REFUSED.with(|v|v.set(true));
let(_,d,w)=remove_plan.worksheet_preflight_quote(original,removed,10000,1024).unwrap();let mut reply=None;
drop(remove_plan.preflight_reply(removed,original,original,10000,w,&mut effect(d.copy_bytes,w),&mut native,OriginalEffectReply{slot:&mut reply},false).unwrap());
assert!(matches!(reply.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Progress(_)));
for ready in [false,true]{
 let(stage,d,w)=remove_plan.worksheet_preflight_quote(original,removed,10000,1024).unwrap();
 assert_eq!(stage,root_preflight::WorksheetPreflightStage::CaptureRejection);
 drop(remove_plan.preflight_reply(removed,original,original,10000,w,&mut effect(d.copy_bytes,w),&mut native,OriginalEffectReply{slot:&mut reply},false).unwrap());
 assert_eq!(matches!(reply.take().unwrap().unwrap(),RetainedDiffPreflightAdvance::Ready(_,false)),ready);
}
SHAPED_METADATA_STAGE.with(|v|v.set(false));
assert!(matches!(remove_plan.candidate_parts_ref().unwrap().1.close_stage(),candidate_frontier::WorksheetCandidateCloseStage::CaptureFailure));
for _ in 0..32{
 if remove_plan.terminal_is_empty(){break;}
 let quote=remove_plan.source_close_quote(10000).unwrap();let mut reply=None;
 drop(remove_plan.close_sources_into(None,10000,quote.work,&mut effect(quote.demand.copy_bytes,quote.work),OriginalEffectReply{slot:&mut reply},false).unwrap());
 if reply.is_none(){
   drop(remove_plan.close_sources_into(None,10000,quote.work,&mut effect(quote.demand.copy_bytes,0),OriginalEffectReply{slot:&mut reply},true).unwrap());
 }

 assert!(reply.take().unwrap().is_ok());
}
assert!(remove_plan.terminal_is_empty());

{
 let(sources,candidate)=scheduled.candidate_parts().unwrap();
 candidate.begin_source(sources,&mut effect(10000,2)).result.unwrap().unwrap();
 *candidate.held_retirement()=Some(vec![XmlNode::Text]);
}
let mut steps=0;
while !scheduled.terminal_is_empty() {
 let quote=scheduled.source_close_quote(10000).unwrap();
 let (d,w)=(quote.demand,quote.work);
 assert!(w>0&&!quote.original_birth&&!quote.original_control&&steps<20);
 let mut answer=None;
 drop(scheduled.close_sources_into(None,d.copy_bytes,w,&mut effect(d.copy_bytes-1,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Progress(p) if p.copied_bytes==0));
 let mut other=effect(d.copy_bytes,w);other.issued=99;
 assert!(scheduled.close_sources_into(None,d.copy_bytes,w,&mut other,OriginalEffectReply{slot:&mut answer},false).is_err());
 assert_eq!(scheduled.source_close_quote(10000).unwrap().demand.copy_bytes,d.copy_bytes);
 let mut exact=effect(d.copy_bytes,w);
 let body=if steps==4{13}else{d.copy_bytes};
 drop(scheduled.close_sources_into(None,body,w,&mut exact,OriginalEffectReply{slot:&mut answer},false).unwrap());
 if matches!(steps,1|4) {
   assert!(answer.is_none());
   drop(scheduled.close_sources_into(None,body,0,&mut effect(d.copy_bytes,0),OriginalEffectReply{slot:&mut answer},true).unwrap());
 }
 assert_eq!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Complete(_)),scheduled.terminal_is_empty());
 assert!(exact.performed_work()>0&&exact.performed_work()<=u128::from(w));
 steps+=1;
}
assert_eq!(steps,14);
let wrong=XlsxSnapshot{xml_parts:vec![XlsxXmlPart{path:"xl/表.xml".into(),content_type:"application/xml".into(),document:schema::snapshot::XmlDocument{root:Some(element(vec![XmlNode::Text,element_named("sheetData",vec![element(vec![]),element_named("row",vec![XmlNode::Text])])]))}}]};
let wrong=RetainedCloneRef{v:&wrong,id:(93,0,&wrong as *const _ as usize,0)};
let mut wrong_owner=root_preflight::XlsxRootPreflight::default();
let mut mime_refused=false;
for _ in 0..1024 {
 let (d,w)=wrong_owner.source_selection_demand(wrong,authored).unwrap();
 let mut answer=None;
 drop(wrong_owner.select_sources_into(wrong,authored,d.copy_bytes,w,&mut effect(d.copy_bytes,w),OriginalEffectReply{slot:&mut answer},false).unwrap());
 if answer.take().unwrap().is_err(){mime_refused=true;break;}
}
assert!(mime_refused&&wrong_owner.path_is_proved()&&wrong_owner.commit_sources().is_none());
for _ in 0..4 { wrong_owner.retire_binding(&mut effect(10000,1)).result.unwrap().unwrap(); }
wrong_owner.document_retirement().unwrap().value=None;
wrong_owner.retire_source(&mut effect(10000,2)).result.unwrap().unwrap();
wrong_owner.retire_root(&mut effect(10000,1)).result.unwrap().unwrap();
assert!(wrong_owner.terminal_is_empty());'''
contract_law=r'''
let empty_delta=XlsxDiff{opc:None,xml_parts:None};
let alien_delta=XlsxDiff{opc:Some(()),xml_parts:None};
for (delta,expected) in [(&empty_delta,true),(&alien_delta,false)]{
 let issued=RetainedCloneRef{v:delta,id:(75,0,delta as *const _ as usize,0)};
 let mut plan=<XlsxDiff as RetainedDiff<XlsxSnapshot>>::Apply::new();
 let mut control=native_decoding::NativeDecodeControl(std::marker::PhantomData);
 let mut result=None;
 for work in [2,1]{
   drop(plan.preflight_reply(issued,original,original,10000,work,&mut effect(10000,work),&mut control,OriginalEffectReply{slot:&mut result},false).unwrap());
   let step=result.take().unwrap().unwrap();
   if work==2{assert!(matches!(step,RetainedDiffPreflightAdvance::Progress(_)));}
   else{assert!(matches!(step,RetainedDiffPreflightAdvance::Ready(_,ready) if ready==expected));}
 }
 if expected{
   let mut post=XlsxSnapshot{xml_parts:vec![]};
   let mut step=None;
   drop(plan.commit_reply(issued,original,&mut post,10000,1,&mut effect(10000,1),ApplyCapability,OriginalEffectReply{slot:&mut step},false).unwrap());
   assert!(matches!(step.take().unwrap().unwrap(),RetainedCloneStep::Complete(_)));
 }
 plan.begin_close();let mut closed=None;
 drop(plan.close_reply(None,10000,&mut effect(10000,1),OriginalEffectReply{slot:&mut closed},false).unwrap());
 assert!(matches!(closed.take().unwrap().unwrap(),RetainedCloneStep::Complete(_)));
}
'''
law=law.replace(marker,contract_law+selection+proof+marker)
header,prefix,law=(part.replace("RetainedReply<'a,T,E=OriginalRetirementFailure>", "RetainedReply<'a,T=RetainedCloneStep,E=OriginalRetirementFailure>").replace("RetainedDone<'a,T,E=OriginalRetirementFailure>", "RetainedDone<'a,T=RetainedCloneStep,E=OriginalRetirementFailure>") for part in (header,prefix,law))
retained_contract=Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🦀️.rs").read_text()
methods=retained_contract.split("pub trait RetainedDiffApply",1)[1].split("\n}\n",1)[0].splitlines()
signatures=[line.split("{",1)[0].strip().rstrip(";")+";" for line in methods if line.lstrip().startswith("fn ")]
law+="\nmod shaped_apply_contract {use crate::{ApplyCapability,MutationMessage,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedDiffPreflightAdvance,RetainedDone as Done,RetainedReply as Reply,RetirementDemand,ValueError}; use crate::retained_clone::RetainedCloneRef;use crate::native_decoding::OriginalConstructionPostProof; pub trait RetainedDiff<P>:Sized{type Apply:RetainedDiffApply<P,Self>;} pub trait RetainedDiffApply<P,D:RetainedDiff<P>>:Sized{"+ "\n".join(signatures).replace("semio_framework_value_native_owned::native_decoding::","crate::native_decoding::")+"}} pub use shaped_apply_contract::{RetainedDiff,RetainedDiffApply};\n"
law += r'''
extern crate self as protocol;
pub struct ApplyCapability;
pub struct MutationMessage;
pub type OriginalRetirementOutcome=RetainedWorkOutcome<RetainedCloneStep,OriginalRetirementFailure>;
pub fn retained_settle(effect:&mut RetainedAllocationEffect<'_>,base:u128,result:Result<RetainedCloneStep,OriginalRetirementFailure>,work:u128)->RetainedWorkOutcome<RetainedCloneStep,OriginalRetirementFailure>{let owed=work-(effect.performed_work()-base);assert!(effect.performed(u64::try_from(owed).unwrap()).unwrap());RetainedWorkOutcome{result,work}}

thread_local!{static SHAPED_METADATA_STAGE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}thread_local!{static SHAPED_METADATA_PENDING:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}thread_local!{static SHAPED_METADATA_REFUSED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub mod capture_metadata{
 use super::*;
 use capture_receiver::{WorksheetCaptureMetadata,WorksheetCaptureReceiver};
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetMetadataDriveStage{Birth,Action,Post(WorksheetMetadataPostStage),Complete}
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetMetadataPostStage{OriginalRefused}
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetMetadataDriveStatus{Denied,Progress,Complete,Pending,Refused}
 pub struct WorksheetMetadataDriveStep{pub status:WorksheetMetadataDriveStatus,pub progress:RetainedCloneProgress,pub local_work:u128,pub native_work:u128}
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetMetadataRejectionStage{Handoff,Complete}
 #[derive(Default)]pub struct WorksheetMetadataRejectionDrive(bool);
 impl WorksheetMetadataRejectionDrive{
   pub fn stage(&self)->WorksheetMetadataRejectionStage{if self.0{WorksheetMetadataRejectionStage::Complete}else{WorksheetMetadataRejectionStage::Handoff}}
   pub fn terminal_is_empty(&self)->bool{!self.0}
   pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:2,depth:1}}
   pub fn demand(&self,_:&WorksheetMetadataDrive)->Result<(RetirementDemand,u64),ValueError>{Ok((Self::finish_demand(),1))}
   pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
      assert!(self.0);assert!(effect.performed(1).unwrap());self.0=false;RetainedWorkOutcome{result:Ok(Some(Default::default())),work:1}
   }
   pub fn advance(&mut self,original:&mut WorksheetMetadataDrive,_:&mut WorksheetCaptureReceiver,destination:&mut Option<native_decoding::NativeReceivingEffectOutcome<ValueError>>,_:&mut native_decoding::NativeDecodeControl<'_>,_:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{
      assert_eq!(original.0,1);assert!(destination.is_none());assert!(effect.performed(1)?);
      *destination=Some(RetainedWorkOutcome{result:Err(ValueError::invariant("fixture native refusal")),work:0});
      original.0=0;SHAPED_METADATA_REFUSED.with(|v|v.set(false));self.0=true;
      Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Progress,progress:Default::default(),local_work:1,native_work:0})
   }
 }
 #[derive(Default)]pub struct WorksheetMetadataDrive(u8);
 impl WorksheetMetadataDrive{
   pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((Self::finish_demand(),1))}
   pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:2,depth:1}}
   pub fn selected_operation(&self)->Option<WorksheetCaptureMetadata>{if self.0==0{None}else{Some(WorksheetCaptureMetadata::Bind)}}
   pub fn terminal_is_empty(&self)->bool{self.0==0}
   pub fn stage(&self)->Result<WorksheetMetadataDriveStage,ValueError>{Ok(match self.0{0=>WorksheetMetadataDriveStage::Birth,1 if SHAPED_METADATA_REFUSED.with(|v|v.get())=>WorksheetMetadataDriveStage::Post(WorksheetMetadataPostStage::OriginalRefused),1=>WorksheetMetadataDriveStage::Action,_=>WorksheetMetadataDriveStage::Complete})}
   pub fn advance(&mut self,operation:WorksheetCaptureMetadata,_:&mut WorksheetCaptureReceiver,_:&mut native_decoding::NativeDecodeControl<'_>,_:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{
      assert_eq!(operation,WorksheetCaptureMetadata::Bind);assert!(self.0<2);
      if self.0==1 && SHAPED_METADATA_PENDING.with(|pending|pending.replace(false)){
         return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Pending,progress:Default::default(),local_work:0,native_work:1});
      }
      assert!(effect.performed(1)?);self.0+=1;
      Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Progress,progress:Default::default(),local_work:1,native_work:0})
   }
   pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
      assert_eq!(self.0,2);assert!(effect.performed(1).unwrap());self.0=0;RetainedWorkOutcome{result:Ok(Some(Default::default())),work:1}
   }
 }
}
'''
law += '\n#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/anchor-commit-sources.rs"] pub mod anchor_commit_sources;\n#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/compound-sources.rs"] mod compound_sources;\n\npub mod anchor_drive {\n    use crate::{indexed_edit::{Done, Reply}, indexed_insertion::WorksheetIndexedEdit, worksheet_insertion::compound_anchor::BoundCompoundWorksheetAnchor, *};\n    #[derive(Default)]\n    pub struct WorksheetAnchorDrive;\n    impl WorksheetAnchorDrive {\n        pub fn applied(&self)->bool { false }\n        pub fn terminal_is_empty(&self)->bool { true }\n        pub fn control(&self,_:bool)->Result<(bool,bool),ValueError> { Ok((false,false)) }\n        pub fn close_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan<\'_>,_:RetainedCloneGrant,_:bool)->OriginalRetirementPoll { unreachable!() }\n        pub fn preflight_quote(&self)->Result<(RetirementDemand,u64),ValueError> { unreachable!() }\n        pub fn preflight(&mut self,_:&BoundCompoundWorksheetAnchor<\'_,\'_>,_:&mut WorksheetIndexedEdit,_:&mut RetainedAllocationEffect<\'_>)->RetainedWorkOutcome<RetainedCloneStep> { unreachable!() }\n        pub fn close_quote(&self,_:usize)->Result<(RetirementDemand,u64),ValueError> { unreachable!() }\n        pub fn commit_quote(&self,_:&BoundCompoundWorksheetAnchor<\'_,\'_>,_:usize,_:u64)->Result<(RetirementDemand,u64),ValueError> { unreachable!() }\n        pub fn drive_into<\'r>(&mut self,_:&BoundCompoundWorksheetAnchor<\'_,\'_>,_:&mut WorksheetIndexedEdit,_:usize,_:u64,_:&mut RetainedAllocationEffect<\'_>,_:Reply<\'r>,_:bool,_:bool,_:Option<&mut OriginalRetirementCloseLoan<\'_>>)->Result<Done<\'r>,ValueError> { unreachable!() }\n    }\n}\n'
law += '\nfn compound_source_selection() {\n    fn nesting(index:usize,child:XmlNodeDiff)->XmlNodeDiff {\n        XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{\n            modified:vec![XmlChildModified{index,diff:child}],removed:vec![],added:vec![],\n        })})\n    }\n    use retained_clone::{OriginalEffectReply, RetainedCloneRef};\n    for replacement in [false,true] {\n    for variant in ["ordinary","strict","prefixed","root_namespace","sheet_namespace","row_namespace","successor_namespace","successor_name","structural_namespace"] {\n        let dialect=if variant=="strict"{SML_NS_STRICT}else{SML_NS};\n        let make=|name:&str,ns:&str,children:Vec<XmlNode>|XmlNode::Element{\n            name:if variant=="prefixed"{format!("x:{name}")}else{name.into()},attrs:vec![XmlAttr{name:if variant=="prefixed"{"xmlns:x".into()}else{"xmlns".into()},value:ns.into()}],children,\n        };\n        let namespace=|part:&str|if part==variant{"urn:foreign"}else{dialect};\n        let sibling=make(if variant=="successor_name"{"v"}else{"c"},namespace("successor_namespace"),vec![]);\n        let row=make("row",namespace("row_namespace"),vec![sibling]);\n        let sheet=make("sheetData",namespace("sheet_namespace"),vec![row]);\n        let root=make("worksheet",namespace("root_namespace"),vec![sheet]);\n        let snapshot=XlsxSnapshot{xml_parts:vec![XlsxXmlPart{\n            path:"xl/compound.xml".into(),\n            content_type:"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml".into(),\n            document:schema::snapshot::XmlDocument{root:Some(root)},\n        }]};\n        let structural=make("c",namespace("structural_namespace"),vec![]);\n        let anchor=XmlNodeDiff::Element(ElementDiff{name:None,attributes:Some(()),children:None});\n        let row_patch=XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{\n            added:if replacement { vec![] } else { vec![XmlChildAdded{index:0,item:make("c",namespace("structural_namespace"),vec![])}] },\n            modified:vec![XmlChildModified{index:0,diff:if replacement {XmlNodeDiff::Replace{node:Some(structural)}} else {anchor}}],removed:vec![],\n        })});\n        let diff=XlsxDiff{opc:None,xml_parts:Some(Delta{removed:vec![],inserted:vec![],moved:vec![],modified:vec![XlsxXmlPartModification{\n            id:"xl/compound.xml".into(),patch:Patch{content_type:None,document:Some(XmlDiff{\n                prolog:None,epilog:None,declaration:None,doctype:None,value:1,root:Some(nesting(0,nesting(0,row_patch))),\n            })},\n        }]})};\n        let original=RetainedCloneRef{v:&snapshot,id:(7,0,&snapshot as *const _ as usize,0)};\n        let authored=RetainedCloneRef{v:&diff,id:(8,0,&diff as *const _ as usize,0)};\n        let mut plan=root_preflight::XlsxRootPreflight::default();\n        let mut refused=false;\n        for _ in 0..400 {\n            if plan.source_selection_complete(){break;}\n            let Ok((demand,work))=plan.source_selection_demand(original,authored)else{refused=true;break;};\n            let mut answer=None;\n            let turn=plan.select_sources_into(original,authored,demand.copy_bytes,work,&mut effect(demand.copy_bytes,work),OriginalEffectReply{slot:&mut answer},false);\n            if turn.is_err()||answer.is_some_and(|result|result.is_err()){refused=true;break;}\n        }\n        let expected=matches!(variant,"ordinary"|"strict"|"prefixed");\n        assert_eq!(plan.source_selection_complete(),expected,"compound worksheet namespace case {variant}");\n        assert_eq!(refused,!expected,"compound worksheet namespace case {variant}");\n        assert_eq!(plan.commit_sources().is_some(),expected,"compound worksheet namespace case {variant}");\n        for _ in 0..50 {\n            if plan.terminal_is_empty(){break;}\n            let quote=plan.source_close_quote(10000).unwrap();\n            assert!(!quote.original_birth&&!quote.original_control);\n            let mut answer=None;\n            drop(plan.close_sources_into(None,10000,quote.work,&mut effect(quote.demand.copy_bytes,quote.work),OriginalEffectReply{slot:&mut answer},false).unwrap());\n            if answer.is_none(){\n                drop(plan.close_sources_into(None,10000,quote.work,&mut effect(quote.demand.copy_bytes,0),OriginalEffectReply{slot:&mut answer},true).unwrap());\n            }\n            assert!(answer.take().unwrap().is_ok());\n        }\n        assert!(plan.terminal_is_empty(),"compound worksheet closure {variant}");\n    }\n    }\n}\n'
law=law.replace('fn main(){','fn main(){ compound_source_selection();',1)
with tempfile.TemporaryDirectory(dir=root/'🗑️generated') as d:
 d=Path(d); extracted=d/'root.rs';extracted.write_text(source);frontier=d/'frontier.rs';frontier_source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/commit-source-frontier.rs').read_text();frontier_source=frontier_source.replace('demand.capacity_bytes=demand.capacity_bytes.checked_add(child.capacity_bytes).ok_or_else(fault)?;demand.release_bytes=demand.release_bytes.checked_add(child.release_bytes).ok_or_else(fault)?;','');frontier.write_text(frontier_source);candidate=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/candidate-frontier.rs').resolve();src=d/'law.rs';src.write_text(header+prefix+re.sub(r'OriginalEffectReply\{slot:([^}]+)\}',r'OriginalEffectReply{slot:\1,normalize:|value|value}',law.replace('ROOT_SOURCE',str(extracted)).replace('COMMIT_FRONTIER',str(frontier)).replace('CANDIDATE_FRONTIER',str(candidate))))
 subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
 subprocess.run([str(d/'law')],check=True,timeout=10)
print('actual XLSX root through unique part lookup and authored row/cell projection passed')
print('compound and replacement sources verified both cell namespaces and paid close for valid and refused proofs')
