"""🧪 Exercise actual original-value capture using the real selection and shaped native clone."""
from pathlib import Path
from xml.dom import minidom
import tempfile,subprocess
root=Path.cwd();ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-selection.py"
env={"__file__":str(fixture),"__name__":"original_capture"}
exec(compile(fixture.read_text().split("\nwith tempfile.TemporaryDirectory")[0],str(fixture),"exec"),env)
support=env["support"]
support=support.replace('copy_bytes:usize, depth:usize, capacity_bytes:usize, release_bytes:usize, maximum_capacity_bytes:usize }','copy_bytes:usize, depth:usize, capacity_bytes:usize, release_bytes:usize, maximum_capacity_bytes:usize, maximum_copy_bytes:usize, maximum_depth:usize }')
support=support.replace('fn grant(&self)->RetirementDemand{self.granted}', 'fn grant(&self)->RetirementDemand{let mut g=self.granted;g.maximum_copy_bytes=g.copy_bytes;g.maximum_depth=g.depth;g}')
support=support.replace("fn actual(&mut self)->&mut Option<usize>{self.actual}", "fn actual(&mut self)->&mut Option<usize>{self.actual}\n    fn nested(&mut self,mut grant:RetirementDemand)->RetainedAllocationEffect<'_>{grant.copy_bytes=grant.maximum_copy_bytes;grant.depth=grant.maximum_depth;RetainedAllocationEffect{granted:grant,remaining:self.remaining,work:self.work,source:self.source,actual:self.actual}}")
support=support.replace('pub use crate::{RetainedClone,RetainedCloneClose,start_retained_close};','pub use crate::{RetainedClone,RetainedCloneClose,start_retained_close}; pub fn admit_retained_clone_progress(g:crate::RetirementDemand,p:crate::RetainedCloneProgress,_:&str)->Result<crate::RetainedCloneProgress,crate::ValueError>{if p.copied_bytes<=g.copy_bytes{Ok(p)}else{Err(crate::ValueError("progress"))}}')
support=support.replace('impl RetainedCloneClose{','impl RetainedCloneClose{ fn vacant()->Self{Self::default()}')
glue=env["glue"].replace('use selection::{StoreReplacementSelection as Selection,ReplacementSelectionStep,ReplacementSelectionSources};','use selection::{StoreReplacementSelection,StoreReplacementSelection as Selection,ReplacementSelectionStep,ReplacementSelectionSources};')
needle="                    assert!(std::ptr::eq(picked.get(),&children[0]));\n                    let mut staged=None;"
assert needle in glue
glue=glue.replace(needle,"                    assert!(std::ptr::eq(picked.get(),&children[0]));\n                    capture_case(&owner,snapshot,original,picked);\n                    let mut staged=None;")
extra=r"""
pub struct ReplacementInverseParts<M,V>{pub original:Option<XmlNode>,pub value:Option<V>,marker:std::marker::PhantomData<M>}
use capture::StoreOriginalCellCapture;
fn capture_case(selection:&StoreReplacementSelection,snapshot:Ref<'_,XlsxSnapshot>,sources:ReplacementSelectionSources<'_>,original:Ref<'_,XmlNode>){
 let mut used=0;let mut actual=None;let mut slot=None;let(q,w)=StoreOriginalCellCapture::receive_quote().unwrap();
 let wrong=Ref{value:original.get(),id:999};
 assert!(StoreOriginalCellCapture::receive(selection,snapshot,sources,wrong,&mut slot,&mut issued(&mut used,&mut actual,q,w)).result.is_err());assert!(slot.is_none());
 assert!(StoreOriginalCellCapture::receive(selection,snapshot,sources,original,&mut slot,&mut issued(&mut used,&mut actual,q,w-1)).result.unwrap().is_none());
 assert!(StoreOriginalCellCapture::receive(selection,snapshot,sources,original,&mut slot,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().is_some());
 let owner=slot.as_mut().unwrap();
 for _ in 0..8{if owner.ready(){break}let(demand,work)=owner.advance_quote(selection,snapshot,sources,original,4096,4096).unwrap();actual=None;
 let step=owner.advance_into(selection,snapshot,sources,original,4096,4096,&mut issued(&mut used,&mut actual,demand,work),Reply::new(),false).unwrap();
 if step.is_none(){assert!(owner.begin_close_paid(&mut issued(&mut used,&mut actual,demand,1)).result.is_err());actual=None;owner.advance_into(selection,snapshot,sources,original,4096,4096,&mut issued(&mut used,&mut actual,demand,work),Reply::new(),true).unwrap().unwrap().unwrap();}}
 assert!(owner.ready());let mut output=ReplacementInverseParts::<(),XlsxCellValue>{original:None,value:None,marker:std::marker::PhantomData};
 let q=StoreOriginalCellCapture::transfer_quote();let mut later=issued(&mut used,&mut actual,q,1);later.source=Some(Turn(17));owner.transfer(&mut output,&mut later).unwrap();assert_eq!(output.original.as_ref().unwrap(),original.get());assert!(matches!(output.value,Some(XlsxCellValue::Number(n)) if n==12.5));
 owner.begin_close_paid(&mut issued(&mut used,&mut actual,q,1)).result.unwrap();for _ in 0..16{if owner.terminal_is_empty(){break}let(d,w)=owner.close_quote(4096).unwrap();owner.close_into(None,4096,&mut issued(&mut used,&mut actual,d,w),Reply::new(),false).unwrap().unwrap().unwrap();}assert!(owner.terminal_is_empty());let q=StoreOriginalCellCapture::custody_demand();StoreOriginalCellCapture::retire(&mut slot,&mut issued(&mut used,&mut actual,q,1)).unwrap();assert!(slot.is_none());
 cancel_capture_case(selection,snapshot,sources,original);
}
fn cancel_capture_case(selection:&StoreReplacementSelection,snapshot:Ref<'_,XlsxSnapshot>,sources:ReplacementSelectionSources<'_>,original:Ref<'_,XmlNode>){
 for cut in 0..=3 {let mut used=0;let mut actual=None;let mut slot=None;let(q,w)=StoreOriginalCellCapture::receive_quote().unwrap();assert!(StoreOriginalCellCapture::receive(selection,snapshot,sources,original,&mut slot,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().is_some());let owner=slot.as_mut().unwrap();
  for _ in 0..cut {if owner.ready(){break}let(demand,work)=owner.advance_quote(selection,snapshot,sources,original,4096,4096).unwrap();let step=owner.advance_into(selection,snapshot,sources,original,4096,4096,&mut issued(&mut used,&mut actual,demand,work),Reply::new(),false).unwrap();if step.is_none(){owner.advance_into(selection,snapshot,sources,original,4096,4096,&mut issued(&mut used,&mut actual,demand,work),Reply::new(),true).unwrap().unwrap().unwrap();}}
  owner.begin_close_paid(&mut issued(&mut used,&mut actual,q,1)).result.unwrap();for _ in 0..24 {if owner.terminal_is_empty(){break}let(d,w)=owner.close_quote(4096).unwrap();owner.close_into(None,4096,&mut issued(&mut used,&mut actual,d,w),Reply::new(),false).unwrap().unwrap().unwrap();}assert!(owner.terminal_is_empty());let q=StoreOriginalCellCapture::custody_demand();StoreOriginalCellCapture::retire(&mut slot,&mut issued(&mut used,&mut actual,q,1)).unwrap();assert!(slot.is_none());
 }
}
"""
source=env["sample"]["edition"] / "replacement-original.rs"
mounts=env["mounts"]+f'\n#[path="{source.resolve()}"] mod capture;'
encode=env["encode"];ns=env["namespace"]
cases=[]
for ref in ["",' r="A1"']:
 rootnode=minidom.parseString(f'<worksheet xmlns="{ns}"><sheetData><row><c{ref}><v>12.5</v></c></row></sheetData></worksheet>').documentElement
 authored=minidom.parseString(f'<row xmlns="{ns}"><c{ref}><v>9</v></c></row>').documentElement.firstChild
 for reconstructed in ["false", "true"]:cases.append(f'selection_case({encode(rootnode)},{encode(authored)},Some(12.5),{reconstructed},&{[0] if ref else []},0);')
with tempfile.TemporaryDirectory(prefix="replacement-original-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(support+"\n"+mounts+"\n"+env["checks"]+glue+extra+"fn main(){"+"".join(cases)+"}");subprocess.run(["rustc","--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=30)
print("Actual original capture and selection: implicit/explicit cell, exact projection, pending clone, transfer and close passed")
