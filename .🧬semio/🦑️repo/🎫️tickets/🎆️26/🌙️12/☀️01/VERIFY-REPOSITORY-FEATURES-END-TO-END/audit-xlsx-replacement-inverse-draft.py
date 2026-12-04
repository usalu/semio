"""🧪 Exercise actual original capture, inverse staging, frame and cancellation with shaped native owners."""
from pathlib import Path
import tempfile,subprocess
root=Path.cwd();ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-original.py"
env={"__file__":str(fixture),"__name__":"inverse_draft"}
exec(compile(fixture.read_text().split("\nwith tempfile.TemporaryDirectory")[0],str(fixture),"exec"),env)
support=env["support"].replace('namespace_uri:String }','namespace_uri:String, local_name:String, revision:String }')
support=support.replace("pub use crate::{RetainedClone,start_retained_close};","pub use crate::{RetainedClone,RetainedCloneClose,start_retained_close};")
checks=env["env"]["checks"]
glue=env["glue"].replace('capture_case(&owner,snapshot,original,picked);','capture_case(&owner,snapshot,original,picked,if reconstructed {Ref{value:&mutation.address,id:3}} else {Ref{value:&address,id:3}});')
for name in ['support','checks','glue']:
 value=locals()[name]
 value=value.replace('namespace_uri:NS.into()}', 'namespace_uri:NS.into(),local_name:"c".into(),revision:"original".into()}')
 value=value.replace('namespace_uri:address.namespace_uri.clone()}', 'namespace_uri:address.namespace_uri.clone(),local_name:"c".into(),revision:"original".into()}')
 locals()[name]=value
support=locals()['support'];checks=locals()['checks'];glue=locals()['glue']
base=env["env"]["sample"]["edition"]
backing=base.parent/"🧳️retained-insert/💾️inverse-backing/🦀️.rs"
drive=(base/"drive.rs").read_text();drive=drive[drive.index('pub(super) fn stage_text'):]
extra=r"""
#[path="BACKING"] mod inverse_backing;
pub use inverse_backing::{ScalarInverseBacking,ScalarInverseParts,close_scalar_inverse_parts,scalar_inverse_parts_close_demand};
#[derive(Clone,Copy)]pub struct ReplacementCellSources<'a,'b,'c>{pub worksheet:Ref<'a,XmlNode>,pub before:Ref<'b,XmlNode>,pub after:Ref<'c,XmlNode>,pub path:[usize;3]}
use capture::StoreOriginalCellCapture;
pub struct ReplacementCellRevision{ids:[(u64,usize,usize,usize);3],issuer:Turn,hash:u64}
impl ReplacementCellRevision{pub fn token(&self,_:retained_clone::RetainedCloneRef<'_,XlsxSnapshot>,s:ReplacementCellSources<'_,'_,'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(u64,RetainedCloneProgress)>>{let before=effect.performed_work();let result=(||{if self.ids!=[s.worksheet.reference_identity(),s.before.reference_identity(),s.after.reference_identity()]||effect.work_source_turn()!=Some(self.issuer){return Err(ValueError("source"))}if !effect.performed(4)?{return Ok(None)}Ok(Some((self.hash,fixed_mark(RetirementDemand{copy_bytes:8,depth:1,..Default::default()}))))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}}
#[path="FRAME"] mod inverse_frame;pub use inverse_frame::{ReplacementInverseFrame,ReplacementInverseParts,ReplacementInverseRow};
#[path="DRAFT"] mod inverse_draft;
use inverse_draft::{ReplacementInverseSources,StoreReplacementInverseDraft};
struct InverseRow{address:XlsxCellAddress,value:XlsxCellValue,node:XmlNode}
unsafe impl ReplacementInverseRow<XlsxCellValue> for InverseRow{fn from_replacement_inverse(address:XlsxCellAddress,value:XlsxCellValue,node:XmlNode)->Self{Self{address,value,node}}}
fn capture_case(selection:&StoreReplacementSelection,snapshot:Ref<'_,XlsxSnapshot>,selected:ReplacementSelectionSources<'_>,original:Ref<'_,XmlNode>,address:Ref<'_,XlsxCellAddress>){
 let worksheet=Ref{value:&snapshot.get().root,id:snapshot.id};let after=Ref{value:original.get(),id:77};let sources=ReplacementInverseSources{snapshot,selection:selected,address,worksheet,before:original,after,path:[0,0,0]};
 let proof=ReplacementCellRevision{ids:[worksheet.reference_identity(),original.reference_identity(),after.reference_identity()],issuer:Turn(7),hash:0x1234};
 for cut in [0usize,1,3,7,17,40,usize::MAX]{let mut used=0;let mut actual=None;let mut slot:Option<StoreReplacementInverseDraft<InverseRow>>=None;let(q,w)=StoreReplacementInverseDraft::<InverseRow>::receive_quote();
  assert!(StoreReplacementInverseDraft::receive(selection,sources,&proof,&mut slot,&mut issued(&mut used,&mut actual,q,w-1)).result.unwrap().is_none());
  assert!(StoreReplacementInverseDraft::receive(selection,sources,&proof,&mut slot,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().is_some());let owner=slot.as_mut().unwrap();
  for _ in 0..cut.min(1000){if owner.ready(){break}let(demand,work)=owner.advance_quote(selection,sources,4096,4096).unwrap();actual=None;
   let turn=owner.advance_into(selection,sources,&proof,4096,4096,&mut issued(&mut used,&mut actual,demand,work),Reply::new(),false).unwrap();
   if turn.is_none(){assert!(owner.begin_close_paid(&mut issued(&mut used,&mut actual,demand,1)).result.is_err());actual=None;owner.advance_into(selection,sources,&proof,4096,4096,&mut issued(&mut used,&mut actual,demand,work),Reply::new(),true).unwrap().unwrap().unwrap();}
  }
  if cut==usize::MAX{assert!(owner.ready());let mut output=None;let demand=StoreReplacementInverseDraft::<InverseRow>::take_quote();owner.take(&mut output,&mut issued(&mut used,&mut actual,demand,1)).unwrap();let row=output.unwrap().pop().unwrap();assert_eq!(row.node,*original.get());assert!(matches!(row.value,XlsxCellValue::Number(n) if n==12.5));assert_eq!(row.address.node_path,[0,0,0]);assert_eq!(row.address.revision,"0000000000001234");}
  let q=RetirementDemand{copy_bytes:1000,depth:8,..Default::default()};owner.begin_close_paid(&mut issued(&mut used,&mut actual,q,1)).result.unwrap();
  for _ in 0..128{if owner.terminal_is_empty(){break}let(d,w)=owner.close_quote(4096).unwrap();actual=None;owner.close_into(None,4096,&mut issued(&mut used,&mut actual,d,w),Reply::new(),false).unwrap().unwrap().unwrap();}assert!(owner.terminal_is_empty());
 }
}
""".replace("BACKING",str(backing.resolve())).replace("HELPERS",drive).replace("FRAME",str((base/"replacement-inverse-frame.rs").resolve())).replace("DRAFT",str((base/"replacement-inverse-draft.rs").resolve()))
with tempfile.TemporaryDirectory(prefix="replacement-inverse-draft-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(support+"\n"+env["mounts"]+"\n"+checks+glue+extra+"fn main(){"+"".join(env["cases"])+"}");subprocess.run(["rustc","--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=30)
print("Actual replacement inverse orchestration: explicit/reconstructed cases, exact original and cancellation cuts passed")
