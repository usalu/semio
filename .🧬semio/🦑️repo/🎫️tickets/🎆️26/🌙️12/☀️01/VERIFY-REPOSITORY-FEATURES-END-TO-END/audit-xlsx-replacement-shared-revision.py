"""🧪 Exercise actual replacement revision with shaped shared-string cursors and independent XML hash."""
from pathlib import Path
from xml.dom import minidom
import subprocess, tempfile

ticket = Path(__file__).parent
fixture = ticket / "audit-xlsx-paid-replacement-revision.py"
source = fixture.read_text()
env = {"__file__": str(fixture), "__name__": "replacement_fixture"}
exec(compile(source.split("checks = r", 1)[0], str(fixture), "exec"), env)
checks = source.split("checks = r'''",1)[1].split("'''\ncases =",1)[0]
support = env["support"].replace("extern crate self as semio_framework_value;", "extern crate self as semio_framework_value;\nextern crate self as semio_s_artifact_stdio_xlsx_base_inferences;")
support = support.replace("pub mod schema { pub mod vocabulary", "pub mod schema { pub mod snapshot {pub use crate::XlsxSnapshot;} pub mod inferences {pub mod cell_address {pub use crate::shaped::*;}} pub mod vocabulary")
support = support.replace("RevisionTreeStatus,XmlNode};", "RevisionTreeStatus,XmlNode,XmlRevisionView};")
support += r'''
pub struct XlsxSnapshot;
mod shaped {
 use super::*;
 #[derive(Default)] pub struct RevisionSharedStringIndexCursor;
 pub enum RevisionSharedStringIndexStatus { Progress, NeedAncestors(usize), Complete(Option<usize>) }
 impl RevisionSharedStringIndexCursor {pub fn advance_in<V:XmlRevisionView>(&mut self,view:&V,_:&[usize],nodes:&mut[Option<V::Node>],_:usize)->Result<(usize,RevisionSharedStringIndexStatus),&'static str>{let node=nodes[3].unwrap();let shared=matches!(view.header(node).0,XmlNode::Element{attrs,..} if attrs.iter().any(|a|a.name=="t"&&a.value=="s"));Ok((1,RevisionSharedStringIndexStatus::Complete(shared.then_some(0))))}}
 #[derive(Default)] pub struct RevisionSharedStringEntryCursor;
 pub enum RevisionSharedStringEntryStatus {Progress,NeedPathBytes(usize),NeedFrames(usize),NeedBudget(usize),Complete}
 pub struct RevisionSharedStringEntryStorage<'a>{pub path:&'a mut[u8],pub frames:&'a mut[RevisionTreeFrame]}
 impl RevisionSharedStringEntryCursor{pub fn advance(&mut self,_:&XlsxSnapshot,workbook:&[u8],index:usize,hash:&mut RevisionHashStream,storage:RevisionSharedStringEntryStorage<'_>,work:usize)->Result<(usize,RevisionSharedStringEntryStatus),&'static str>{assert_eq!((workbook,index),(&b"xl/workbook.xml"[..],0));let suffix=b"shaped shared string suffix";if storage.path.len()<12{return Ok((0,RevisionSharedStringEntryStatus::NeedPathBytes(12)))}if work<suffix.len(){return Ok((0,RevisionSharedStringEntryStatus::NeedBudget(suffix.len())))}Ok((hash.advance(suffix,work),RevisionSharedStringEntryStatus::Complete))}}
 pub mod worksheet_identity{use super::*;#[derive(Default)]pub struct WorksheetIdentityCursor;pub enum WorksheetIdentityStatus{Progress,NeedBudget(usize),NeedWorkbookBytes(usize),Complete}impl WorksheetIdentityCursor{pub fn advance_workbook_path(&mut self,_:&XlsxSnapshot,path:&mut[u8],work:usize)->Result<(usize,WorksheetIdentityStatus),&'static str>{let name=b"xl/workbook.xml";if path.len()<name.len(){return Ok((0,WorksheetIdentityStatus::NeedWorkbookBytes(name.len())))}if work<name.len(){return Ok((0,WorksheetIdentityStatus::NeedBudget(name.len())))}path[..name.len()].copy_from_slice(name);Ok((name.len(),WorksheetIdentityStatus::Complete))}pub fn workbook_path<'a>(&self,path:&'a[u8])->Option<&'a[u8]>{path.get(..15)}}}
}
'''
checks=checks.replace("ReplacementRevisionStep};", "ReplacementRevisionStep,ReplacementRevisionScratch};")
checks=checks.replace("let source=ReplacementCellSources", "let snapshot_value=XlsxSnapshot;let snapshot=Ref{value:&snapshot_value,id:11};let source=ReplacementCellSources")
checks=checks.replace("source,Default::default(),", "source,").replace("wrong_path,Default::default(),", "wrong_path,")
checks=checks.replace("ReplacementCellRevision::receive(source,", "ReplacementCellRevision::receive(snapshot,source,").replace("ReplacementCellRevision::receive(wrong_path,", "ReplacementCellRevision::receive(snapshot,wrong_path,")
checks=checks.replace("owner.token(wrong,", "owner.token(snapshot,wrong,").replace("owner.token(source,", "owner.token(snapshot,source,")
checks=checks.replace("let (hash,mark)=owner.token(snapshot,source,", "let foreign_snapshot=Ref{value:&snapshot_value,id:99};assert!(owner.token(foreign_snapshot,source,&mut issued(&mut used,tok,4,5)).result.is_err());let (hash,mark)=owner.token(snapshot,source,")
checks=checks.replace("let mut frames=Vec::new();", "let mut frames=Vec::new();let mut workbook=Vec::new();let mut shared=Vec::new();")
checks=checks.replace(".advance(source,&mut frames,units,", ".advance(snapshot,source,ReplacementRevisionScratch{frames:&mut frames,workbook_path:&mut workbook,shared_string_path:&mut shared},units,").replace(".advance(wrong,&mut frames,units,", ".advance(snapshot,wrong,ReplacementRevisionScratch{frames:&mut frames,workbook_path:&mut workbook,shared_string_path:&mut shared},units,")
checks=checks.replace("ReplacementRevisionStep::NeedBudget(p,n)=>", "ReplacementRevisionStep::NeedWorkbookPath(p,n)=>{assert!(p.copied_bytes<=grant.copy_bytes);workbook.resize(n,0);},ReplacementRevisionStep::NeedSharedStringPath(p,n)=>{assert!(p.copied_bytes<=grant.copy_bytes);shared.resize(n,0);},ReplacementRevisionStep::NeedBudget(p,n)=>")
cases = [('<worksheet><sheetData><row><c r="A1"><v>1</v></c></row></sheetData></worksheet>','<worksheet><sheetData><row><c r="A1" t="s"><v>0</v></c></row></sheetData></worksheet>',True),('<worksheet><sheetData><row><c r="A1"><v>1</v></c></row></sheetData></worksheet>','<worksheet><sheetData><row><c r="A1"><v>2</v></c></row></sheetData></worksheet>',False)]
tests=[]
for before,after,shared in cases:
 before=minidom.parseString(before).documentElement;after=minidom.parseString(after).documentElement
 digest=int(env["revision"](after,[0,0,0]),16)
 if shared:
  for byte in b"shaped shared string suffix":digest=((digest^byte)*0x100000001b3)&((1<<64)-1)
 tests.append(f'check({env["encode"](before)},{env["encode"](after)},[0,0,0],0x{digest:016x});')
prior=env["prior"]
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as directory:
 p=Path(directory)/"law.rs"
 p.write_text(prior["support"]+prior["revision"]+env["address"]+prior["includes"]+"use removal::*;use insertion::*;\n"+support+f'#[path="{env["adapter"].resolve()}"] mod probe;\n'+checks+"fn main(){"+"".join(tests)+"}")
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([str(p.with_suffix(""))],check=True,timeout=30)
print("Actual replacement revision with shaped shared-string cursors matches independent XML and suffix hash across cancellation cuts")
