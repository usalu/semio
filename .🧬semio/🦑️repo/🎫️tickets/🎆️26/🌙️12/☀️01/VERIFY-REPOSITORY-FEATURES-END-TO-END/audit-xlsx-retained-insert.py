"""🧪 Check actual-source retained scalar placement with OpenPyXL and bounded turns."""
from pathlib import Path
import json, tempfile, subprocess, shutil
from openpyxl import Workbook
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
cases=json.loads((root/'🧬️mutations/🧪️tests/📋️retained-insert/🔣️.json').read_text())['cases']
for case in cases:
    book=Workbook(); sheet=book.active
    for _,row,_,cells in case['rows']:
        for _,col,_ in cells: sheet.cell(row,col+1,1)
    occupied=sheet.cell(case['target'][0],case['target'][1]+1).value is not None
    if case['id'].startswith('occupied'): assert occupied
    else: assert not occupied
s=(root/'🧬️mutations/🧳️retained-insert/🦀️.rs').read_text().split('/// 🚦️ Reports a complete physical')[0].replace('//!','//!',1)
p=(root/'💡️inferences/📐️cell-placement/🦀️.rs').read_text()
probe=p[p.index('#[derive(Clone, Copy, Debug, Default)]'):p.index('/// 📐️ Finds the span')]
stubs=r"""
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot { use crate::xlsx_inferences::cell_address::worksheet_cells::WorksheetCellStatus; pub struct XmlNode { pub events:Vec<WorksheetCellStatus> } } }
pub mod retained_clone { pub struct RetainedCloneRef<'a,T>{pub value:&'a T,pub id:u64} impl<'a,T> Copy for RetainedCloneRef<'a,T>{} impl<'a,T> Clone for RetainedCloneRef<'a,T>{fn clone(&self)->Self{*self}} impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.value} pub fn reference_identity(self)->(u64,usize,usize,usize){(self.id,0,0,0)}} }
mod xlsx_model { pub mod vocabulary { #[derive(Clone,Copy)] pub enum WorksheetAxis{Rows,Columns(u32)} impl WorksheetAxis {pub fn implicit_static(self,p:Option<u32>)->Result<u32,&'static str>{Ok(p.map_or(match self{Self::Rows=>1,Self::Columns(_)=>0},|x|x+1))}} pub mod revision {#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum WorksheetChildInsertion{Row{sheet_data:usize,row:usize},Cell{sheet_data:usize,row:usize,cell:usize}}} } }
mod xlsx_inferences { pub mod cell_placement { use crate::xlsx_model::vocabulary::WorksheetAxis;
"""+probe+r""" }
 pub mod cell_address {pub const XLSX_MAX_COLUMN:u32=16383;pub const XLSX_MAX_ROW:u32=1048576;
 pub mod worksheet_cells {use crate::schema::snapshot::XmlNode;#[derive(Clone,Copy)] pub struct WorksheetCellPosition{pub path:[usize;3],pub row:u32,pub col:u32,pub explicit:bool} #[derive(Clone,Copy)] pub enum WorksheetCellStatus{Progress,Row{index:usize,row:u32,explicit:bool},Cell(WorksheetCellPosition),Complete} #[derive(Default)] pub struct WorksheetCellCursor{index:usize} impl WorksheetCellCursor{pub fn advance(&mut self,root:&XmlNode,grant:usize)->Result<(usize,WorksheetCellStatus),&'static str>{if grant==0{return Ok((0,WorksheetCellStatus::Progress))}let event=root.events.get(self.index).copied().unwrap_or(WorksheetCellStatus::Complete);self.index+=1;Ok((1,event))}pub fn sheet_data_index(&self,_:&XmlNode)->Result<usize,&'static str>{Ok(0)}} }
 }}
mod component {
"""+s.replace('//!','//',1)+r"""
}
use retained_clone::RetainedCloneRef;use schema::snapshot::XmlNode;use xlsx_inferences::cell_address::worksheet_cells::{WorksheetCellStatus as S,WorksheetCellPosition as P};use component::*;use xlsx_model::vocabulary::revision::WorksheetChildInsertion as I;
"""
checks=[]
for case in cases:
    events=[]
    for index,row,explicit,cells in case['rows']:
        events.append(f'S::Row{{index:{index},row:{row},explicit:{str(explicit).lower()}}}')
        for ci,col,ce in cells: events.append(f'S::Cell(P{{path:[0,{index},{ci}],row:{row},col:{col},explicit:{str(ce).lower()}}})')
    exp=case['expected']
    if exp is None: expected='assert!(error);'
    elif exp[0]=='row': expected=f'assert_eq!(site.unwrap(),ScalarInsertionSite{{insertion:I::Row{{sheet_data:0,row:{exp[1]}}},previous:{"None" if exp[2] is None else "Some("+str(exp[2])+")"},keep_row:false}});'
    else: expected=f'assert_eq!(site.unwrap(),ScalarInsertionSite{{insertion:I::Cell{{sheet_data:0,row:{exp[1]},cell:{exp[2]}}},previous:Some({exp[3]}),keep_row:true}});'
    checks.append('{let root=XmlNode{events:vec!['+','.join(events)+']};let source=RetainedCloneRef{value:&root,id:7};let mut scan=ScalarInsertionScan::new(source,'+str(case['target'][0])+','+str(case['target'][1])+').unwrap();assert_eq!(scan.advance(source,1).unwrap().0,0);assert!(scan.advance(RetainedCloneRef{value:&root,id:8},2).is_err());let(mut site,mut error)=(None,false);for _ in 0..100 {match scan.advance(source,2){Ok((work,ScalarInsertionProgress::Complete(found)))=>{assert!(work<=2);site=Some(found);break},Ok((work,_))=>assert!(work<=2),Err(_)=>{error=true;break}}}'+expected+'}')
with tempfile.TemporaryDirectory(prefix='scalar-site-',dir=Path(__file__).parent/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(stubs+'fn main(){'+''.join(checks)+'}')
    subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
    subprocess.run([str(exe)],check=True,timeout=30)
print('Scalar placement source law and OpenPyXL occupancy cases passed')
