# Actual overall preparation handback with shaped Store/vacancy and native effects.
from pathlib import Path
import runpy,subprocess,tempfile,shutil
prior=runpy.run_path(str(Path(__file__).parent/"audit-xlsx-preparation.py"))
s=prior["s"];i=s.index("fn main(){\n let row=") if "fn main(){\n let row=" in s else s.index("fn main(){for missing")
s=s[:i]
s+=r"""
fn drain_stage(mut stage:ScalarNumericStageReturn){for _ in 0..100{if stage.close_non_node_demand().unwrap().is_none(){break}let mut m=None;let mut e=effect(&mut m,true);stage.close_non_node(&mut e).unwrap();}assert!(stage.close_non_node_demand().unwrap().is_none());drop(stage.node.take());}
fn drain_decision(mut d:ScalarNumericDecisionReturn){let mut stage=None;let mut m=None;let mut e=effect(&mut m,true);d.stage.take_state(&mut stage,&mut e).unwrap();drain_stage(stage.unwrap());drop(d.inputs.node.take());if let Some(row)=d.row.as_mut(){if let Some(input)=row.input.as_mut(){for _ in 0..100{let mut m=None;let mut e=effect(&mut m,true);if matches!(input.close(&mut e).unwrap(),RetainedCloneStep::Complete(_)){break}}}drop(row.row.take());}for _ in 0..20{if d.close_non_node_demand().unwrap().is_none(){break}let mut m=None;let mut e=effect(&mut m,true);d.close_non_node(&mut e).unwrap();}assert!(d.close_non_node_demand().unwrap().is_none());}
fn main(){for missing in [false,true]{for cutoff in 0..240 {
 let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:vec![]};let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:if missing{vec![]}else{vec![row]}};let snapshot=XlsxSnapshot{root:XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]}};let issued=RetainedCloneRef{value:&snapshot,id:7};
 let mutation=XlsxMutation::InsertCell(Insert{address:XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0],part_path:"xl/worksheets/sheet1.xml".into()}},value:XlsxCellValue::Number(12.5),node:None});let source=RetainedCloneRef{value:&mutation,id:8};
 let mut owner=None;let mut m=None;let mut e=effect(&mut m,true);ScalarNumericPreparation::receive(source,issued,&mut owner,&mut e).unwrap();let mut owner=owner.unwrap();let mut output=None;
 for _ in 0..cutoff{let(d,w)=owner.next_demand(source,issued,&output).unwrap();if w==0{break}let mut m=None;let mut e=RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes},marker:&mut m,work:w};if matches!(owner.advance(source,issued,&mut output,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)){break}}
 let mut custody=None;let mut m=None;let mut denied=effect(&mut m,false);owner.take_custody(&mut custody,&mut denied).unwrap();assert!(custody.is_none());let mut m=None;let mut e=effect(&mut m,true);owner.take_custody(&mut custody,&mut e).unwrap();let mut state=custody.unwrap();
 if let Some(mut decision)=state.decision.take(){let mut returned=None;let mut m=None;let mut e=effect(&mut m,true);decision.take_state(&mut returned,&mut e).unwrap();drain_decision(returned.unwrap());}
 if let Some(mut stage)=state.stage.take(){let mut returned=None;let mut m=None;let mut e=effect(&mut m,true);stage.take_state(&mut returned,&mut e).unwrap();drain_stage(returned.unwrap());}
 drop(state);drop(output);
}}println!("480 preparation cuts retained custody across denied handback (Store and vacancy shaped)");}
"""
with tempfile.TemporaryDirectory(prefix="preparation-cancel-",dir=Path(__file__).parent/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
