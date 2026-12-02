"""🧪 Exercise actual live preview close, advance and diff method bodies."""
from pathlib import Path
import subprocess,sys,tempfile
p=Path(__file__).resolve().parent
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema')
s=(base/'🧬️mutations/🧭️canonical-edit/🦀️.rs').read_text()
def piece(a,b):
 assert s.count(a)==s.count(b)==1
 return s[s.index(a):s.index(b)]
advance=piece('    pub fn advance(&mut self, grant: usize)', '    /// 📦️ Quotes or admits overlap storage')
begin=piece('    pub fn begin_retirement(&mut self)', '    /// 📨️ Transfers the held diagnostic')
diff=piece('    pub fn prepared_diff(&self)', '    /// 🧾️ Transfers the verified operation')
head=r"""
#![allow(dead_code)]
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize,Ordering};
static SWEEP:AtomicUsize=AtomicUsize::new(0);static DIFF:AtomicUsize=AtomicUsize::new(0);
struct FormulaContentCursor;impl FormulaContentCursor{fn advance(&mut self,_:&str,_:usize)->(usize,Option<bool>){SWEEP.fetch_add(1,Ordering::SeqCst);(1,Some(true))}}
struct Address{node_path:Vec<usize>}struct Creation{formula:String,worksheet:Address}struct Document{root:Option<()>}struct Part{document:Document}struct XlsxSnapshot{xml_parts:Vec<Part>}
#[derive(Debug)] enum ArrayGroupStatus{NeedBudget(usize),Progress,Complete}
struct Vacancy{closing:bool,complete:bool}impl Vacancy{
 fn begin_retirement(&mut self){self.closing=true;}fn is_retiring(&self)->bool{self.closing}fn is_complete(&self)->bool{self.complete}
 fn advance(&mut self,_:&(),_:usize)->Result<(usize,ArrayGroupStatus),String>{SWEEP.fetch_add(1,Ordering::SeqCst);Ok((1,ArrayGroupStatus::Progress))}
 fn sheet_data_index(&self,_:&())->Result<usize,String>{Ok(0)}fn insertion_placement(&self)->Result<(),String>{Ok(())}
}
struct XlsxDiff;struct Plan{diff:XlsxDiff}enum ArrayCreationPlanMode{Forward}
mod cell_address{pub struct ResolvedXlsxWorksheetAddress<'a>{pub part_index:usize,pub node:&'a ()}pub fn scoped_node_at_path<'a>(root:&'a (),_:&[usize])->Result<(&'a (),()),String>{Ok((root,()))}}
fn finish_array_formula_plan(_: &XlsxSnapshot,_:&Creation,_:ArrayCreationPlanMode,_:cell_address::ResolvedXlsxWorksheetAddress<'_>,_:Option<()>)->Result<Plan,String>{DIFF.fetch_add(1,Ordering::SeqCst);Ok(Plan{diff:XlsxDiff})}
struct ArrayCreationPreview{snapshot:Arc<XlsxSnapshot>,creation:Option<Creation>,part_index:usize,vacancy:Vacancy,content:Option<FormulaContentCursor>,refused:bool}
impl ArrayCreationPreview{fn next_release_bytes(&self)->usize{0}
"""
end=r"""
}
fn main(){
 for pending_content in [false,true] {let mut p=ArrayCreationPreview{snapshot:Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(())}}]}),creation:Some(Creation{formula:"A1".into(),worksheet:Address{node_path:vec![0]}}),part_index:0,vacancy:Vacancy{closing:false,complete:true},content:pending_content.then_some(FormulaContentCursor),refused:false};
 p.begin_retirement();for _ in 0..10{assert!(p.advance(1).is_err());assert!(p.prepared_diff().is_err());}assert_eq!(SWEEP.load(Ordering::SeqCst),0);assert_eq!(DIFF.load(Ordering::SeqCst),0);
 }
 println!("live preview retirement guard prevents sweep and prepared diff");
}
"""
gen=p/'🗑️generated';gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='preview-close-',dir=gen) as temp:
 src=Path(temp)/'proof.rs';exe=Path(temp)/'proof';src.write_text(head+advance+begin+diff+end)
 subprocess.run(['rustc','--edition=2024','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
 subprocess.run([str(exe)],check=True,timeout=10)
