"""🧪 Exercise actual source-bound physical cell frontier with shaped Store and pages."""
from pathlib import Path
import runpy, subprocess, shutil, tempfile
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-workbook-inventory.py"))
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
s=next(repo.rglob("🧮️reference-work/sheet-cells.rs")).read_text()
s=s[s.index("/// 🚦 A cell"):]
fixture=p["fixture"]
fixture=fixture.replace('fn main(){','mod sheet_cells{use super::*;use super::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};use super::sheet_target::WorksheetTarget;use super::workbook_inventory::WorkbookInventoryContinuation;'+s+'}\nfn main(){',1)
fixture=fixture.replace('worksheet("2","A2",vec![second_formula])','e("worksheet",&[("xmlns",ns)],vec![e("sheetData",&[],vec![e("row",&[("r","2")],vec![e("c",&[("r","A2")],vec![second_formula]),e("c",&[("r","B2")],vec![e("f",&[("t","shared"),("si","4"),("ref","B2:C2")],vec![XmlNode::Text{}])]),e("c",&[("r","C2")],vec![e("f",&[("t","shared"),("si","4")],vec![]),e("v",&[],vec![XmlNode::Text{}])])])])])')
point='proof.read.stale.set(true);for _ in 0..100{if outer.is_none()'
check=r"""
 let mut path2=[0u8;100];let mut wb2=None;assert!(WorkbookSource::receive(&proof,&owner,7,[8;32],&mut path2,&mut wb2,&mut turn(usize::MAX,false)).unwrap());
 for _ in 0..10000{if wb2.as_mut().unwrap().advance(&mut turn(usize::MAX,false)).unwrap()==workbook_source::WorkbookSourceStep::Entry{break}}assert!(wb2.as_mut().unwrap().acknowledge(&mut turn(usize::MAX,false)).unwrap());
 for _ in 0..10000{if wb2.as_mut().unwrap().advance(&mut turn(usize::MAX,false)).unwrap()==workbook_source::WorkbookSourceStep::Entry{break}}
 let mut target_path=[0u8;100];let mut target=None;assert!(WorksheetTarget::receive(wb2.as_ref().unwrap(),&mut target_path,&mut target,&mut turn(usize::MAX,false)).unwrap());
 for _ in 0..20000{if target.as_mut().unwrap().advance(&mut turn(usize::MAX,false)).unwrap()==sheet::WorksheetTargetStep::Ready{break}}
 {let mut worker=None;assert!(!sheet_cells::SheetCellWork::receive(outer.as_ref().unwrap(),target.as_ref().unwrap(),&mut worker,&mut turn(0,false)).unwrap());assert!(sheet_cells::SheetCellWork::receive(outer.as_ref().unwrap(),target.as_ref().unwrap(),&mut worker,&mut turn(usize::MAX,false)).unwrap());let mut observed=Vec::new();
 for _ in 0..50000{let w=worker.as_mut().unwrap();let mut turn1=turn(usize::MAX,false);match w.advance(&mut turn1).unwrap(){sheet_cells::SheetCellStep::Ready=>{let v=w.cell(&turn(usize::MAX,false)).unwrap().unwrap();observed.push((v.sheet_index,v.sheet_name.to_owned(),v.part_index,v.part_path.to_vec(),v.position.row,v.position.col));assert_eq!(w.advance(&mut turn(0,false)).unwrap(),sheet_cells::SheetCellStep::Ready);assert!(!w.acknowledge(&mut turn(0,false)).unwrap());assert!(w.acknowledge(&mut turn(usize::MAX,false)).unwrap())},sheet_cells::SheetCellStep::Complete=>break,sheet_cells::SheetCellStep::Progress=>assert_eq!(turn1.work,1),x=>panic!("unexpected {x:?}")}}
 assert_eq!(observed,vec![(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,0),(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,1),(1,"Second".into(),0,b"xl/worksheets/sheet2.xml".to_vec(),2,2)]);assert!(sheet_cells::SheetCellWork::close(&mut worker,&mut turn(usize::MAX,true)).unwrap());}
 assert!(WorksheetTarget::close(&mut target,&mut turn(usize::MAX,true)).unwrap());assert!(WorkbookSource::close(&mut wb2,&mut turn(usize::MAX,true)).unwrap());
 """
assert point in fixture
fixture=fixture.replace(point,check+point)
body=p["body"].replace(p["fixture"],fixture)
with tempfile.TemporaryDirectory(prefix="sheet-cells-",dir=T/"🗑️generated") as d:
 d=Path(d);source=d/"law.rs";exe=d/"law";source.write_text(body);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
assert [(r,column_index_from_string(c)-1) for c,r in map(coordinate_from_string,["A2","B2","C2"])]==[(2,0),(2,1),(2,2)]
