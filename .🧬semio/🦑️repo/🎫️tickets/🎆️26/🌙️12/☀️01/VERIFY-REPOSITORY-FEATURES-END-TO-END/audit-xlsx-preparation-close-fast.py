# Fast rerun of current source against the previously generated shaped dependencies.
from pathlib import Path
import ast,shutil,subprocess,tempfile
ticket=Path(__file__).parent
prefix=(ticket/"🗑️generated/preparation-shaped-prefix.rs").read_text()
extra="""
 pub fn begin_close_owned(&mut self,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();self.closing=true;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}
 pub fn close_owned(&mut self,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{unreachable!()}
 pub fn retire_owned(out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*out=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:8,..Default::default()})),work:1}}
"""
needle=" pub fn demand(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>"
assert needle in prefix
if 'pub fn begin_close_owned' not in prefix: prefix=prefix.replace(needle,extra+needle,1)
prefix=prefix.replace('pub placement:Option<usize>', 'pub placement:Option<Placement>').replace('pub struct XlsxCellVacancyAddress', 'pub struct Placement{pub index:usize,pub unanchor_next:bool}pub struct XlsxCellVacancyAddress')
prefix+="""
pub enum ScalarUnanchorProgress{Progress(RetainedCloneProgress),NeedWork(usize),Ready(RetainedCloneProgress,usize)}
pub struct ScalarUnanchorProof;impl ScalarUnanchorProof{
 pub fn custody_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}
 pub fn receive(_: &ScalarVacancyProof,_:RetainedCloneRef<'_,XmlNode>,_:RetainedCloneRef<'_,xlsx_inferences::cell_address::XlsxCellVacancyAddress>,out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{e.performed(64)?;*out=Some(Self);Ok(RetainedCloneStep::Complete(Default::default()))}
 pub fn next_demand(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((Self::custody_demand(),1))}
 pub fn advance(&mut self,_:&ScalarVacancyProof,_:RetainedCloneRef<'_,XmlNode>,_:RetainedCloneRef<'_,xlsx_inferences::cell_address::XlsxCellVacancyAddress>,_:usize,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<ScalarUnanchorProgress>{e.performed(1).unwrap();RetainedWorkOutcome{result:Ok(ScalarUnanchorProgress::Ready(Default::default(),0)),work:1}}
 pub fn retire(out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{e.performed(1)?;*out=None;Ok(RetainedCloneStep::Complete(Default::default()))}}
impl ScalarAddressBinding{pub fn receive_with_unanchor(p:&ScalarVacancyProof,_:&ScalarUnanchorProof,r:RetainedCloneRef<'_,XmlNode>,a:RetainedCloneRef<'_,xlsx_inferences::cell_address::XlsxCellVacancyAddress>,o:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{Self::receive(p,r,a,o,e)} pub fn unanchor_successor(&self,_:RetainedCloneRef<'_,XmlNode>,_:RetainedCloneRef<'_,xlsx_inferences::cell_address::XlsxCellVacancyAddress>)->Option<usize>{Some(0)}}
"""
source=next(Path("✏️s").rglob("🧳️retained-insert/🧳️numeric-preparation.rs")).read_text().replace("//!","//",1)
close_path=next(Path("✏️s").rglob("🧳️retained-insert/🧳️numeric-preparation-close.rs")).resolve()
source=source.replace('#[path = "🧳️numeric-preparation-close.rs"]',f'#[path = "{close_path}"]')
source=source.replace("RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX }","RetainedCloneGrant { maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX }")
tree=ast.parse((ticket/"audit-xlsx-preparation-close.py").read_text())
main=next(ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.AugAssign) and isinstance(n.target,ast.Name) and n.target.id=="s")
prefix=prefix.replace('address_value.placement.is_some()','false')
code=prefix+"\nmod overall {\n"+source+"\n}\nuse overall::*;\n"+main
with tempfile.TemporaryDirectory(prefix="preparation-close-fast-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(code);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)

compound=main.replace('for missing in [false,true]', 'for missing in [false]').replace('placement:None,worksheet:', 'placement:Some(xlsx_inferences::cell_address::Placement{index:0,unanchor_next:true}),worksheet:')
code=prefix+"\nmod overall {\n"+source+"\n}\nuse overall::*;\n"+compound
with tempfile.TemporaryDirectory(prefix="preparation-unanchor-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(code);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
print("Compound preparation reached publication and paid cancellation with shaped successor proof and frame")
