# End-to-end preparation close with real owners and shaped native/source boundaries.
from pathlib import Path
import runpy,subprocess,tempfile,shutil
prior=runpy.run_path(str(Path(__file__).parent/"audit-xlsx-preparation.py"))
s=prior["s"];s=s[:s.index("fn main(){for missing")]
s+=r"""
fn main(){let mut published=0;for missing in [false,true] {for cutoff in 0..250 {
 let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:vec![]};let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:if missing{vec![]}else{vec![row]}};let snapshot=XlsxSnapshot{root:XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]}};let issued=RetainedCloneRef{value:&snapshot,id:7};
 let mutation=XlsxMutation::InsertCell(Insert{address:XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0],part_path:"xl/worksheets/sheet1.xml".into()}},value:XlsxCellValue::Number(12.5),node:None});let source=RetainedCloneRef{value:&mutation,id:8};
 let mut owner=None;let mut m=None;let mut e=effect(&mut m,true);ScalarNumericPreparation::receive(source,issued,&mut owner,&mut e).unwrap();let mut owner=owner.unwrap();let mut output=None;
 for _ in 0..cutoff {let(d,w)=owner.next_demand(source,issued,&output).unwrap();if w==0{break}let mut m=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},marker:&mut m,work:w};if matches!(owner.advance(source,issued,&mut output,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)){break}}
 if owner.published(&output){published+=1;let moved=output.take();assert!(moved.is_some());let mut m=None;let mut e=effect(&mut m,true);owner.begin_close(&mut e).unwrap();assert!(owner.close_demand(&moved,1).is_err());output=moved;}else{let mut m=None;let mut denied=effect(&mut m,false);owner.begin_close(&mut denied).unwrap();assert!(!owner.close_started());let mut m=None;let mut e=effect(&mut m,true);owner.begin_close(&mut e).unwrap();}assert!(owner.close_started());assert!(owner.inverse_vacancy().is_err());

 for _ in 0..600 {
  if owner.terminal_is_empty(){break}
  let(d,w)=owner.close_demand(&output,1).unwrap();
  let mut result=None;let mut m=None;let mut denied=effect(&mut m,false);owner.close_into(&mut output,None,1,&mut denied,retained_clone::OriginalEffectReply::borrow(&mut result).unwrap(),false).unwrap();
  assert_eq!(result.unwrap().unwrap().progress().copied_bytes,0);
  let mut result=None;let mut m=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},marker:&mut m,work:w};owner.close_into(&mut output,None,1,&mut e,retained_clone::OriginalEffectReply::borrow(&mut result).unwrap(),false).unwrap();
  let receipt=result.unwrap().unwrap().progress();assert!(receipt.copied_bytes<=d.copy_bytes&&receipt.released_bytes<=d.release_bytes&&receipt.retained_capacity_bytes<=d.capacity_bytes);
 }
 assert!(owner.terminal_is_empty());assert!(output.is_none());
}}assert!(published>0);println!("500 preparation close cuts passed exact/denied grants (Store, vacancy and native retirement shaped)");}
"""
with tempfile.TemporaryDirectory(prefix="preparation-close-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
