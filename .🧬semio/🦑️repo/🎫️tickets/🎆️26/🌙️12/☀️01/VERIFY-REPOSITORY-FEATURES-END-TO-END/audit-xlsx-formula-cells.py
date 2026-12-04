"""🧪 Exercise actual source-bound formula shape classification with shaped source effects."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-sheet-cells.py"))
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
s=next(repo.rglob("🧮️reference-work/formula-cell.rs")).read_text();s=s[s.index("/// 🏷️ Physical"):]
body=p["body"]
body=body.replace("enum XmlNode { Element { name:String, attrs:Vec<XmlAttr>, children:Vec<XmlNode> }, Text }","enum XmlNode { Element { name:String, attrs:Vec<XmlAttr>, children:Vec<XmlNode> }, Text {text:String}, CData {text:String} }")
body=body.replace('XmlNode::Text{}','XmlNode::Text{text:"A2+1".into()}')
old='e("c",&[("r","C2")],vec![e("f",&[("t","shared"),("si","4")],vec![]),e("v",&[],vec![XmlNode::Text{text:"A2+1".into()}])])'
extra=old+',e("c",&[("r","D2")],vec![e("f",&[],vec![XmlNode::Text{text:"B2+1".into()}]),e("v",&[],vec![XmlNode::Text{text:"99".into()}])]),e("c",&[("r","E2")],vec![e("x:f",&[("xmlns:x","urn:foreign")],vec![XmlNode::Text{text:"ignored".into()}]),e("v",&[],vec![XmlNode::Text{text:"3".into()}])]),e("c",&[("r","F2")],vec![e("f",&[("t","shared")],vec![])])'
assert old in body
body=body.replace(old,extra)
old='(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,2)]'
assert old in body
body=body.replace(old,'(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,2),(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,3),(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,4),(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,5)]')
body=body.replace("mod sheet_cells{", "mod formula_cell{use super::*;use super::sheet_cells::SheetCellWork;use super::worksheet_cells::*;"+s+"}\nmod sheet_cells{",1)
needle='observed.push((v.sheet_index,v.sheet_name.to_owned(),v.part_index,v.part_path.to_vec(),v.position.row,v.position.col));'
check=r"""let mut formula=None;assert!(!formula_cell::FormulaCellWork::receive(w,&mut formula,&mut turn(0,false)).unwrap());assert!(formula_cell::FormulaCellWork::receive(w,&mut formula,&mut turn(usize::MAX,false)).unwrap());assert_eq!(formula.as_mut().unwrap().advance(&mut turn(0,false)).unwrap(),formula_cell::FormulaCellStep::Waiting);let mut done=false;for _ in 0..10000{let mut t=turn(usize::MAX,false);match formula.as_mut().unwrap().advance(&mut t).unwrap(){formula_cell::FormulaCellStep::Ready=>{done=true;break},formula_cell::FormulaCellStep::Progress=>assert_eq!(t.work,1),x=>panic!("unexpected {x:?}")}}assert!(done);let k=formula.as_ref().unwrap().kind(&turn(usize::MAX,false)).unwrap().unwrap();assert_eq!(k,match v.position.col{0=>formula_cell::FormulaCellKind::Array,1=>formula_cell::FormulaCellKind::SharedMaster,2=>formula_cell::FormulaCellKind::SharedFollower,3=>formula_cell::FormulaCellKind::Ordinary,4=>formula_cell::FormulaCellKind::Scalar,5=>formula_cell::FormulaCellKind::SharedUnindexed,_=>panic!()});assert!(formula_cell::FormulaCellWork::close(&mut formula,&mut turn(usize::MAX,true)).unwrap());"""
assert needle in body
body=body.replace(needle,check+needle)
with tempfile.TemporaryDirectory(prefix="formula-cells-",dir=T/"🗑️generated") as d:
 d=Path(d);source=d/"law.rs";exe=d/"law";source.write_text(body);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)

from io import BytesIO
from zipfile import ZipFile
from openpyxl import Workbook, load_workbook
w=Workbook();sheet=w.active;sheet['A2']=3;sheet['B2']='=A2+1';sheet['C2']='=B2+1';sheet['D2']='=B2+1';sheet['E2']=3
original=BytesIO();w.save(original);altered=BytesIO()
with ZipFile(original) as src, ZipFile(altered,'w') as dst:
 for name in src.namelist():
  data=src.read(name)
  if name=='xl/worksheets/sheet1.xml':
   data=data.replace(b'<f>A2+1</f>',b'<f t="shared" si="4" ref="B2:C2">A2+1</f>')
   data=data.replace(b'<c r="C2"><f>B2+1</f><v></v></c>',b'<c r="C2"><f t="shared" si="4"/><v>42</v></c>')
  dst.writestr(name,data)
sheet=load_workbook(altered,data_only=False).active
assert [sheet[c].data_type for c in ('A2','B2','C2','D2','E2')]==['n','f','f','f','n']
assert sheet['B2'].value=='=A2+1' and sheet['C2'].value=='=B2+1'
