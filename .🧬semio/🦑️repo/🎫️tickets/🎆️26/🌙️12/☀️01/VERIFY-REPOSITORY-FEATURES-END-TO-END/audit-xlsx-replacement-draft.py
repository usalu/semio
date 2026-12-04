"""🧪 Exercise actual replacement staging and cancellation with shaped native field loans."""
from pathlib import Path
import tempfile
import subprocess
import json
from xml.dom import minidom

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-replacement-publication.py"
source = fixture.read_text().split("\nchecks = r")[0]
sample = {"__file__": str(fixture), "__name__": "draft_fixture"}
exec(compile(source, str(fixture), "exec"), sample)
prior = sample["prior"]
support = sample["support"].replace("node_path:Vec<usize> }", "node_path:Vec<usize>, namespace_uri:String }")
support = "\n".join(line for line in support.splitlines() if "pub use crate::{MaterializedRevisionView" not in line and "pub use crate::replacement::WorksheetCellReplacementView" not in line) + "\n"
support = support.replace("RetainedWorkOutcome<T>{result:Result<T,ValueError>", "RetainedWorkOutcome<T,E=ValueError>{result:Result<T,E>")
support = support.replace("copied_bytes:usize }", "copied_bytes:usize, retained_capacity_bytes:usize, released_bytes:usize }")
support = support.replace("copied_bytes:demand.copy_bytes}", "copied_bytes:demand.copy_bytes,..Default::default()}")
support = support.replace("copy_bytes:usize, depth:usize }", "copy_bytes:usize, depth:usize, capacity_bytes:usize, release_bytes:usize, maximum_capacity_bytes:usize }")
support = support.replace("depth:1 }", "depth:1,..Default::default() }").replace("depth:1 };", "depth:1,..Default::default() };")
support = support.replace("source:Option<retained_clone::OriginalSourceTurnIdentity>}", "source:Option<retained_clone::OriginalSourceTurnIdentity>,actual:&'a mut Option<usize>}")
support = support.replace("    fn grant(&self)", "    fn actual(&mut self)->&mut Option<usize>{self.actual}\n    fn grant(&self)")
support = support.replace("grant.depth>=demand.depth}", "grant.depth>=demand.depth&&grant.capacity_bytes>=demand.capacity_bytes&&grant.release_bytes>=demand.release_bytes}")
support = support.replace("mod retained_clone {", "mod retained_clone { pub use crate::{RetainedClone,RetainedCloneClose,start_retained_close};")
support = support.replace("pub use crate::XmlNode;","pub use crate::XmlNode;")
support = support.replace("fn invariant(s: &'static str)->Self{Self(s)}", "fn invariant(s: &'static str)->Self{Self(s)}")
support = support.replace("pub struct XlsxXmlPartsDelta", "pub struct XlsxXmlPartsDelta")
support = support.replace("pub struct XmlChildrenDiff{ removed:Vec<usize>,added:Vec<()>", "pub struct XmlChildrenDiff{ removed:Vec<usize>,added:Vec<XmlChildAdded>")
support = support.replace("XmlChildModified, XmlChildrenDiff", "XmlChildAdded, XmlChildModified, XmlChildrenDiff")
support += r'''
use crate::Attr as XmlAttr;

pub struct XmlChildAdded { node: XmlNode }
pub struct ScalarDiffInputs { pub added: Vec<XmlChildAdded>, pub inner: Vec<XmlChildModified>, pub outer: Vec<XmlChildModified>, pub parts: Vec<XlsxXmlPartModification> }
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_insert;
extern crate self as semio_framework_replication_retained;
pub use buffers::WorksheetDiffBacking;
pub trait RetainedClone: Clone + Send + 'static {}
impl<T:Clone+Send+'static> RetainedClone for T {}
pub mod retirement { pub trait RetireOwned: Send + 'static {} impl<T:Send+'static> RetireOwned for T {} }
pub type RetainedCloneGrant=RetirementDemand;
pub struct OriginalRetirementCloseLoan<'a>(&'a ());
pub enum RetainedWorkPoll{Complete(RetainedWorkOutcome<RetainedCloneStep>)}
pub type OriginalRetirementPoll=RetainedWorkPoll;
#[derive(Default)] pub struct RetainedCloneClose{ active:bool }
impl RetainedCloneClose{
    fn is_empty(&self)->bool{!self.active}
    fn requires_original_birth(&self)->bool{false}
    fn requires_original_control(&self)->bool{false}
    fn step_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{unreachable!()}
    fn next_owner_demands<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<RetirementDemand,ValueError>{Ok(base_quote())}
    fn next_owner_work<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<u64,ValueError>{Ok(1)}
    fn begin_granted<T>(&mut self,value:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{
        assert!(value.take().is_some() && !self.active);
        assert!(effect.performed(1).unwrap()); self.active=true;
        RetainedWorkOutcome { result:Ok(Some(RetainedCloneStep::Complete(Default::default()))),work:1 }
    }
    fn step_into<'r>(&mut self,_:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{
        assert!(self.active && effect.performed(1).unwrap()); self.active=false;
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    fn recover_step_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Result<Done<'r>,ValueError>{unreachable!()}
    fn step_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Result<Done<'r>,ValueError>{unreachable!()}
    fn recover_step_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Result<Done<'r>,ValueError>{unreachable!()}
}
fn base_quote()->RetirementDemand{RetirementDemand{copy_bytes:500,depth:1,..Default::default()}}
pub fn start_retained_close(flag:&mut bool,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress>{
    assert!(!*flag&&effect.performed(1).unwrap()); *flag=true;
    RetainedWorkOutcome{result:Ok(Default::default()),work:1}
}
impl RetainedCloneStep { fn progress(&self)->RetainedCloneProgress { match self { Self::Complete(value)|Self::Progress(value)=>*value } } }
pub struct Reply<'r>{progress:bool, marker:std::marker::PhantomData<&'r ()>}
pub type Done<'r>=Option<Result<RetainedCloneStep,ValueError>>;
impl Reply<'_>{
    fn new()->Self{Self{progress:false,marker:Default::default()}}
    fn progress(mut self)->Self{self.progress=true;self}
    fn complete(self,value:Result<RetainedCloneStep,ValueError>)->Done<'static>{
        Some(value.map(|step|if self.progress{RetainedCloneStep::Progress(step.progress())}else{step}))
    }
}
#[derive(Default)] pub struct Flight(Option<(u8,usize,u64)>);
impl Flight { pub fn idle(&self)->bool{self.0.is_none()} }
pub enum RetirementPollExit { Pending, Failed(ValueError) }
impl From<ValueError> for RetirementPollExit { fn from(error:ValueError)->Self{Self::Failed(error)} }
pub fn conclude<'r>(
    effect:&mut RetainedAllocationEffect<'_>, before:u128, result:Result<RetainedCloneStep,RetirementPollExit>, work:u128,
    _:impl FnOnce(&RetainedCloneStep)->RetainedCloneProgress, reply:Reply<'r>,
)->Result<Done<'r>,ValueError>{
    assert_eq!(effect.performed_work()-before,work);
    Ok(match result {Ok(step)=>reply.complete(Ok(step)),Err(RetirementPollExit::Pending)=>None,Err(RetirementPollExit::Failed(error))=>reply.complete(Err(error))})
}
#[macro_export]
macro_rules! retained_routed {
    ($flight:expr,$effect:ident,$recover:expr,$route:expr,$body:expr,$max:expr,None,$work:expr,|$r:ident|$fresh:expr,$again:expr) => {{
        let selected=($route,$body,$max);
        if $recover { assert_eq!($flight.0,Some(selected)); }
        else { assert!($flight.0.is_none()); }
        let before=$effect.performed_work();
        let $r=Reply::new();
        let done=if $recover{$again}else{$fresh}?;
        $work+=$effect.performed_work()-before;
        match done {
            Some(result)=>{$flight.0=None;result}
            None=>{$flight.0=Some(selected); return Err(RetirementPollExit::Pending);}
        }
    }}
}
pub mod retained{
    pub use crate::{Done,Flight,Reply,conclude,native_child,RetainedFieldPreparation};
}
pub fn native_child(
    effect:&mut RetainedAllocationEffect<'_>, work:&mut u128,
    callback:impl for<'r> FnOnce(&mut RetainedAllocationEffect<'_>,Reply<'r>)->Result<Done<'r>,ValueError>,
)->Result<Result<RetainedCloneStep,ValueError>,ValueError>{
    let before=effect.performed_work();let value=callback(effect,Reply::new())?;*work+=effect.performed_work()-before;
    value.ok_or(ValueError("native transfer cannot be deferred"))
}
pub struct RetainedFieldPreparation<T>{ value:Option<T>, awaiting:bool, closing:bool, closed:bool }
impl<T> Default for RetainedFieldPreparation<T>{fn default()->Self{Self{value:None,awaiting:false,closing:false,closed:false}}}
impl<T:RetainedClone> RetainedFieldPreparation<T>{
    pub fn embedded_birth_work()->Result<u64,ValueError>{Ok(1)}
    pub fn demand(&self,_:retained_clone::RetainedCloneRef<'_,T>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(base_quote())}
    pub fn advance_work_demand(&self,_:retained_clone::RetainedCloneRef<'_,T>,_:usize,_:u64)->Result<u64,ValueError>{Ok(1)}
    pub fn value(&self)->Option<&T>{self.value.as_ref()}
    pub fn exchange_demand(&self)->Result<RetirementDemand,ValueError>{Ok(base_quote())}
    pub fn advance_into<'r>(&mut self,_:retained_clone::RetainedCloneRef<'_,T>,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Result<Done<'r>,ValueError>{
        assert!(!self.awaiting&&!self.closing&&self.value.is_none()&&effect.performed(1).unwrap()); self.awaiting=true; Ok(None)
    }
    pub fn recover_advance_into<'r>(&mut self,value:retained_clone::RetainedCloneRef<'_,T>,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{
        assert!(self.awaiting&&!self.closing&&effect.performed(1).unwrap()); self.awaiting=false; self.value=Some(value.value.clone());
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    pub fn take_into<'r>(&mut self,output:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{
        assert!(output.is_none() && !self.awaiting && effect.performed(1).unwrap()); *output=self.value.take();
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    pub fn close_started(&self)->bool{self.closing}
    pub fn terminal_is_empty(&self)->bool{self.closed}
    pub fn requires_original_birth(&self)->bool{false}
    pub fn requires_original_control(&self)->bool{false}
    pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{unreachable!()}
    pub fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(base_quote())}
    pub fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
    pub fn begin_close_demand(&self)->RetirementDemand{base_quote()}
    pub fn begin_close_work_demand(&self)->u64{1}
    pub fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
        start_retained_close(&mut self.closing,effect)
    }
    pub fn close_into<'r>(&mut self,_:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{
        assert!(self.closing&&!self.awaiting&&effect.performed(1).unwrap()); self.value.take(); self.closed=true;
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    pub fn recover_close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Result<Done<'r>,ValueError>{unreachable!()}
    pub fn close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Result<Done<'r>,ValueError>{unreachable!()}
    pub fn recover_close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Result<Done<'r>,ValueError>{unreachable!()}
}
'''
checks = r'''
use projection::ReplacementDiffBinding;
use framing::{ReplacementDiffParts,frame_replacement_paid,replacement_frame_demand};
use draft::{ReplacementDraftSources,StoreReplacementDraft};
use issuing::{project_replacement_sources,replacement_source_quote};
impl RetainedCloneProgress {
    fn checked_add(self,rhs:Self)->Result<Self,ValueError>{Ok(self.saturating_add(rhs))}
    fn saturating_add(self,rhs:Self)->Self{Self{copied_items:self.copied_items.saturating_add(rhs.copied_items),copied_bytes:self.copied_bytes.saturating_add(rhs.copied_bytes),retained_capacity_bytes:self.retained_capacity_bytes.saturating_add(rhs.retained_capacity_bytes),released_bytes:self.released_bytes.saturating_add(rhs.released_bytes)}}
}
impl ValueError{fn retained_progress(&self)->RetainedCloneProgress {Default::default()}}
struct AuthoredDraft { address:XlsxCellAddress, value:XlsxCellValue, node:Option<XmlNode> }
impl issuing::SetCellReplacementSource for AuthoredDraft {
    fn replacement_fields(&self)->Option<issuing::ReplacementMutationFields<'_>> {
        Some(issuing::ReplacementMutationFields {address:&self.address,value:&self.value,node:&self.node})
    }
}

use retained_clone::{OriginalSourceTurnIdentity as Turn,RetainedCloneRef as Ref};
use coordinate::{ReplacementCoordinates,ReplacementCoordinateStep};
use qualified::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor};
pub struct XlsxSnapshot { root: XmlNode }
#[derive(Debug,PartialEq)]
pub enum XlsxCellValue { Number(f64), Boolean(bool), SharedString(usize), Empty }
impl StoreCellSource {
    fn position_in(&self,snapshot:Ref<'_,XlsxSnapshot>,address:Ref<'_,XlsxCellAddress>)->Option<Position>{(snapshot.id==2).then(||self.position_for(address)).flatten()}
    fn root_demand()->RetirementDemand { retained_clone::RetainedCloneRef::<XlsxSnapshot>::projection_demand::<XmlNode>() }
    fn root_work()->Result<u64,ValueError>{retained_clone::RetainedCloneRef::<XlsxSnapshot>::projection_work_demand(1)}
    fn project_root<'a>(&self,snapshot:Ref<'a,XlsxSnapshot>,address:Ref<'_,XlsxCellAddress>,grant:RetirementDemand,work:u64)->RetainedWorkOutcome<Option<(Ref<'a,XmlNode>,RetainedCloneProgress)>> {
        if self.position_for(address).is_none() { return RetainedWorkOutcome { result:Err(ValueError("wrong address")),work:0 }; }
        snapshot.project_paid(0,1,work,grant,|doc|RetainedWorkOutcome{result:Ok(&doc.root),work:1})
    }
}
struct StoreCellArrayMembership(bool);
impl StoreCellArrayMembership {
    fn authorizes_edit(&self, _: &StoreCellSource, _: Ref<'_, XlsxSnapshot>, _: Ref<'_, XlsxCellAddress>) -> bool { !self.0 }
}
const NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
fn prove(
    target:&StoreCellSource,snapshot:Ref<'_,XlsxSnapshot>,sources:ReplacementDraftSources<'_>,accepted:bool,
    used:&mut u128,actual:&mut Option<usize>,
)->Option<ReplacementCoordinates>{
    let mut proof=None;
    let quote=ReplacementCoordinates::custody_demand();
    assert!(matches!(ReplacementCoordinates::receive(target,snapshot,sources,&mut proof,&mut issued(used,actual,quote,5)).unwrap(),RetainedCloneStep::Progress(_)));
    assert!(proof.is_none());
    ReplacementCoordinates::receive(target,snapshot,sources,&mut proof,&mut issued(used,actual,quote,6)).unwrap();
    let mut other=snapshot; other.id=991;
    let mut foreign_output=None; let before=*used;
    assert!(ReplacementCoordinates::receive(target,other,sources,&mut foreign_output,&mut issued(used,actual,quote,6)).is_err());
    assert!(foreign_output.is_none()&&*used==before);
    let mut reached=false;
    for _ in 0..512 {
        let owner=proof.as_mut().unwrap();
        let (quote,work)=ReplacementCoordinates::advance_demand(1).unwrap();
        assert_eq!(owner.advance(target,snapshot,sources,1,&mut issued(used,actual,quote,work-1)).work,0);
        let mut foreign=sources;foreign.node.id=40;
        assert!(owner.advance(target,snapshot,foreign,1,&mut issued(used,actual,quote,work)).result.is_err());
        let allocations=ALLOCATIONS.load(Ordering::Relaxed);
        let turn=owner.advance(target,snapshot,sources,1,&mut issued(used,actual,quote,work));
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),allocations);
        assert!(turn.work<=u128::from(work));
        match turn.result.unwrap(){
            ReplacementCoordinateStep::Progress(_)=>assert!(!owner.authorizes(target,snapshot,sources)),
            ReplacementCoordinateStep::Accepted(_)=>{assert!(accepted&&owner.authorizes(target,snapshot,sources));reached=true;break;}
            ReplacementCoordinateStep::Refused(_,_)=>{assert!(!accepted&&!owner.authorizes(target,snapshot,sources));reached=true;break;}
        }
    }
    assert!(reached);
    if !accepted {
        ReplacementCoordinates::retire(&mut proof,&mut issued(used,actual,quote,1)).unwrap();
    }
    proof
}
use original_direct::{OriginalDirectCellValue,OriginalDirectCellStep};
fn direct_case(root:XmlNode,expected:Option<XlsxCellValue>){
    let target=StoreCellSource(Position{path:[0,0,0]});
    let snapshot=XlsxSnapshot{root}; let snapshot=Ref{value:&snapshot,id:2};
    let address=XlsxCellAddress {part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()};
    let address=Ref{value:&address,id:3}; let mut foreign=address;foreign.id=33;
    let mut used=0;let mut actual=None;let mut proof=None;
    let birth=OriginalDirectCellValue::custody_demand();
    let mut other=snapshot;other.id=21;let prior=used;
    assert!(OriginalDirectCellValue::receive(&target,other,address,&mut proof,&mut issued(&mut used,&mut actual,birth,4)).is_err());
    assert!(proof.is_none()&&used==prior);
    assert!(matches!(OriginalDirectCellValue::receive(&target,snapshot,address,&mut proof,&mut issued(&mut used,&mut actual,birth,3)).unwrap(),RetainedCloneStep::Progress(_)));
    OriginalDirectCellValue::receive(&target,snapshot,address,&mut proof,&mut issued(&mut used,&mut actual,birth,4)).unwrap();
    let mut got=None; let mut terminal=false;
    for _ in 0..512{
        let owner=proof.as_mut().unwrap();
        let (quote,work)=owner.next_demand(1).unwrap();
        assert_eq!(owner.advance(&target,snapshot,address,1,&mut issued(&mut used,&mut actual,quote,work-1)).work,0);
        assert!(owner.advance(&target,snapshot,foreign,1,&mut issued(&mut used,&mut actual,quote,work)).result.is_err());
        let mark=ALLOCATIONS.load(Ordering::Relaxed);
        let turn=owner.advance(&target,snapshot,address,1,&mut issued(&mut used,&mut actual,quote,work));
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),mark);
        assert!(turn.work<=u128::from(work));
        match turn.result.unwrap(){
            OriginalDirectCellStep::Progress(_)=>{}
            OriginalDirectCellStep::Unsupported(_)=>{terminal=true;break;}
            OriginalDirectCellStep::Ready(_)=>{
                let wd=OriginalDirectCellValue::value_demand();
                assert!(owner.value(&target,snapshot,address,&mut issued(&mut used,&mut actual,wd,3)).unwrap().is_none());
                assert!(owner.value(&target,snapshot,foreign,&mut issued(&mut used,&mut actual,wd,4)).is_err());
                let (value,_)=owner.value(&target,snapshot,address,&mut issued(&mut used,&mut actual,wd,4)).unwrap().unwrap();
                got=Some(value);terminal=true;break;
            }
        }
    }
    assert!(terminal); assert_eq!(got,expected);
    OriginalDirectCellValue::retire(&mut proof,&mut issued(&mut used,&mut actual,birth,1)).unwrap();
    assert!(proof.is_none());
}
fn coordinate_case(root:XmlNode,node:XmlNode,expected:bool) {
    let source=AuthoredDraft{address:XlsxCellAddress{part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()},value:XlsxCellValue::Number(3.0),node:Some(node)};
    let snapshot=XlsxSnapshot{root}; let snapshot=Ref{value:&snapshot,id:2};
    let sources=ReplacementDraftSources{address:Ref{value:&source.address,id:3},part_path:Ref{value:&source.address.part_path,id:4},node:Ref{value:source.node.as_ref().unwrap(),id:5}};
    let mut used=0;let mut actual=None;
    let mut result=prove(&StoreCellSource(Position{path:[0,0,0]}),snapshot,sources,expected,&mut used,&mut actual);
    if result.is_some() {
        ReplacementCoordinates::retire(&mut result,&mut issued(&mut used,&mut actual,ReplacementCoordinates::custody_demand(),1)).unwrap();
    }
    assert!(result.is_none());
}

fn issued<'a>(used:&'a mut u128,actual:&'a mut Option<usize>,mut grant:RetirementDemand,work:u64)->RetainedAllocationEffect<'a> {
    grant.maximum_capacity_bytes=grant.capacity_bytes;
    RetainedAllocationEffect{granted:grant,remaining:work,work:used,source:Some(Turn(7)),actual}
}
fn check(node:XmlNode){
    let target=StoreCellSource(Position{path:[1,0,1]});
    let mut used=0;let mut actual=None;let mut owner=None;
    let source=AuthoredDraft{address:XlsxCellAddress {part_path:"xl/表-東京.xlsx".into(),node_path:vec![1,0,1],namespace_uri:NS.into()},value:XlsxCellValue::Number(4.0),node:Some(node.clone())};
    let (quote,work)=replacement_source_quote::<AuthoredDraft>().unwrap();
    let wrong=AuthoredDraft{address:XlsxCellAddress {part_path:"xl/表-東京.xlsx".into(),node_path:vec![1,0,1],namespace_uri:NS.into()},value:XlsxCellValue::Number(5.0),node:None};
    let missing=project_replacement_sources(Ref{value:&wrong,id:3},&mut issued(&mut used,&mut actual,quote,work));
    assert!(missing.result.is_err()&&missing.work==u128::from(work));
    let (typed_quote,typed_work)=issuing::set_cell_replacement_source_quote::<AuthoredDraft>().unwrap();
    let typed=issuing::project_set_cell_replacement_sources(Ref{value:&wrong,id:3},&mut issued(&mut used,&mut actual,typed_quote,typed_work));
    assert_eq!(typed.work,u128::from(typed_work));
    let (typed,mark)=typed.result.unwrap().unwrap();
    assert!(typed.requires_reconstruction()&&std::ptr::eq(typed.address().get(),&wrong.address)&&std::ptr::eq(typed.part_path().get(),&wrong.address.part_path));
    assert!(std::ptr::eq(typed.value().get(),&wrong.value)&&matches!(typed.value().get(),XlsxCellValue::Number(5.0)));
    assert_eq!(mark.copied_bytes,typed_quote.copy_bytes);
    let joined=issuing::project_set_cell_replacement_sources(Ref{value:&source,id:3},&mut issued(&mut used,&mut actual,typed_quote,typed_work)).result.unwrap().unwrap().0;
    assert!(!joined.requires_reconstruction()&&std::ptr::eq(joined.value().get(),&source.value));
    let (node_quote,node_work)=issuing::SetCellReplacementSources::authored_quote().unwrap();
    assert!(joined.authored(&mut issued(&mut used,&mut actual,node_quote,node_work-1)).result.unwrap().is_none());
    let (projected,_)=joined.authored(&mut issued(&mut used,&mut actual,node_quote,node_work)).result.unwrap().unwrap();
    assert!(std::ptr::eq(projected.node.get(),source.node.as_ref().unwrap()));
    let turn=project_replacement_sources(Ref{value:&source,id:3},&mut issued(&mut used,&mut actual,quote,work-1));
    assert!(turn.result.unwrap().is_none()&&turn.work==0);
    let turn=project_replacement_sources(Ref{value:&source,id:3},&mut issued(&mut used,&mut actual,quote,work));
    assert_eq!(turn.work,u128::from(work));
    let (sources,mark)=turn.result.unwrap().unwrap();
    assert_eq!(mark.copied_bytes,quote.copy_bytes);
    let addr=&source.address;
    let worksheet=XlsxSnapshot {root:element("worksheet",&[("xmlns",NS)],vec![XmlNode::Comment{text:"pad".into()},element("sheetData",&[],vec![element("row",&[],vec![element("c",&[("r","A1")],vec![]),element("c",&[("r","B1")],vec![])])])])};
    let snapshot=Ref{value:&worksheet,id:2};
    let proof=prove(&target,snapshot,sources,true,&mut used,&mut actual).unwrap();
    let array=StoreCellArrayMembership(false);
    let birth=StoreReplacementDraft::receive_demand();
    let work=StoreReplacementDraft::receive_work().unwrap();
    assert!(StoreReplacementDraft::receive(&proof,&StoreCellArrayMembership(true),&target,snapshot,sources,&mut owner,&mut issued(&mut used,&mut actual,birth,work)).is_err());
    assert!(owner.is_none());
    let different=addr.part_path.clone();
    let mut wrong=sources;wrong.part_path.value=&different;
    assert!(StoreReplacementDraft::receive(&proof,&array,&target,snapshot,wrong,&mut owner,&mut issued(&mut used,&mut actual,birth,work)).is_err());
    let mut completed=0;
    for cut in 0..64 {
        StoreReplacementDraft::receive(&proof,&array,&target,snapshot,sources,&mut owner,&mut issued(&mut used,&mut actual,birth,work)).unwrap();
        let mut stage=owner.take().unwrap();
        let mut turns=0;
        while !stage.published()&&turns<cut {
            let (quote,work)=stage.demand(sources,4096,4.max(128)).unwrap();
            actual=None;
            let denied=stage.advance_into(&target,sources,4096,128,&mut issued(&mut used,&mut actual,Default::default(),work),Reply::new(),false).unwrap().unwrap().unwrap();
            assert!(matches!(denied,RetainedCloneStep::Progress(_)));
            let got=stage.advance_into(&target,sources,4096,128,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),false).unwrap();
            if got.is_none(){
                assert!(stage.begin_close_paid(&mut issued(&mut used,&mut actual,birth,1)).result.is_err());
                let mut wrong=sources;wrong.node.id=99;
                assert!(stage.advance_into(&target,wrong,4096,128,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),true).is_err());
                stage.advance_into(&target,sources,4096,128,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),true).unwrap().unwrap().unwrap();
            }else{got.unwrap().unwrap();}
            turns+=1;
        }
        if stage.published(){
            completed+=1;
            let diff=if completed==2 { stage.take_diff() } else { None };
            if let Some(diff)=diff {
            let binding=stage.publication().unwrap();
            actual=None;
            let (issued_node,_)=binding.project(sources.address,Ref{value:&diff,id:6},&mut issued(&mut used,&mut actual,ReplacementDiffBinding::projection_demand(),ReplacementDiffBinding::projection_work().unwrap())).result.unwrap().unwrap();
            assert_eq!(issued_node.get(),&node);
            assert!(stage.take_diff().is_none());
            }
        }
        stage.begin_close_paid(&mut issued(&mut used,&mut actual,birth,1)).result.unwrap();
        for _ in 0..32{
            if stage.terminal_is_empty(){break;}
            let (quote,work)=stage.close_quote(4096).unwrap();
            actual=None;
            stage.close_into(None,4096,&mut issued(&mut used,&mut actual,quote,work),Reply::new(),false).unwrap().unwrap().unwrap();
        }
        assert!(stage.terminal_is_empty());
        if completed==2{assert!(turns>8);break;}
    }
    assert_eq!(completed,2);
}
'''
base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema/🧬️mutations"
edition = base / "↩️retained-inverse"
buffers = base / "🧳️retained-insert/💾️diff-backing/🦀️.rs"
support = support.replace("pub mod snapshot { pub use crate::XmlNode; }", "pub mod snapshot { pub(crate) use crate::{XmlNode,XmlAttr,XlsxSnapshot,XlsxCellValue}; }").replace("pub mod vocabulary { pub mod revision {", "pub mod vocabulary { pub(crate) use crate::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor}; pub mod revision {")
support = support.replace("pub use standards::v_ecma_376::subsets::base::schema;", "pub use standards::v_ecma_376::subsets::base::schema;\nmod xlsx_model{pub use crate::schema::{diff,snapshot};}")
includes = [("projection", edition / "replacement-projection.rs"), ("framing", edition / "replacement-frame.rs"), ("draft", edition / "replacement-draft.rs"), ("coordinate", edition / "replacement-coordinate.rs"), ("original_direct", edition / "original-direct-cell-value.rs"), ("qualified", base.parent / "🗣️vocabulary/🏷️qualified-names/🦀️.rs"), ("issuing", edition / "replacement-source.rs"), ("buffers", buffers)]
includes.extend((kind, edition / file) for kind, file in [
    ("numeric_layout", "numeric-replacement-layout.rs"), ("numeric_cell", "numeric-replacement-cell.rs"),
])
includes.append(("numeric_text", base / "🧳️retained-insert/🔢️numeric-text/🦀️.rs"))
drive = (edition / "drive.rs").read_text().split("pub(super) fn stage_text", 1)[1]
support += "\nmod drive { use super::*; use std::mem::size_of; pub(super) fn stage_text" + drive + "}\n"
support += "\nimpl Default for XlsxDiff { fn default() -> Self { Self { opc:None, xml_parts:None } } }\n"
support += "\nuse numeric_text::ScalarNumericText;\nuse numeric_cell::NumericReplacementCell;\nuse numeric_layout::{DirectCellContent, NumericReplacementLayout};\nuse issuing::SetCellReplacementSources;\nuse draft::NumericReplacementDraftSources;\n"
node = minidom.parseString('<c r="B1"><is><r><t>東京</t></r></is></c>').documentElement
encode = sample["sample"]["encode"]
fixture = json.loads((edition / "🧪️tests/🧫️fixtures/replacement-coordinates.json").read_text())
namespace = fixture["namespace"]
coordinate_cases = []
for case in fixture["cases"]:
    raw_old, raw_new = case["original"], case["authored"]
    root = minidom.parseString(f'<worksheet xmlns="{namespace}"><sheetData><row>{raw_old}</row></sheetData></worksheet>').documentElement
    old = root.getElementsByTagNameNS(namespace, "c")[0]
    authored = minidom.parseString(f'<row xmlns="{namespace}">{raw_new}</row>').documentElement.firstChild
    ref = lambda element: element.getAttribute("r") if element.hasAttribute("r") else None
    expected = authored.localName == "c" and authored.namespaceURI == namespace and ref(old) == ref(authored)
    assert expected == case["accepted"], case["name"]
    coordinate_cases.append(f"coordinate_case({encode(root)},{encode(authored)},{str(expected).lower()});")

numeric_fixture = json.loads((edition / "🧪️tests/🧫️fixtures/original.json").read_text())
numeric_cases = []
for case in numeric_fixture["cases"]:
    original = minidom.parseString(f'<worksheet xmlns="{namespace}"><sheetData><row>{case["node"]}</row></sheetData></worksheet>').documentElement
    expected = {
        "unsupported": "None", "empty": "Some(XlsxCellValue::Empty)",
        "boolean": f'Some(XlsxCellValue::Boolean({str(case["value"]).lower()}))',
    }.get(case["kind"])
    if expected is None:
        expected = f'Some(XlsxCellValue::Number({float(case["value"])}))'
    numeric_cases.append(f"direct_case({encode(original)},{expected});")
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    mounts = "\n".join(f'#[path="{path.resolve()}"] mod {module};' for module,path in includes)
    main.write_text(prior["support"] + support + "\n" + mounts + "\n" + checks + f"fn main(){{check({encode(node)});" + "".join(coordinate_cases + numeric_cases) + "}")
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print("Actual replacement draft stages authored XML and paid backing, recovers pending native clones, and retires every tested cut")
