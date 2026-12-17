"""🧪 Compile exact native query completion, actor lane and acknowledgement against owner stand-ins."""

import hashlib
import json
from pathlib import Path
import re
import sys


stage = Path(sys.argv[2] if len(sys.argv) > 2 else ".cache/drqp")
bases = json.loads((stage / "stage.json").read_bytes())["bases"]
def get(part):
    source, = [path for path in bases if part in path]
    if stage.name != "drqn": assert hashlib.sha256(Path(source).read_bytes()).hexdigest() == bases[source]
    return (stage / "tree" / source).read_text()

wire = get("🖼️wire-turn/📬️typed-operation")
start = wire.index("pub enum TypedOperationResultLane")
end = wire.index("\nenum PageBody", start)
lane = "#[derive(Clone, Copy, Debug, Eq, PartialEq)]\n" + wire[start:end]
comp = get("🎯️completion-and-owned-context")
start = comp.index("    pub fn complete_query_result_original")
end = comp.index("    pub fn complete_download(", start)
method = comp[start:end]
retained = get("🔄️full-operation/🦀️.rs")
start = retained.index("    pub fn acknowledge_result_page")
end = retained.index("    /// 📏️ Quotes the exact next", start)
ack = retained[start:end]
mounted = get("🔄️full-operation/📃️mounted")
assert "Some(ArtifactToolCompletionValue::QueryResult(result))=>result.as_slice()" in mounted
assert 'PublicationRawReason::Complete=>b"typed-operation-complete"' in mounted
publish = get("📬️typed-operation-unit")
load = publish.index("if !mounted.page_publication.query_result_acked")
assert publish.index("check_document_frontier") < load if "check_document_frontier" in publish else publish.index("typed_operation_document_is_fresh(&mounted.operation") < load
assert publish.index("lane: TypedOperationResultLane::QueryResult", load) < publish.index("lane: TypedOperationResultLane::Terminal", load)
assert "query operation returned an output outside its registered publication contract" in publish

