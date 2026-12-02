"""🧪 Run real wrapper bodies with deterministic budgeted children and neutral cases."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
root = next(repo.glob("✏️s/**/📕️xlsx/**/💡️inferences/🧭️cell-address/🧮️array-groups"))
cases = json.loads((ticket / "xlsx-array-one-unit-cases.json").read_text())

def item(text, marker):
    start = text.index(marker)
    brace = text.index("{", start)
    depth = 1
    end = brace + 1
    while depth:
        if text[end] == "{": depth += 1
        if text[end] == "}": depth -= 1
        end += 1
    return text[start:end]

stubs = r'''
const OVERLAP:&str = "overlapping array formula ranges";
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArrayGroupStatus { Progress, NeedBudget(usize), NeedStorage(OverlapStorage), Complete }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OverlapStorage;
#[derive(Clone, Copy, Default)]
struct WorksheetInsertionProbe;
impl WorksheetInsertionProbe { fn record(&mut self,_:usize,_:u32,_:bool,_:u32) {} }
type Rectangle = (u32,u32,u32,u32);
fn rectangle_intersects(a:Rectangle,b:Rectangle)->bool { a.0<=b.2 && b.0<=a.2 && a.1<=b.3 && b.1<=a.3 }
#[derive(Default)]
struct XmlNode { kind:u8 }
#[derive(Clone, Copy)]
struct WorksheetCellPosition { path:[usize;3], row:u32, col:u32, explicit:bool }
enum WorksheetCellStatus { Progress, Row { index:usize,row:u32,explicit:bool }, Cell(WorksheetCellPosition), Complete }
#[derive(Default)]
struct WorksheetCellCursor { step:u8 }
impl WorksheetCellCursor {
 fn advance(&mut self,_:&XmlNode,grant:usize)->Result<(usize,WorksheetCellStatus),String>{
  assert!(grant>0); let result=match self.step {0=>WorksheetCellStatus::Row{index:0,row:1,explicit:true},1=>WorksheetCellStatus::Cell(WorksheetCellPosition{path:[0,0,0],row:1,col:0,explicit:true}),_=>WorksheetCellStatus::Complete}; self.step+=1; Ok((1,result))
 }
 fn namespace<'a>(&self,_:&'a XmlNode)->Option<&'a str>{Some("ns")}
}
enum FormulaStatus { Progress, Complete, Candidate((u32,u32,u32,u32)) }
#[derive(Default)]
struct FormulaChildCursor { done:bool }
impl FormulaChildCursor {
 fn advance(&mut self,n:[&XmlNode;4],_:&str,grant:usize)->Result<(usize,FormulaStatus),String>{
  assert!(grant>0); let result=if self.done { FormulaStatus::Complete } else { self.done=true; match n[3].kind {2=>FormulaStatus::Candidate((1,0,2,1)),4=>FormulaStatus::Candidate((2,0,3,1)),_=>FormulaStatus::Complete} }; Ok((1,result))
 }
}
fn cell_ancestors(root:&XmlNode,_:[usize;3])->Result<[&XmlNode;4],String>{Ok([root;4])}
struct ArrayFormulaGroup { anchor_path:Vec<usize>,first_row:u32,first_col:u32,last_row:u32,last_col:u32 }
enum OverlapStatus { Pending, Overlapping, Clear }
#[derive(Default)]
struct ArrayOverlapSweep;
impl ArrayOverlapSweep {
 fn advance(&mut self,grant:usize)->(usize,OverlapStatus){assert!(grant>0);(1,OverlapStatus::Clear)}
 fn next_storage(&self)->Option<OverlapStorage>{None}
 fn record(&mut self,_:[u32;4])->Option<bool>{Some(true)}
}
#[derive(Default)]
struct MergeOverlapCursor { overlaps:bool }
impl MergeOverlapCursor {
 fn advance(&mut self,root:&XmlNode,_:Rectangle,grant:usize)->Result<(usize,bool),String>{assert!(grant>0);self.overlaps=root.kind==3;Ok((1,true))}
 fn overlaps(&self)->bool{self.overlaps}
}
'''
def build(group, vacancy):
    gstruct = item(group, "pub struct ArrayGroupCursor")
    vstruct = item(group, "struct ArrayVacancy")
    vcursor = item(vacancy, "pub struct ArrayCreationVacancyCursor")
    gadvance = item(group, "pub fn advance(&mut self, root: &XmlNode, maximum_work:")
    vnew = item(vacancy, "pub fn new(target: Rectangle)")
    vadvance = item(vacancy, "pub fn advance(&mut self, root: &XmlNode, grant:")
    rows = ",\n".join(f'({json.dumps(x["id"])}, {x["kind"]}, ({",".join(map(str,x["target"]))}), {json.dumps(x["expected"])})' for x in cases)
    law = r'''
fn run(kind:u8,target:Rectangle,budget:usize)->(String,usize) {
 let root=XmlNode{kind}; let mut c=ArrayCreationVacancyCursor::new(target);let mut total=0;
 for _ in 0..100 {
  let (work,status)=match c.advance(&root,budget){Ok(v)=>v,Err(e)=>return(e,total)};
  assert!(work<=budget);
  if status==ArrayGroupStatus::Complete {return("ok".into(),total+work)}
  if budget==1 && work==0 {panic!("one-unit starvation: {status:?}")}
  total+=work;
 }
 panic!("did not finish")
}
fn main(){
 for &(id,kind,target,expected) in &[CASES] {
  let baseline=run(kind,target,64);
  assert_eq!(baseline.0,expected,"{id}");
  let one=run(kind,target,1);
  assert_eq!(one.0,baseline.0,"{id}: outcome drift");
  if expected=="ok" { assert_eq!(one.1,baseline.1,"{id}: total work drift"); }
  let mut c=ArrayCreationVacancyCursor::new(target);
  let root=XmlNode{kind:0};
  assert_eq!(c.advance(&root,0).unwrap().0,0);
  assert_eq!(c.advance(&root,1).unwrap().0,1);
  assert_eq!(c.advance(&root,0).unwrap().0,0);
  assert_eq!(c.advance(&root,1).unwrap().0,1);
 }
}
'''.replace("CASES", rows)
    return "\n".join((stubs,"#[derive(Default)]",gstruct,"#[derive(Default)]",vstruct,vcursor,"impl ArrayGroupCursor {",gadvance,"}", "impl ArrayCreationVacancyCursor {",vnew,vadvance,"}",law))

gen=ticket/"🗑️generated"
gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="array-one-unit-",dir=gen) as work:
    work=Path(work)
    staged=work/"staged"
    subprocess.run([sys.executable,str(ticket/"stage-xlsx-array-one-unit.py"),str(staged)],check=True)
    for name,g,v in (("red",(root/"🦀️.rs").read_text(),(root/"🕳️vacancy/🦀️.rs").read_text()),("green",(staged/"array-groups.rs").read_text(),(staged/"vacancy.rs").read_text())):
        src=work/(name+".rs")
        binary=work/(name+(".exe" if sys.platform=="win32" else ""))
        src.write_text(build(g,v))
        subprocess.run(["rustc","--edition=2024","-Awarnings",str(src),"-o",str(binary)],check=True,timeout=60)
        result=subprocess.run([str(binary)],capture_output=True,text=True,timeout=10)
        if name=="red":
            assert result.returncode!=0 and "one-unit starvation" in result.stderr, result.stderr
        else:
            assert result.returncode==0, result.stderr
    for name in ("array-groups.rs","vacancy.rs"):
        subprocess.run(["rustc","--edition=2024","-Zunpretty=ast-tree",str(staged/name)],env={**__import__("os").environ,"RUSTC_BOOTSTRAP":"1"},stdout=subprocess.DEVNULL,check=True,timeout=60)
print("red starvation reproduced; staged one-unit outcome and total-work parity passed")
