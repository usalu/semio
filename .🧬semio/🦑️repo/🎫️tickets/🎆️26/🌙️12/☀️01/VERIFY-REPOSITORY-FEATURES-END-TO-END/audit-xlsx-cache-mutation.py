"""🧪 Exercise actual source-bound cache mutation assembly and retained owners."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
ticket=Path(__file__).parent
__import__("os").environ["REFERENCE_HARNESS_EXTRACT_ONLY"]="1"
prior=runpy.run_path(str(ticket/"audit-xlsx-cell-revision.py"))
base=prior["prior"]["repo"]
names=next(base.rglob("🏷️qualified-names/🦀️.rs")).read_text();names=names[names.index("/// 🏷️ Incrementally splits"):]
source=next(base.rglob("🧮️reference-work/cache-mutation.rs")).read_text();source=source[source.index("/// 📦 Retains the exact"):]
fake=r"""
#[derive(Clone,Copy,Debug,PartialEq)]enum NumericValue{Number(f64),Boolean(bool),Empty}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum NumericScalarFailure{Excel(&'static str),Unresolved,Unsupported}
#[derive(Clone,Copy,Debug,PartialEq)]enum NumericEvaluationStatus{Progress,Value(NumericValue),Failure(NumericScalarFailure)}
#[derive(Debug,PartialEq)]enum XlsxCellValue{Number(f64),Boolean(bool),Error(String)}
type ArrayCacheRows=Option<Vec<XlsxCellValue>>;
struct XlsxCellAddress{part_path:String,node_path:Vec<usize>,namespace_uri:String,local_name:String,revision:String}
struct UpdateArrayFormula{address:XlsxCellAddress,formula:Option<String>,cache:ArrayCacheRows,restore:Option<()>}
enum XlsxMutation{UpdateArrayFormula(UpdateArrayFormula)}
"""
builder="mod cache_mutation {use super::*;use super::cell_revision::{CellRevisionInput,CellRevisionOutput};"+source+"}"
text=prior["text"].replace('#[path = "cell-control.rs"]\npub mod control;','')
text=text.replace("struct SingletonDestination{sheet_data:usize,row:Option<usize>,child:usize,coordinates:Coordinates,worksheet:usize,formula:(usize,usize)}","struct SingletonDestination{sheet_data:usize,row:Option<usize>,child:usize,coordinates:Coordinates,worksheet:usize,formula:(usize,usize),answer:NumericEvaluationStatus}")
text=text.replace("worksheet:std::ptr::from_ref(&preview.preview.worksheet) as usize,formula:proof.staged_formula_identity(7,[8;32],&owner,&cx(usize::MAX,0,0,false)).unwrap()};","worksheet:std::ptr::from_ref(&preview.preview.worksheet) as usize,formula:proof.staged_formula_identity(7,[8;32],&owner,&cx(usize::MAX,0,0,false)).unwrap(),answer:NumericEvaluationStatus::Value(NumericValue::Number(7.0))};")
text=text.replace("formula:(0,0)};","formula:(0,0),answer:NumericEvaluationStatus::Value(NumericValue::Number(7.0))};")
needle="fn run_case(mode:u8){";assert text.count(needle)==1;text=text.replace(needle,names+fake+builder+needle)
test=r"""
 {
  let mut address=Some(XlsxCellAddress{part_path:"xl/worksheets/sheet1.xml".into(),node_path:vec![1,0,1],namespace_uri:"http://schemas.openxmlformats.org/spreadsheetml/2006/main".into(),local_name:"c".into(),revision:"CELL_EXPECTED".into()});
  let mut cache=Some(Some(vec![XlsxCellValue::Number(7.0)]));let address_ptr=address.as_ref().unwrap().part_path.as_ptr();let rows_ptr=cache.as_ref().unwrap().as_ref().unwrap().as_ptr();let mut builder=None;let mut denied=cx(usize::MAX,0,0,false);denied.reject_post=true;
  assert!(cache_mutation::CacheMutationBuilder::receive(output.as_ref().unwrap(),&mut address,&mut cache,&mut builder,&mut denied).is_err());assert!(builder.is_some()&&address.is_none()&&cache.is_none());assert!(builder.as_mut().unwrap().advance(output.as_ref().unwrap(),&mut cx(usize::MAX,0,0,false)).is_err());
  assert!(cache_mutation::CacheMutationBuilder::close(&mut builder,&mut address,&mut cache,&mut cx(usize::MAX,0,0,true)).unwrap());assert_eq!(address.as_ref().unwrap().part_path.as_ptr(),address_ptr);assert_eq!(cache.as_ref().unwrap().as_ref().unwrap().as_ptr(),rows_ptr);
 }
 for fault in 0..8{
  let mut address=Some(XlsxCellAddress{part_path:if fault==1{"bad".into()}else{"xl/worksheets/sheet1.xml".into()},node_path:if fault==3{vec![1,0,2]}else{vec![1,0,1]},namespace_uri:if fault==2{"urn:wrong".into()}else{"http://schemas.openxmlformats.org/spreadsheetml/2006/main".into()},local_name:if fault==6{"wrong".into()}else{"c".into()},revision:if fault==4{"0000000000000000".into()}else{"CELL_EXPECTED".into()}});
  let mut cache=Some(Some(vec![XlsxCellValue::Number(if fault==5{8.0}else{7.0})]));let original_part=address.as_ref().unwrap().part_path.as_ptr();let original_rows=cache.as_ref().unwrap().as_ref().unwrap().as_ptr();let mut builder=None;
  let mut short=cx(0,0,0,false);assert!(!cache_mutation::CacheMutationBuilder::receive(output.as_ref().unwrap(),&mut address,&mut cache,&mut builder,&mut short).unwrap());assert!(address.is_some()&&cache.is_some());assert_eq!(short.work_charged,0);
  assert!(cache_mutation::CacheMutationBuilder::receive(output.as_ref().unwrap(),&mut address,&mut cache,&mut builder,&mut cx(usize::MAX,0,0,false)).unwrap());assert!(address.is_none()&&cache.is_none());
  let relocated=output.take();output=relocated;
  let mut refused=false;
  for _ in 0..10000{let b=builder.as_mut().unwrap();if b.complete(){break}let mut short=cx(0,0,0,false);assert!(!b.advance(output.as_ref().unwrap(),&mut short).unwrap());assert_eq!(short.work_charged,0);let mut one=cx(usize::MAX,0,0,false);match b.advance(output.as_ref().unwrap(),&mut one){Ok(_)=>assert_eq!(one.work_charged,1),Err(_)=>{refused=true;break}}}
  if fault==0||fault==7{assert!(!refused&&builder.as_ref().unwrap().complete());let mut mutation=None;if fault==7{let mut denied=cx(usize::MAX,0,0,false);denied.reject_post=true;assert!(builder.as_mut().unwrap().finish(output.as_ref().unwrap(),&mut mutation,&mut denied).is_err());assert!(mutation.is_some());assert!(!builder.as_ref().unwrap().complete())}else{assert!(builder.as_mut().unwrap().finish(output.as_ref().unwrap(),&mut mutation,&mut cx(usize::MAX,0,0,false)).unwrap())}let XlsxMutation::UpdateArrayFormula(mutation)=mutation.unwrap();if fault==0{assert!(!builder.as_ref().unwrap().complete());let mut duplicate=None;assert!(builder.as_mut().unwrap().finish(output.as_ref().unwrap(),&mut duplicate,&mut cx(usize::MAX,0,0,false)).is_err())}assert_eq!(mutation.address.part_path.as_ptr(),original_part);assert_eq!(mutation.cache.as_ref().unwrap().as_ptr(),original_rows);assert!(mutation.formula.is_none()&&mutation.restore.is_none());}
  else{assert!(refused,"fault {fault} not rejected");assert!(!builder.as_ref().unwrap().complete())}
  assert!(cache_mutation::CacheMutationBuilder::close(&mut builder,&mut address,&mut cache,&mut cx(usize::MAX,0,0,true)).unwrap());
  if fault!=0&&fault!=7{assert_eq!(address.as_ref().unwrap().part_path.as_ptr(),original_part);assert_eq!(cache.as_ref().unwrap().as_ref().unwrap().as_ptr(),original_rows)}
 }
""".replace("CELL_EXPECTED",prior["expected"])
needle="assert!(cell_revision::CellRevisionOutput::close(&mut output,&mut cx(usize::MAX,0,0,true)).unwrap());"
assert text.count(needle)==2
text=text.replace(needle,test+needle,1)
with tempfile.TemporaryDirectory(prefix="cache-mutation-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(text);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=20)
print("actual typed cache mutation: source-bound compare, six foreign fields and paid handback passed")
