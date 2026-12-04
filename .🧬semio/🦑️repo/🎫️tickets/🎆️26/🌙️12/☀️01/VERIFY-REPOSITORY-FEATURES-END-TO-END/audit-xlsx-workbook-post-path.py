"""🧪 Exercise actual immutable Post identity and part-key proof."""
from pathlib import Path
import runpy,subprocess,tempfile,shutil
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-workbook-root-authority.py"))
h=base["h"].split("fn main(){",1)[0]
path=next(Path("✏️s").rglob("🧳️workbook-commit/post-path-proof.rs")).resolve()
h+='\n#[path="'+str(path)+'"] mod post_path_proof;\n'
h+=r'''
use post_path_proof::WorkbookPostPathProof as Q;
fn check(snapshot:&Snapshot,post:&Snapshot,expect:bool){
 let original=rf(snapshot,1);let postref=rf(post,3);
 let workbook=WorkbookPart{index:0,part:rf(&snapshot.part,1),root:rf(&snapshot.part.root,1),issuer:7};
 let mut owner=None;let b=Q::birth_demand().copy_bytes;
 assert!(Q::receive(original,postref,&workbook,&mut owner,&mut fx(2,7,b-1)).result.unwrap().is_none());
 Q::receive(original,postref,&workbook,&mut owner,&mut fx(2,7,b)).result.unwrap();
 for _ in 0..100 {let p=owner.as_mut().unwrap();let d=Q::advance_demand().copy_bytes;
  assert!(p.advance(original,postref,&workbook,&mut fx(2,8,d)).result.is_err());
  assert!(p.advance(original,postref,&workbook,&mut fx(1,7,d)).result.unwrap().is_none());
  p.advance(original,postref,&workbook,&mut fx(2,7,d)).result.unwrap();
  if let Some(result)=p.result(original,postref,&workbook,&fx(1,7,d)).unwrap(){assert_eq!(result,expect);break}
 }
 assert_eq!(owner.as_ref().unwrap().result(original,postref,&workbook,&fx(1,7,b)).unwrap(),Some(expect));
 if expect {
  let proof=owner.as_ref().unwrap();let(d,w)=Q::roots_quote::<Snapshot>().unwrap();
  assert!(proof.project_roots(original,postref,&workbook,&mut fx(w-1,7,d.copy_bytes)).result.unwrap().is_none());
  let (left,right,_)=proof.project_roots(original,postref,&workbook,&mut fx(w,7,d.copy_bytes)).result.unwrap().unwrap();
  assert!(std::ptr::eq(left.get(),&snapshot.part.root));assert!(std::ptr::eq(right.get(),&post.part.root));
  proof.with_quote_roots(original,postref,&workbook,|left,right|{assert!(std::ptr::eq(left.get(),&snapshot.part.root));assert!(std::ptr::eq(right.get(),&post.part.root));Ok(())}).unwrap();
 }

 let q=Q::close_demand().copy_bytes;assert!(Q::close(&mut owner,&mut fx(1,8,q)).result.is_err());Q::close(&mut owner,&mut fx(1,7,q)).result.unwrap();
}
fn main(){
 let snapshot=Snapshot{part:Part{path:"xl/book.xml".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![])])}};
 let equal=Snapshot{part:Part{path:"xl/book.xml".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![])])}};
 let wrong=Snapshot{part:Part{path:"xl/evil.xml".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![])])}};
 check(&snapshot,&equal,true);check(&snapshot,&wrong,false);
}
'''
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(h)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
print("actual Post identity and bounded part-key proof passed")