prefix = r'''
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_framework_actor;
use std::sync::{Mutex,MutexGuard};

pub mod typed_operation_page { pub const TYPED_OPERATION_RESULT_PAGE_BYTES:usize=4096; }
#[derive(Debug)] pub struct Fault;
pub enum FaultOrigin {Framework}
pub struct FaultCode;
impl FaultCode { pub fn new(_: &str)->Self{Self} }
impl Fault { pub fn new(_:FaultOrigin,_:FaultCode,_:&str)->Self{Self} }
fn plugin_sdk_fault(_: &str)->Fault{Fault}

#[derive(Debug)] pub struct ValueError;
impl ValueError { pub fn invariant(_: &str)->Self {Self} }
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure { fn from(_:ValueError)->Self{Self} }
#[derive(Default)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub offset:usize}
impl RetainedCloneProgress{pub fn fits(&self,max:usize)->bool{self.copied_bytes<=max}}
pub struct StepContext<'a>{owner:bool,yielded:bool,cancelled:bool,work:u64,max:usize,touched:&'a mut usize}
impl StepContext<'_>{
 fn original_source_parent(&self)->Result<(),OriginalTurnFailure>{if self.owner{Ok(())}else{Err(OriginalTurnFailure)}}
 fn should_yield(&self)->bool{self.yielded}
 fn is_cancelled(&self)->bool{self.cancelled}
 fn fuel_remaining(&self)->u64{self.work}
 fn retained_grant(&self)->usize{self.max}
 fn consume_retained(&mut self,progress:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{
  if !progress.fits(self.max){return Err(OriginalTurnFailure)}
  *self.touched+=progress.copied_bytes;
  Ok(())
 }
 fn consume_fuel(&mut self,n:u64){self.work-=n;}
}
enum ArtifactToolCompletionValue<A>{QueryResult(Vec<u8>),Other(A)}
struct CompletionCell<A>{output:Mutex<Option<ArtifactToolCompletionValue<A>>>,sealed:bool}
impl<A> CompletionCell<A>{
 fn try_lock(&self)->Result<MutexGuard<'_,Option<ArtifactToolCompletionValue<A>>>,()>{self.output.try_lock().map_err(|_|())}
 fn genesis_sealed(&self)->bool{self.sealed}
}
struct ArtifactToolCompletion<A>{inner:CompletionCell<A>}
impl<A> ArtifactToolCompletion<A>{ METHOD }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct TypedOperationResultToken{receiver:u32,operation:u64,generation:u64,sequence:u32,attempt:u8}
struct Page{token:TypedOperationResultToken,lane:TypedOperationResultLane}
struct PageState{query_result_acked:bool}
struct PendingArtifactStorePublication;
impl PendingArtifactStorePublication{fn acknowledge(&mut self)->bool{true}}
struct PendingChildGroupPublication;
impl PendingChildGroupPublication{fn acknowledge(&mut self)->bool{true}}
struct Diagnostics;
impl Diagnostics{fn acknowledge(&mut self,_:TypedOperationResultToken)->bool{true} fn begin_close(&mut self){}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum MountedTypedCommandFullOperationStage{Publishing,AwaitingAck,Retiring}
struct Mounted{
 result_page:Option<Page>,stage:MountedTypedCommandFullOperationStage,pending_artifact_publication:Option<PendingArtifactStorePublication>,
 owned_child_committed:bool,pending_child_publication:Option<PendingChildGroupPublication>,diagnostics:Option<Diagnostics>,
 owned_child_result_pending:bool,page_publication:PageState,publication:Option<ArtifactToolCompletionValue<()>>,result_sequence:u32,
}
impl Mounted{ ACK }
'''
tests = r'''
#[test]
fn assigned_lane_is_stable_and_bounded() {
    assert_eq!(TypedOperationResultLane::Terminal.renderer_tag(),10);
    assert_eq!(TypedOperationResultLane::Diagnostic.renderer_tag(),15);
    assert_eq!(TypedOperationResultLane::QueryResult.renderer_tag(),16);
    assert!(TypedOperationResultLane::accepts_renderer_tag(16));
    assert!(!TypedOperationResultLane::accepts_renderer_tag(17));
}
#[test]
fn completion_donates_same_backing_only_under_funding() {
    let c=ArtifactToolCompletion::<()>{inner:CompletionCell{output:Mutex::new(None),sealed:false}};
    let mut source=Some(vec![11,22,33]);
    let ptr=source.as_ref().unwrap().as_ptr();
    let mut published=false;
    let mut touched=0;
    let mut cx=StepContext{owner:true,yielded:false,cancelled:false,work:1,max:0,touched:&mut touched};
    assert!(!c.complete_query_result_original(&mut source,&mut published,&mut cx).unwrap());
    assert_eq!(source.as_ref().unwrap().as_ptr(),ptr);
    cx.max=usize::MAX;
    cx.cancelled=true;
    assert!(!c.complete_query_result_original(&mut source,&mut published,&mut cx).unwrap());
    cx.cancelled=false;
    assert!(c.complete_query_result_original(&mut source,&mut published,&mut cx).unwrap());
    let place=c.inner.try_lock().unwrap();
    let Some(ArtifactToolCompletionValue::QueryResult(result))=place.as_ref() else {panic!("missing query owner")};
    assert_eq!(result.as_ptr(),ptr);
    assert_eq!(result,&[11,22,33]);
    assert!(published&&source.is_none());
    assert!(c.complete_query_result_original(&mut source,&mut published,&mut cx).unwrap());
    source=Some(vec![44]);
    assert!(c.complete_query_result_original(&mut source,&mut published,&mut cx).is_err());
    assert_eq!(source,Some(vec![44]));
}
#[test]
fn overlimit_backing_and_missing_caller_never_enter_completion() {
    let c=ArtifactToolCompletion::<()>{inner:CompletionCell{output:Mutex::new(None),sealed:false}};
    let mut large=Vec::with_capacity(4097);
    large.push(10);
    let mut source=Some(large);
    let mut published=false;
    let mut touched=0;
    let mut cx=StepContext{owner:true,yielded:false,cancelled:false,work:1,max:usize::MAX,touched:&mut touched};
    assert!(c.complete_query_result_original(&mut source,&mut published,&mut cx).is_err());
    cx.owner=false;
    source=Some(vec![11]);
    assert!(c.complete_query_result_original(&mut source,&mut published,&mut cx).is_err());
    assert!(c.inner.try_lock().unwrap().is_none());
    assert!(!published&&source.is_some());
}
#[test]
fn exact_query_ack_advances_to_terminal_without_finishing_early() {
    use MountedTypedCommandFullOperationStage::{AwaitingAck,Publishing,Retiring};
    use TypedOperationResultLane::{QueryResult,Terminal};
    let token=TypedOperationResultToken{receiver:5,operation:7,generation:11,sequence:0,attempt:1};
    let mut m=Mounted{result_page:Some(Page{token,lane:QueryResult}),stage:AwaitingAck,pending_artifact_publication:None,
        owned_child_committed:false,pending_child_publication:None,diagnostics:None,owned_child_result_pending:false,
        page_publication:PageState{query_result_acked:false},publication:None,result_sequence:0};
    assert!(!m.acknowledge_result_page(TypedOperationResultToken{generation:12,..token}).unwrap());
    assert!(m.acknowledge_result_page(token).is_err());
    m.publication=Some(ArtifactToolCompletionValue::QueryResult(vec![13]));
    assert!(m.acknowledge_result_page(token).unwrap());
    assert_eq!(m.stage,Publishing);
    assert!(m.page_publication.query_result_acked);
    assert!(!m.acknowledge_result_page(token).unwrap());
    let later=TypedOperationResultToken{sequence:1,..token};
    m.result_page=Some(Page{token:later,lane:Terminal});
    m.stage=AwaitingAck;
    assert!(m.acknowledge_result_page(later).unwrap());
    assert_eq!(m.stage,Retiring);
    assert_eq!(m.result_sequence,2);
}
'''
out=Path(sys.argv[1])
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(lane+prefix.replace("METHOD",method).replace("ACK",ack)+tests)
print(out)
