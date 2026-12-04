"""🧪 Exercise actual source-bound first-master discovery, including a later master."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-formula-cells.py"))
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
s=next(repo.rglob("🧮️reference-work/shared-master.rs")).read_text();s=s[s.index("/// 🚦 The first"):]
body=p["body"]
body=body.replace("mod formula_cell{", "mod shared_master{use super::*;use super::formula_cell::{FormulaCellKind,FormulaCellWork,FormulaScan};use super::worksheet_cells::*;"+s+"}\nmod formula_cell{",1)
a='e("c",&[("r","B2")],vec![e("f",&[("t","shared"),("si","4"),("ref","B2:C2")],vec![XmlNode::Text{text:"A2+1".into()}])])'
b='e("c",&[("r","C2")],vec![e("f",&[("t","shared"),("si","4")],vec![]),e("v",&[],vec![XmlNode::Text{text:"A2+1".into()}])])'
assert a in body and b in body
body=body.replace(a,'e("c",&[("r","B2")],vec![e("f",&[("t","shared"),("si","4")],vec![]),e("v",&[],vec![XmlNode::Text{text:"42".into()}])])').replace(b,'e("c",&[("r","C2")],vec![e("f",&[("t","shared"),("si","5"),("ref","B2:C2")],vec![XmlNode::Text{text:"A2+1".into()}])])')
old='e("c",&[("r","D2")],vec![e("f",&[],vec![XmlNode::Text{text:"B2+1".into()}]),e("v",&[],vec![XmlNode::Text{text:"99".into()}])])'
assert old in body
body=body.replace(old,'e("c",&[("r","D2")],vec![e("f",&[("t","shared"),("si","4")],vec![XmlNode::Text{text:"B2+1".into()}]),e("v",&[],vec![XmlNode::Text{text:"99".into()}])])')
body=body.replace('1=>formula_cell::FormulaCellKind::SharedMaster,2=>formula_cell::FormulaCellKind::SharedFollower','1=>formula_cell::FormulaCellKind::SharedFollower,2=>formula_cell::FormulaCellKind::SharedMaster')
body=body.replace('3=>formula_cell::FormulaCellKind::Ordinary','3=>formula_cell::FormulaCellKind::SharedMaster')
needle='assert!(formula_cell::FormulaCellWork::close(&mut formula,&mut turn(usize::MAX,true)).unwrap());'
check=r"""if k==formula_cell::FormulaCellKind::SharedFollower{let mut master=None;assert!(!shared_master::SharedMasterWork::receive(formula.as_ref().unwrap(),&mut master,&mut turn(0,false)).unwrap());assert!(shared_master::SharedMasterWork::receive(formula.as_ref().unwrap(),&mut master,&mut turn(usize::MAX,false)).unwrap());assert_eq!(master.as_mut().unwrap().advance(&mut turn(0,false)).unwrap(),shared_master::SharedMasterStep::Waiting);let mut found=false;for _ in 0..100000{let mut t=turn(usize::MAX,false);match master.as_mut().unwrap().advance(&mut t).unwrap(){shared_master::SharedMasterStep::Ready=>{found=true;break},shared_master::SharedMasterStep::Progress=>assert_eq!(t.work,1),x=>panic!("unexpected {x:?}")}}assert!(found);let pos=master.as_ref().unwrap().master(&turn(usize::MAX,false)).unwrap().unwrap();assert_eq!((pos.row,pos.col),(2,3));assert!(shared_master::SharedMasterWork::close(&mut master,&mut turn(usize::MAX,true)).unwrap());}"""
assert needle in body
body=body.replace(needle,check+needle)
with tempfile.TemporaryDirectory(prefix="shared-master-",dir=T/"🗑️generated") as d:
 d=Path(d);source=d/"law.rs";exe=d/"law";source.write_text(body);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
 orphan=body.replace('e("c",&[("r","D2")],vec![e("f",&[("t","shared"),("si","4")]', 'e("c",&[("r","D2")],vec![e("f",&[("t","shared"),("si","6")]')
 orphan=orphan.replace('shared_master::SharedMasterStep::Ready=>{found=true;break}', 'shared_master::SharedMasterStep::Missing=>{found=true;break}')
 orphan=orphan.replace('let pos=master.as_ref().unwrap().master(&turn(usize::MAX,false)).unwrap().unwrap();assert_eq!((pos.row,pos.col),(2,3));','assert!(master.as_ref().unwrap().master(&turn(usize::MAX,false)).unwrap().is_none());')
 assert orphan!=body
 source.write_text(orphan);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
