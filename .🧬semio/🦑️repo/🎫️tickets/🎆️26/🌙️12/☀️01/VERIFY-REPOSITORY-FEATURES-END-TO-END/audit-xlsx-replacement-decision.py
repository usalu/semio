"""🧪 Exercise paid replacement decision and cancellation across its real child owners."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-equality-drive.py"
scope={"__file__":str(fixture),"__name__":"replacement_decision_fixture"}
exec(compile(fixture.read_text().split("\nlaw=r",1)[0],str(fixture),"exec"),scope)
support=scope["support"]
a=support.index("pub struct StoreReplacementEquality;")
b=support.index("\nextern crate self as semio_s_artifact_stdio_xlsx_base_retained_inverse;",a) if "\nextern crate self as semio_s_artifact_stdio_xlsx_base_retained_inverse;" in support[a:] else -1
# Replace only the original unit owner and its quote implementation.
old='pub struct StoreReplacementEquality;\nimpl StoreReplacementEquality{fn advance_quote(&self,left:Ref<\'_,XmlNode>,right:Ref<\'_,XmlNode>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:body.min(left.id as usize+right.id as usize),depth:1,..Default::default()},maximum.min(7)))}}'
new=r'''
pub struct StoreReplacementEquality{ready:bool,closing:bool,closed:bool,equal:bool}
impl StoreReplacementEquality{
 fn receive_quote()->Result<(RetirementDemand,u64),ValueError>{Ok((base_quote(),1))}
 fn receive(left:Ref<'_,XmlNode>,right:Ref<'_,XmlNode>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  let before=effect.performed_work();let result=if effect.performed(1).unwrap(){*out=Some(Self{ready:false,closing:false,closed:false,equal:left.get()==right.get()});Ok(Some(Default::default()))}else{Ok(None)};RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 fn advance_quote(&self,_:Ref<'_,XmlNode>,_:Ref<'_,XmlNode>,_:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{Ok((base_quote(),maximum.min(1)))}
 fn ready(&self)->bool{self.ready}
 fn result_quote()->RetirementDemand{base_quote()}
 fn result(&self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(bool,RetainedCloneProgress)>>{let before=effect.performed_work();let result=if effect.performed(1).unwrap(){Ok(Some((self.equal,Default::default())))}else{Ok(None)};RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 fn begin_close_quote(&self)->RetirementDemand{base_quote()}
 fn begin_close_work_demand(&self)->u64{1}
 fn close_started(&self)->bool{self.closing}
 fn terminal_is_empty(&self)->bool{self.closed}
 fn requires_original_birth(&self)->bool{false}
 fn requires_original_control(&self)->bool{false}
 fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{unreachable!()}
 fn begin_close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{assert!(effect.performed(1)?);self.closing=true;Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
 fn close_quote(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((base_quote(),1))}
 fn close_into<'r>(&mut self,_:Option<&mut OriginalRetirementCloseLoan<'_>>,_:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{assert!(effect.performed(1)?);self.closed=true;Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
}
'''
assert old in support
support=support.replace(old,new)
old="""if !recover {assert!(effect.performed(1)?);Ok(None)}else{Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}"""
new="""if !recover {assert!(effect.performed(1)?);Ok(None)}else{self.ready=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}"""
assert old in support
support=support.replace(old,new)
support=support.replace("pub mod retained{","pub enum RetainedMutationDecision<D>{Admitted(D,Vec<()>),Refused(Vec<()>)}\npub mod retained{pub use crate::RetainedMutationDecision;")
support += """
pub use root_selection::RootSelectionStep;
pub use driver::ReplacementDraftDrive;
pub use equality_driver::ReplacementEqualityDrive;
"""
root=scope["scope"]["scope"]["scope"]["sample"]["edition"].parent/"🧳️retained-store/replacement-decision.rs"
mounts=scope["mounts"]+f'\n#[path="{root.resolve()}"] mod replacement_decision;'
rootxml=scope["scope"]["scope"]["scope"]["root"]
node=scope["scope"]["scope"]["scope"]["node"]
wrong=scope["scope"]["scope"]["scope"]["wrong"]
encode=scope["scope"]["scope"]["scope"]["encode"]
law=r"""
fn run(authored:bool,unchanged:bool,rejected:bool,boolean:bool,cut:Option<usize>){
 let snapshot_value=XlsxSnapshot{root: ROOT};
 let mutation=AuthoredDraft{address:XlsxCellAddress{part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()},value:if boolean{XlsxCellValue::Boolean(true)}else{XlsxCellValue::Number(if unchanged{7.0}else{9.0})},node:if authored {Some(if rejected {WRONG}else if unchanged {OLD}else{NODE})}else{None}};
 let snapshot=Ref{value:&snapshot_value,id:2};let source=Ref{value:&mutation,id:3};let mut used=0;let mut actual=None;let mut owner=replacement_decision::ReplacementDecision::default();
 for action in 1..1200{
  if owner.decision_ready()||cut==Some(action-1){break}
  actual=None;RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(action as u64));
  let(q,w)=owner.quote(source,snapshot,4096,4096).unwrap();
  if w>0 {let before=used;let denied=owner.advance_into(source,snapshot,4096,4096,&mut issued(&mut used,&mut actual,q,w-1),Reply::new(),false).unwrap();assert!(denied.is_some());assert_eq!(used,before);}
  let turn=owner.advance_into(source,snapshot,4096,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap();
  if turn.is_none(){RECOVER.with(|v|v.set(true));owner.advance_into(source,snapshot,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).unwrap().unwrap().unwrap();}
 }
 if cut.is_none(){assert!(owner.decision_ready());match owner.take_decision(){
  RetainedMutationDecision::Admitted(diff,_)=>{assert!(!rejected);assert_eq!(diff.xml_parts.is_none(),unchanged);
    if boolean {let part=&diff.xml_parts.as_ref().unwrap().modified[0];let XmlNodeDiff::Element(root)=part.patch.document.as_ref().unwrap().root.as_ref().unwrap()else{panic!()};let XmlNodeDiff::Element(sheet)=&root.children.as_ref().unwrap().modified[0].diff else{panic!()};let XmlNodeDiff::Element(row)=&sheet.children.as_ref().unwrap().modified[0].diff else{panic!()};let XmlNodeDiff::Replace{node:Some(XmlNode::Element{attrs,children,..})}=&row.children.as_ref().unwrap().modified[0].diff else{panic!()};assert!(attrs.iter().any(|a|a.name=="t"&&a.value=="b"));let [XmlNode::Element{children,..}]=children.as_slice()else{panic!()};assert!(matches!(children.as_slice(),[XmlNode::Text{text}] if text=="1"));}}

  RetainedMutationDecision::Refused(_)=>assert!(rejected),
 } assert_eq!(owner.unchanged(),unchanged&&!rejected);assert_eq!(owner.publication().is_some(),!unchanged&&!rejected);}
 RECOVER.with(|v|v.set(false));actual=None;
 owner.begin_close_paid(&mut issued(&mut used,&mut actual,RetirementDemand{copy_bytes:4096,depth:10,capacity_bytes:4096,release_bytes:4096,..Default::default()},1)).result.unwrap();
 for _ in 0..400{
  if owner.terminal_is_empty(){break}let(q,w)=owner.close_quote(4096).unwrap();actual=None;
  owner.close_into(None,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap().unwrap().unwrap();
 }
 assert!(owner.terminal_is_empty());
}
fn main(){run(true,false,false,false,None);run(true,true,false,false,None);run(true,false,true,false,None);run(false,false,false,false,None);run(false,true,false,false,None);run(false,false,false,true,None);for cut in [0,1,5,12,16,30,200]{run(true,false,false,false,Some(cut));run(false,false,false,false,Some(cut));}}
""".replace("ROOT",encode(rootxml)).replace("NODE",encode(node)).replace("WRONG",encode(wrong)).replace("OLD",encode(rootxml.getElementsByTagNameNS(scope["scope"]["scope"]["scope"]["sample"]["namespace"],"c")[0]))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["scope"]["checks"]+scope["scope"]["glue"]+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
from openpyxl import Workbook
from io import BytesIO
from zipfile import ZipFile
from xml.etree import ElementTree
book=Workbook();book.active["B1"]=True;output=BytesIO();book.save(output)
with ZipFile(output) as archive:
 xml=ElementTree.fromstring(archive.read("xl/worksheets/sheet1.xml"))
 cell=xml.find(".//{*}c[@r='B1']");assert cell is not None and cell.get("t")=="b" and cell.find("{*}v").text=="1"
print("Actual replacement decision: authored/numeric change, no-op, refusal, pending recovery and closure passed")
