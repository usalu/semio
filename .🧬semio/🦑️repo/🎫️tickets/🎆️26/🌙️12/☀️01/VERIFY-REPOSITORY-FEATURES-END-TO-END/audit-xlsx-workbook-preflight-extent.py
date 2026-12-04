"""🧪 Exercise actual bounded workbook preflight scan extent."""
from pathlib import Path
import subprocess,tempfile,shutil
ticket=Path(__file__).parent
source=next(Path("✏️s").rglob("🧳️workbook-commit/preflight.rs")).read_text()
a=source.index("    pub fn preflight_extent");b=source.index("\n    /// 📏 Quotes the one selected",a)
method=source[a:b].replace("pub fn","fn",1)
program=r'''
use std::marker::PhantomData;
#[derive(Clone,Copy,PartialEq,Eq)]enum WorkbookCommitStage{Workbook,Other}
#[derive(Debug)]struct ValueError;
struct RetirementDemand{copy_bytes:usize}
struct XmlDiff;
trait WorkbookPartStorage{}
trait SparseDiffSource{type Document;}
trait WorkbookPhysicalDiff{}
struct RetainedCloneRef<'a,T>{v:&'a T,p:PhantomData<T>}impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
struct Owner{stage:WorkbookCommitStage}
impl Owner{
 fn stage(&self)->WorkbookCommitStage{self.stage}
 fn quote<S:WorkbookPartStorage,D:SparseDiffSource<Document=XmlDiff>+WorkbookPhysicalDiff>(&self,_:RetainedCloneRef<S>,_:RetainedCloneRef<D>,n:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:10+n},n as u64+1))}
 METHOD
}
struct Snapshot;impl WorkbookPartStorage for Snapshot{}
struct Diff;impl SparseDiffSource for Diff{type Document=XmlDiff;}impl WorkbookPhysicalDiff for Diff{}
fn main(){let (s,d)=(Snapshot,Diff);let a=RetainedCloneRef{v:&s,p:PhantomData};let b=RetainedCloneRef{v:&d,p:PhantomData};let o=Owner{stage:WorkbookCommitStage::Workbook};
 for work in 0..100u64 {for body in 0..100usize {let extent=o.preflight_extent(a,b,body,work).unwrap();assert!(extent<=64);if extent>0{assert!(extent as u64+1<=work&&extent+10<=body)}if extent<64&&extent<body&&extent as u64+1<work{assert!(extent+1+10>body||extent as u64+2>work)} }}
 assert_eq!(o.preflight_extent(a,b,100,1).unwrap(),0);assert_eq!(o.preflight_extent(a,b,100,2).unwrap(),1);
}
'''.replace("METHOD",method)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(program)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
print("actual workbook preflight extent passed 10,000 body/Work boundaries")
