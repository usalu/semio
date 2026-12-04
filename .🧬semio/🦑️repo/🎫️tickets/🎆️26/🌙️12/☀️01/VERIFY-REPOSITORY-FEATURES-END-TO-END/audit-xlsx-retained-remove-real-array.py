"""🧪 Compose the actual numeric removal proof and native array-membership scanner."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil,json
from xml.dom import minidom
ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove.py'))
scanner=runpy.run_path(str(ticket/'audit-xlsx-array-one-unit-real.py'))
s=prior['s']
s=s.replace(prior['array_stub'],'pub mod array_groups {pub use crate::group::{ArrayCreationVacancyCursor,ArrayGroupStatus};pub use crate::OverlapStorage;}')
growth=prior['growth']
growth2=growth.replace('pub struct OverlapGrowth;','pub struct OverlapGrowth{pub demand:crate::OverlapStorage,pub done:bool}').replace('pub fn is_complete(&self)->bool{true}','pub fn is_complete(&self)->bool{self.done}')
s=s.replace(growth,growth2)
vacancy=scanner['vacancy']
needle='    /// 📏️ Quotes the capacity, copy and release required for a pending storage request.'
support=r"""
    pub fn select_growth(&self,demand:OverlapStorage)->Result<crate::model::vocabulary::rectangle_overlap::growth::OverlapGrowth,crate::ValueError>{Ok(crate::model::vocabulary::rectangle_overlap::growth::OverlapGrowth{demand,done:false})}
    pub fn growth_demand(&self,_:&crate::model::vocabulary::rectangle_overlap::growth::OverlapGrowth)->Result<crate::RetirementDemand,crate::ValueError>{Ok(crate::RetirementDemand{copy_bytes:1,depth:1,..Default::default()})}
    pub fn advance_growth(&mut self,growth:&mut crate::model::vocabulary::rectangle_overlap::growth::OverlapGrowth,e:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<crate::RetainedCloneStep>{e.performed(1).unwrap();self.reserve(growth.demand).unwrap();growth.done=true;crate::RetainedWorkOutcome{result:Ok(crate::RetainedCloneStep::Complete(crate::RetainedCloneProgress{copied_bytes:1,..Default::default()})),work:1}}
"""
assert needle in vacancy
vacancy=vacancy.replace(needle,support+needle,1)
defs=r"""
type Rectangle=(u32,u32,u32,u32);
fn rectangle_intersects(a:Rectangle,b:Rectangle)->bool{a.0<=b.2&&b.0<=a.2&&a.1<=b.3&&b.1<=a.3}
#[derive(Clone,Debug)]struct ArrayFormulaGroup{anchor_path:Vec<usize>,first_row:u32,first_col:u32,last_row:u32,last_col:u32}
"""
group='\n'.join([defs,scanner['range_text'],scanner['overlap'],scanner['placement'],"mod group {use super::*;use crate::cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};mod merges {use super::*;",scanner['merge'],"}use merges::MergeOverlapCursor;mod vacancy {use super::*;",vacancy,"}pub use vacancy::*;",scanner['group'],"}"])
marker='\nuse source::{StoreCellSource,StoreCellSource as Cursor,StoreCellSourceStatus as Status};'
assert marker in s
s=s.replace(marker,'\n'+group+marker,1)
cases=json.loads((ticket/'xlsx-retained-remove-cases.json').read_text())
ns='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
checks=[]
for item in cases:
 if item['status']=='array':
  item=dict(item,xml='<worksheet xmlns="$NS"><sheetData><row r="1"><c r="A1"><f t="array" ref="A1:C3">1</f></c></row><row r="2"><c r="B2"><v>12.5</v></c></row></sheetData></worksheet>',path=[0,1,0])
 xml=item['xml'].replace('$NS',ns);node=minidom.parseString(xml).documentElement;path=item.get('path',[0,0,0]);revision=prior['prior']['oracle']['revision'](node,path)
 checks.append(f"check({prior['prior']['oracle']['rust'](node)},{json.dumps(revision)},&{path!r},{str(item['keep_row']).lower()},{json.dumps(item['status'])},{json.dumps(item.get('removal',''))});")
i=s.index('fn main(){check(')
s=s[:i]+'fn main(){'+''.join(checks)+'println!("Actual numeric removal and actual array membership passed");}'
with tempfile.TemporaryDirectory(prefix='remove-real-array-',dir=ticket/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
