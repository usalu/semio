"""🧪 Exercise actual staged content-type text proof and paid handback."""
from pathlib import Path
import runpy,shutil,subprocess,tempfile
T=Path(__file__).parent
s=runpy.run_path(str(T/"audit-xlsx-retained-content-type-source.py"))["s"].split("\n#[path=",1)[0]
source=next(Path("✏️s").rglob("content-type-text.rs")).resolve()
s+='\n#[path="'+str(source)+'"] mod actual;\n'
s+=r'''
use actual::ContentTypeStagedText as Owner;
fn effect(bytes:usize,units:u64,issuer:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{bytes,units,work:0,issuer,_p:std::marker::PhantomData}}
fn main(){
 let original="application/x-ä".to_string();let source=RetainedCloneRef{value:&original,id:(1,2,3,4)};let q=Owner::custody_demand();let mut staged=Some(original.clone());let mut owner=None;
 Owner::receive(source,&mut staged,&mut owner,&mut effect(q.copy_bytes,0,9)).unwrap();assert!(staged.is_some()&&owner.is_none());
 Owner::receive(source,&mut staged,&mut owner,&mut effect(q.copy_bytes,1,9)).unwrap();assert!(staged.is_none());let d=Owner::next_demand();let o=owner.as_mut().unwrap();
 assert!(o.advance(source,&mut effect(d.copy_bytes,1,10)).is_err());let other=RetainedCloneRef{value:&original,id:(7,2,3,4)};assert!(o.advance(other,&mut effect(d.copy_bytes,1,9)).is_err());o.advance(source,&mut effect(0,1,9)).unwrap();assert!(!o.is_ready());
 for _ in 0..original.len()+1{o.advance(source,&mut effect(d.copy_bytes,1,9)).unwrap();}assert!(o.is_ready());let mut result=None;Owner::handback(&mut owner,source,&mut result,false,&mut effect(q.copy_bytes,0,9)).unwrap();assert!(result.is_none());Owner::handback(&mut owner,source,&mut result,false,&mut effect(q.copy_bytes,1,9)).unwrap();assert_eq!(result.unwrap(),original);
 let mut staged=Some("wrong".to_string());Owner::receive(source,&mut staged,&mut owner,&mut effect(q.copy_bytes,1,9)).unwrap();assert!(owner.as_mut().unwrap().advance(source,&mut effect(d.copy_bytes,1,9)).is_err());let mut returned=None;Owner::handback(&mut owner,source,&mut returned,true,&mut effect(q.copy_bytes,1,9)).unwrap();assert_eq!(returned.unwrap(),"wrong");
}
'''
with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:
 src=Path(d)/"law.rs";exe=Path(d)/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True);subprocess.run([str(exe)],check=True)
print("actual staged text proof preserves denied, foreign and cancelled custody")
