import subprocess
from pathlib import Path
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
q=(base/'🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs').read_text().split('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;',1)[1]
c=(base/'🧬️schema/📘️workbook-selection/workbook-epoch.rs').read_text().split('#[cfg(test)]')[0].replace('//!','//',1)
c=c.replace('use semio_s_artifact_stdio_xlsx_base_vocabulary::{iso_date::XlsxIsoEpoch, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, SML_NS, SML_NS_STRICT};','use iso_date::XlsxIsoEpoch;').replace('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;','')
source=(base/'✏️editor/🧵️retained-source/workbook-source.rs').read_text()
def extract(marker):
 start=source.index(marker);i=source.index('{',start)+1;depth=1
 while depth:
  if source[i]=='{':depth+=1
  if source[i]=='}':depth-=1
  i+=1
 return source[start:i]
methods=extract('    pub fn epoch(')+'\n'+extract('    pub fn advance_epoch(')
support=r'''
use std::mem::size_of;
#[derive(Clone,Debug)] pub struct XmlAttr { pub name:String,pub value:String }
#[derive(Clone,Debug)] pub enum XmlNode { Element { name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode> }, Other }
mod iso_date { #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum XlsxIsoEpoch { Calendar1900,Calendar1904 } }
const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const SML_NS_STRICT:&str="http://purl.oclc.org/ooxml/spreadsheetml/main";
#[derive(Debug)] struct ValueError;
impl ValueError { fn invariant(_: &str)->Self{Self} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self} }
#[derive(Debug)] struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure { fn from(_:ValueError)->Self{Self} }
#[derive(Default,Clone,Copy)] struct RetirementDemand { copy_bytes:usize,depth:usize }
#[derive(Default,Clone,Copy)] struct RetainedCloneProgress { copied_items:usize,copied_bytes:usize }
enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
struct RetainedWorkOutcome { result:Result<RetainedCloneStep,ValueError>,work:() }
fn receive_original_retained_work(_: &mut StepContext<'_>,o:RetainedWorkOutcome)->Result<(),OriginalTurnFailure>{o.result?;Ok(())}
struct Parent;
impl Parent { fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())} }
struct Effect;
impl Effect { fn performed(&mut self,_:u64)->Result<bool,ValueError>{Ok(true)} }
struct StepContext<'a> { ready:bool,_l:std::marker::PhantomData<&'a()> }
impl StepContext<'_> {
 fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}
 fn is_cancelled(&self)->bool{false} fn should_yield(&self)->bool{false} fn fuel_remaining(&self)->u64{1}
 fn retained_work_can_enter(&self,_:RetirementDemand)->bool{self.ready} fn retained_grant(&self){}
 fn with_original_source_effect<F>(&mut self,_:(),f:F)->Result<Option<(Result<RetainedCloneStep,ValueError>,())>,OriginalTurnFailure>
 where F:FnOnce(&mut Self,&mut Effect)->Result<RetainedCloneStep,ValueError> {let r=f(self,&mut Effect);Ok(Some((r,())))}
}
struct XlsxSnapshot { root:XmlNode }
struct Read<'a>{snapshot:&'a XlsxSnapshot}
impl Read<'_>{fn snapshot(&self)->&XlsxSnapshot{self.snapshot}}
#[derive(Clone,Copy)] struct Proof<'a>(&'a Read<'a>);
impl<'a> Proof<'a>{fn authenticated_read(self,_:u64,_:[u8;32],_:&(),_:&StepContext<'_>)->Result<&'a Read<'a>,ValueError>{Ok(self.0)}}
struct Discovery;
impl Discovery {fn workbook_root<'a>(&self,s:&'a XlsxSnapshot)->Result<Option<&'a XmlNode>,&'static str>{Ok(Some(&s.root))}}
struct WorkbookSource<'a>{proof:Proof<'a>,owner:&'a (),generation:u64,revision:[u8;32],state:Discovery,epoch:WorkbookEpochCursor,epoch_result:Option<XlsxIsoEpoch>,settled:bool}
impl WorkbookSource<'_>{fn current(&self,_:&StepContext<'_>)->Result<&XlsxSnapshot,ValueError>{Ok(self.proof.0.snapshot())}}
'''
test=r'''
}
#[test] fn paid_epoch_owner_waits_and_publishes(){
 let root=XmlNode::Element{name:"workbook".into(),attrs:vec![XmlAttr{name:"xmlns".into(),value:SML_NS.into()}],children:vec![]};
 let snapshot=XlsxSnapshot{root};let read=Read{snapshot:&snapshot};let owner=();
 let mut source=WorkbookSource{proof:Proof(&read),owner:&owner,generation:0,revision:[0;32],state:Discovery,epoch:WorkbookEpochCursor::default(),epoch_result:None,settled:true};
 let mut cx=StepContext{ready:false,_l:std::marker::PhantomData};assert!(!source.advance_epoch(&mut cx).unwrap());assert_eq!(source.epoch(&cx).unwrap(),None);
 cx.ready=true;for _ in 0..1000{source.advance_epoch(&mut cx).unwrap();if source.epoch(&cx).unwrap().is_some(){break}}
 assert_eq!(source.epoch(&cx).unwrap(),Some(XlsxIsoEpoch::Calendar1900));assert!(!source.advance_epoch(&mut cx).unwrap());
}
'''
out=Path(__file__).parent/'🗑️generated/workbook-epoch-owner-native'
rust=support+q+c+"impl WorkbookSource<'_>{\n"+methods+test
r=subprocess.run(['rustc','--crate-name','epoch_owner','--edition','2021','--test','-','-o',str(out)],input=rust,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],capture_output=True,text=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
