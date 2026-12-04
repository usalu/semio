"""🧪 Exercise the actual staged array inverse gate with shaped Store receipts."""
import ast
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.dom.minidom as xml

ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
fixture=json.loads((ticket/"xlsx-array-anchor-backing-law.json").read_text())
cell=xml.parseString(fixture["xml"]).documentElement
expression=cell.firstChild.firstChild.data
assert expression==fixture["expression"]
tree=ast.parse((ticket/"audit-xlsx-array-anchor-lexemes.py").read_text())
support=next(ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.Assign) and isinstance(n.targets[0],ast.Name) and n.targets[0].id=="support")
source=next(repo.rglob("inverse-proved.rs")).read_text()
body=source[source.index("type Witness="):]
staged=next(repo.rglob("insertion-revision.rs")).read_text()
staged=staged[staged.index("pub(super) fn staged_formula("):staged.index("/// 🧵 Runs only inside caller-funded stable future")]
body=staged.replace("pub(super) fn staged_formula", "fn staged_formula")+body
creation=next(repo.rglob("array-creation-transfer.rs")).read_text()
creation="mod transfer{use super::*;\n"+creation[creation.index("/// 🧷 Holds the original insertion proof"):]+"}\n"

host=r'''
use std::{mem::size_of,sync::Arc};
pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u128}
pub type OriginalTurnFailure=ValueError;
impl RetainedAllocationEffect<'_>{fn performed_work(&self)->u128{self.work as u128}}
pub struct StepContext<'a>{issuer:u64,cap:usize,fuel:usize,work:u128,mark:std::marker::PhantomData<&'a()>}
impl StepContext<'_>{fn new(issuer:u64,cap:usize,fuel:usize)->Self{Self{issuer,cap,fuel,work:0,mark:Default::default()}}}
fn run_work(cx:&mut StepContext<'_>,d:RetirementDemand,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>)->Result<bool,ValueError>{
 if cx.cap<d.copy_bytes || cx.fuel==0{return Ok(false);}
 let mut effect=RetainedAllocationEffect::new(1,d.copy_bytes,cx.fuel);
 let r=f(&mut effect);cx.work+=r.work;
 Ok(matches!(r.result?,RetainedCloneStep::Complete(_)))
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum WorksheetChildInsertion{Row{row:usize},Cell{row:usize,cell:usize}}
enum XmlNode{Element{children:Vec<XmlNode>},Text{text:String}}
struct XlsxSnapshot;
struct Read(Arc<XlsxSnapshot>);
type OriginalWorksheetRead=Read;
impl Read{fn snapshot(&self)->&XlsxSnapshot{self.0.as_ref()} fn current(&self)->bool{true}}
struct Hash(u64);
impl Hash{fn hash_value(&self)->u64{self.0}}
#[derive(Clone,Copy)]
struct InsertionRevisionTarget{site:WorksheetChildInsertion,owner:usize}
impl InsertionRevisionTarget{
 fn assembly_issuer(&self,read:&Read,cx:&StepContext<'_>)->bool{cx.issuer==1&&Arc::as_ptr(&read.0) as usize==self.owner}
 fn assembly_location(&self)->(usize,WorksheetChildInsertion){(1,self.site)}
}
pub struct Creation(String);
pub struct InsertionRevisionOutput{node:XmlNode,site:WorksheetChildInsertion,hash:Hash,read:Read,published:bool}
impl InsertionRevisionOutput{
 fn original_target(&self)->InsertionRevisionTarget{InsertionRevisionTarget{site:self.site,owner:Arc::as_ptr(&self.read.0) as usize}}
 fn inverse_source(&self,generation:u64,_:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(&Read,&Hash,&XmlNode,WorksheetChildInsertion,usize),ValueError>{
  if !self.published||generation!=3||cx.issuer!=1||!Arc::ptr_eq(owner,&self.read.0){return Err(ValueError::invariant("invalid proof"));}
  Ok((&self.read,&self.hash,&self.node,self.site,1))
 }
}
pub struct ArrayCreationPreview{marker:usize,site:WorksheetChildInsertion,creation:Option<(Arc<XlsxSnapshot>,Creation)>}
impl ArrayCreationPreview{
 fn holds_anchor_formula_storage(&self,identity:(usize,usize,usize))->bool{self.creation.as_ref().is_some_and(|(_,Creation(s))|(s.as_ptr() as usize,s.len(),s.capacity())==identity)}
 fn into_validated_creation(mut self)->Result<(Arc<XlsxSnapshot>,Creation),Self>{match self.creation.take(){Some(output)=>Ok(output),None=>Err(self)}}

 fn revision_target(&self,_:&XlsxSnapshot)->Result<(usize,[usize;1],WorksheetChildInsertion),&'static str>{Ok((1,[1],self.site))}
 fn matches_transferred_anchor_formula(&self,s:&String)->bool{s.as_ptr() as usize==self.marker}
}
pub struct InverseAddressCheck(bool);
impl InverseAddressCheck{
 fn check(&self,_:&Read,_:&ArrayCreationPreview,_:&ArrayAnchorInverseOwners,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}
 fn complete(&self)->bool{self.0}
 fn receive(_:&Read,_:&ArrayCreationPreview,_:&ArrayAnchorInverseOwners,out:&mut Option<Self>,_:&mut StepContext<'_>)->Result<bool,ValueError>{*out=Some(Self(false));Ok(true)}
 fn advance(&mut self,_:&Read,_:&ArrayCreationPreview,_:&ArrayAnchorInverseOwners,_:&mut StepContext<'_>)->Result<bool,ValueError>{self.0=true;Ok(true)}
}
struct Address{revision:String}
pub struct SetArrayAnchor{formula:Option<String>}
pub enum XlsxMutation{Inverse,CreateArrayFormula(Creation)}
pub struct ArrayAnchorInverseOwners{leaf:SetArrayAnchor,post:Address}
impl ArrayAnchorInverseOwners{
 fn inputs(&self)->Option<(&SetArrayAnchor,&Address)>{Some((&self.leaf,&self.post))}
 fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:20,..Default::default()}}
 fn finish(owner:&mut Option<Self>,residue:&mut Option<SetArrayAnchor>,out:&mut Option<XlsxMutation>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  if effect.fuel<2{return RetainedWorkOutcome{result:Ok(None),work:0};}
  assert!(effect.performed(2).unwrap());
  *residue=Some(owner.take().unwrap().leaf);*out=Some(XlsxMutation::Inverse);
  RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:20,..Default::default()})),work:2}
 }
}
'''
law=r'''

fn creation_law(){
 use transfer::ArrayCreationTransfer;
 let site=WorksheetChildInsertion::Cell{row:0,cell:1};
 let owner=Arc::new(XlsxSnapshot);
 let text=EXPRESSION.to_owned();
 let marker=text.as_ptr() as usize;
 let node=XmlNode::Element{children:vec![XmlNode::Element{children:vec![XmlNode::Text{text}]}]};
 let proof=InsertionRevisionOutput{node,hash:Hash(71),site,read:Read(Arc::clone(&owner)),published:true};
 let mut preview=Some(ArrayCreationPreview{marker,site,creation:None});
 let mut witness=None;
 let quote=ArrayCreationTransfer::receive_demand().copy_bytes;
 let mut denied=StepContext::new(1,quote-1,1);
 assert!(!ArrayCreationTransfer::receive(&proof,preview.as_ref().unwrap(),3,[0;32],&owner,&mut witness,&mut denied).unwrap());
 let mut foreign=StepContext::new(2,quote,1);
 assert!(ArrayCreationTransfer::receive(&proof,preview.as_ref().unwrap(),3,[0;32],&owner,&mut witness,&mut foreign).is_err());
 let mut paid=StepContext::new(1,quote,1);
 assert!(ArrayCreationTransfer::receive(&proof,preview.as_ref().unwrap(),3,[0;32],&owner,&mut witness,&mut paid).unwrap());
 let mut witness=witness.unwrap();
 assert_eq!(witness.revision_hash(),Some(71));
 let mut mutation=None;
 let mut alias=None;
 let d=ArrayCreationTransfer::finish_demand();
 let mut turn=StepContext::new(1,d.copy_bytes,1);
 assert!(witness.finish(&proof.read,&mut preview,&mut mutation,&mut alias,&mut turn).is_err());
 let (formula,read)={
  let InsertionRevisionOutput{node:XmlNode::Element{mut children},read,..}=proof else{panic!()};
  let XmlNode::Element{mut children}=children.pop().unwrap() else{panic!()};
  let XmlNode::Text{text}=children.pop().unwrap() else{panic!()};
  (text,read)
 };
 preview.as_mut().unwrap().creation=Some((Arc::clone(&owner),Creation(EXPRESSION.to_owned())));
 assert!(witness.finish(&read,&mut preview,&mut mutation,&mut alias,&mut turn).is_err());
 preview.as_mut().unwrap().creation=Some((Arc::clone(&owner),Creation(formula)));
 let mut short=StepContext::new(1,d.copy_bytes-1,1);
 assert!(!witness.finish(&read,&mut preview,&mut mutation,&mut alias,&mut short).unwrap());
 assert!(witness.finish(&read,&mut preview,&mut mutation,&mut alias,&mut turn).unwrap());
 assert_eq!(turn.work,1);
 assert!(preview.is_none());
 assert!(Arc::ptr_eq(alias.as_ref().unwrap(),&owner));
 let Some(XlsxMutation::CreateArrayFormula(Creation(expression)))=mutation else{panic!("creation mutation missing");};
 assert_eq!(expression,EXPRESSION);
 assert_eq!(expression.as_ptr() as usize,marker);
 assert_eq!(witness.revision_hash(),Some(71));
 println!("Verified authenticated creation mutation, original formula and workbook alias transfer.");
}
fn main(){
 creation_law();
 for site in [WorksheetChildInsertion::Cell{row:0,cell:1},WorksheetChildInsertion::Row{row:0}] {
  for fault in 0..4 {
   let owner=Arc::new(XlsxSnapshot);
   let hash=0xd591bc16a122f6e8;
   let text=EXPRESSION.to_owned();
   let mark=text.as_ptr() as usize;
   let cell=XmlNode::Element{children:vec![XmlNode::Element{children:vec![XmlNode::Text{text}]}]};
   let node=if matches!(site,WorksheetChildInsertion::Row{..}){XmlNode::Element{children:vec![cell]}}else{cell};
   let proof=InsertionRevisionOutput{node,hash:Hash(hash),site,read:Read(Arc::clone(&owner)),published:true};
   let preview=ArrayCreationPreview{marker:if fault==3{0}else{mark},site,creation:None};
   let mut post=format!("{hash:016x}");
   if fault==1{post.replace_range(15..,"0");}
   let mut expression=EXPRESSION.to_owned();
   if fault==2{expression.replace_range(0..1,"Z");}
   let mut inputs=Some(ArrayAnchorInverseOwners{leaf:SetArrayAnchor{formula:Some(expression)},post:Address{revision:post}});
   let addresses=InverseAddressCheck(true);
   let mut inverse=ProvedArrayInverse::default();
   if fault==0{assert!(!inverse.authenticate(&addresses,&proof,&preview,inputs.as_ref().unwrap(),3,[0;32],&owner,&StepContext::new(1,usize::MAX,1)).unwrap());}
   let mut residue=None;
   let mut out=None;
   let mut turn=StepContext::new(1,usize::MAX,2);
   assert!(inverse.finish(&addresses,&proof,&preview,&mut inputs,&mut residue,&mut out,3,[0;32],&owner,&mut turn).is_err());
   let mut denied=StepContext::new(2,usize::MAX,1);
   assert!(inverse.advance(&addresses,&proof,&preview,inputs.as_ref().unwrap(),3,[0;32],&owner,&mut denied).is_err());
   let mut succeeded=false;
   for _ in 0..16+EXPRESSION.len(){
    let quote=ProvedArrayInverse::demand().copy_bytes;
    let mut short=StepContext::new(1,quote-1,1);
    let response=inverse.advance(&addresses,&proof,&preview,inputs.as_ref().unwrap(),3,[0;32],&owner,&mut short);
    if fault!=3{assert!(!response.unwrap());}
    assert_eq!(short.work,0);
    let mut paid=StepContext::new(1,quote,1);
    match inverse.advance(&addresses,&proof,&preview,inputs.as_ref().unwrap(),3,[0;32],&owner,&mut paid){
     Ok(true)=>{succeeded=true;break;}
     Ok(false)=>assert_eq!(paid.work,1),
     Err(_)=>break,
    }
   }
   assert_eq!(succeeded,fault==0);
   if succeeded{
    assert!(inverse.authenticate(&addresses,&proof,&preview,inputs.as_ref().unwrap(),3,[0;32],&owner,&StepContext::new(1,usize::MAX,1)).unwrap());
    assert!(inverse.authenticate(&addresses,&proof,&preview,inputs.as_ref().unwrap(),3,[0;32],&owner,&StepContext::new(2,usize::MAX,1)).is_err());
    let mut under=StepContext::new(1,usize::MAX,1);
    assert!(!inverse.finish(&addresses,&proof,&preview,&mut inputs,&mut residue,&mut out,3,[0;32],&owner,&mut under).unwrap());
    assert!(inputs.is_some()&&out.is_none());
    assert!(inverse.finish(&addresses,&proof,&preview,&mut inputs,&mut residue,&mut out,3,[0;32],&owner,&mut turn).unwrap());
    assert!(inputs.is_none()&&out.is_some());
    assert_eq!(residue.unwrap().formula.unwrap(),EXPRESSION);
   }
  }
 }
 println!("Verified row and cell inverse proofs, separate formula and revision mismatches, foreign issuer, short grants and funded transfer.");
}
'''
with tempfile.TemporaryDirectory(prefix="array-inverse-proof-",dir=ticket/"🗑️generated") as work:
    place=Path(work)
    code=place/"law.rs"
    binary=place/("law.exe" if __import__("sys").platform=="win32" else "law")
    code.write_text(support+host+body+creation+f"const EXPRESSION:&str={json.dumps(expression)};\n"+law)
    subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(binary)],check=True,timeout=30)
    subprocess.run([str(binary)],check=True,timeout=10)
