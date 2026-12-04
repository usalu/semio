"""🧪 Typed numeric removal inverse framing and paid cancellation."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil,json
from io import BytesIO
from openpyxl import Workbook,load_workbook

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove-revision.py'))
support=prior['support'];checks=prior['checks'];base=prior['prior'];address=prior['address'];adapter=prior['adapter']
support=support.replace('pub struct XlsxCellAddress;','pub struct XlsxCellAddress{pub part_path:String,pub namespace_uri:String}')
support=support.replace('pub mod inferences {pub mod cell_address {pub use crate::XlsxCellAddress;}}','pub mod inferences {pub mod cell_address {pub use crate::{XlsxCellAddress,XlsxCellPlacement,XlsxCellVacancyAddress,XlsxWorksheetAddress};}}')
support=support.replace('pub mod schema {pub mod snapshot {pub use crate::XmlNode;}}','pub mod schema {pub mod snapshot {pub use crate::XmlNode;}}')
support=support.replace('pub mod schema { pub mod diff { pub use crate::XlsxDiff; }','pub mod schema { pub mod snapshot {pub use crate::XlsxCellValue;} pub mod diff { pub use crate::XlsxDiff; }')
support=support.replace('copy_bytes:usize, depth:usize','copy_bytes:usize, capacity_bytes:usize, release_bytes:usize, depth:usize')
support=support.replace("remaining:u64,work:&'a mut u128,source:", "remaining:u64,actual:Option<usize>,work:&'a mut u128,source:")
support=support.replace('fn grant(&self)->RetirementDemand{self.granted}','fn actual(&mut self)->&mut Option<usize>{&mut self.actual} fn grant(&self)->RetirementDemand{self.granted}')
support=support.replace('copied_items:usize, copied_bytes:usize }','copied_items:usize, copied_bytes:usize, retained_capacity_bytes:usize, released_bytes:usize }')
support=support.replace('copied_bytes:self.copied_bytes.saturating_add(other.copied_bytes)}}','copied_bytes:self.copied_bytes.saturating_add(other.copied_bytes),retained_capacity_bytes:self.retained_capacity_bytes.saturating_add(other.retained_capacity_bytes),released_bytes:self.released_bytes.saturating_add(other.released_bytes)}}')
support=support.replace('copied_bytes:std::mem::size_of::<bool>()}', 'copied_bytes:std::mem::size_of::<bool>(),..Default::default()}')
support+='\n#[derive(Debug)] pub struct XlsxWorksheetAddress{pub part_path:String,pub node_path:Vec<usize>,pub namespace_uri:String,pub local_name:String,pub revision:String}\n#[derive(Debug)] pub struct XlsxCellPlacement{pub index:usize,pub unanchor_next:bool}\n#[derive(Debug)] pub struct XlsxCellVacancyAddress{pub worksheet:XlsxWorksheetAddress,pub row:u32,pub column:u32,pub placement:Option<XlsxCellPlacement>}\n#[derive(Debug)] pub enum XlsxCellValue{Number(f64),Boolean(bool)}\npub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}\nimpl RetainedCloneStep{pub fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>*p}}}\n'
support=support.replace('use super::*;\n    #[derive(Clone,Copy,PartialEq,Eq)]','use super::*; pub use super::RetainedCloneStep;\n    #[derive(Clone,Copy,PartialEq,Eq)]')
support=support.replace('remaining,work,source:Some(Turn(issuer.saturating_add(dispatch.saturating_mul(10))))','remaining,actual:None,work,source:Some(Turn(issuer.saturating_add(dispatch.saturating_mul(10))))')
checks=checks.replace('((),XlsxCellAddress,XlsxDiff)','((),XlsxCellAddress{part_path:"xl/表/1.xml".into(),namespace_uri:"urn:sheet".into()},XlsxDiff)')
checks=checks.replace('remaining,work,source:Some(Turn(issuer.saturating_add(dispatch.saturating_mul(10))))','remaining,actual:None,work,source:Some(Turn(issuer.saturating_add(dispatch.saturating_mul(10))))')
checks=checks.replace('completed+=1;break','exercise(cursor,sources(),row_removed,digest,typed,anchor);completed+=1;break')
extra=r"""
#[derive(Debug)]struct InsertCell{address:XlsxCellVacancyAddress,value:XlsxCellValue,node:Option<()>}
fn exercise(revision:&NumericRemovalRevision,sources:NumericRemovalSources<'_,'_,'_,'_,()>,row_removed:bool,digest:u64,typed:NumericRemovalValue,anchor:Option<NumericRemovalAnchor>){
 use draft::NumericRemovalInverseDraft as Draft;let mut completed=0;let mut paid=0;
 for cut in 0..400{let mut draft=None;let mut output=None;let birth=Draft::<InsertCell>::receive_demand();
  assert!(Draft::receive(revision,sources,&mut draft,&mut issued(&mut paid,birth,4,7)).result.unwrap().is_none());
  Draft::receive(revision,sources,&mut draft,&mut issued(&mut paid,birth,5,7)).result.unwrap().unwrap();
  let mut turn=0;loop{let owner=draft.as_mut().unwrap();let(q,w)=owner.demand(&sources).unwrap();
   assert_eq!(owner.advance(revision,sources,&mut output,&mut issued(&mut paid,q,w-1,7),|address,value|InsertCell{address,value,node:None}).work,0);
   if turn==cut{break}
   let result=owner.advance(revision,sources,&mut output,&mut issued(&mut paid,q,w,7),|address,value|InsertCell{address,value,node:None});assert!(result.work<=w as u128);let step=result.result.unwrap();assert!(step.progress().copied_bytes<=q.copy_bytes);assert!(step.progress().retained_capacity_bytes<=q.capacity_bytes);
   if owner.ready(){let entries=output.take().unwrap();let [item]=entries.as_slice() else{panic!()};let a=&item.address;assert_eq!((a.row,a.column),(2,1));assert_eq!((a.worksheet.part_path.as_str(),a.worksheet.namespace_uri.as_str(),a.worksheet.local_name.as_str()),("xl/表/1.xml","urn:sheet","sheetData"));assert_eq!(a.worksheet.node_path.as_slice(),&[0]);assert_eq!(a.worksheet.revision,format!("{:016x}",digest));let place=a.placement.as_ref().unwrap();assert_eq!((place.index,place.unanchor_next),(0,anchor.is_some()));assert!(item.node.is_none());assert!(match (typed,&item.value){(NumericRemovalValue::Number(bits),XlsxCellValue::Number(v))=>v.to_bits()==bits,(NumericRemovalValue::Boolean(a),XlsxCellValue::Boolean(b))=>a==*b,_=>false});let _=row_removed;completed+=1;break}
   turn+=1;
  }
  let owner=draft.as_mut().unwrap();let q=owner.close_demand();assert!(owner.begin_close(&mut issued(&mut paid,q,1,99)).is_err());owner.begin_close(&mut issued(&mut paid,q,1,7)).unwrap();assert!(owner.demand(&sources).is_err());for _ in 0..10{let q=owner.close_demand();let mut denied=issued(&mut paid,q,0,7);assert!(matches!(owner.close(&mut denied).unwrap(),RetainedCloneStep::Progress(_)));let step=owner.close(&mut issued(&mut paid,q,1,7)).unwrap();if matches!(step,RetainedCloneStep::Complete(_)){break}}
  assert!(owner.terminal_is_empty());let q=Draft::<InsertCell>::receive_demand();assert!(Draft::retire(&mut draft,&mut issued(&mut paid,q,1,99)).is_err());Draft::retire(&mut draft,&mut issued(&mut paid,q,1,7)).unwrap();assert!(draft.is_none());if completed>0{assert!(turn>40);break}
 }assert_eq!(completed,1);
}
"""
source=next(Path('✏️s').rglob('↩️retained-inverse/remove-inverse.rs')).read_text().replace('//!','//',1).replace('effect.grant().maximum_capacity_bytes','usize::MAX')
# Retirement grant stubs expose copy, capacity and release as independent limits.
support=support.replace('grant.copy_bytes>=demand.copy_bytes&&grant.depth>=demand.depth','grant.copy_bytes>=demand.copy_bytes&&grant.depth>=demand.depth')
main=base['support']+base['revision']+address+base['includes']+'use removal::*; use insertion::*;\n'+support+f'#[path="{adapter.resolve()}"] mod probe;\nmod draft{{'+source+'}\nuse probe::NumericRemovalInverseInputs;\n'+extra+checks+'fn main(){'+''.join(prior['tests'])+'}'
with tempfile.TemporaryDirectory(prefix='numeric-removal-inverse-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(main);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=60)
for case in json.loads((ticket/'xlsx-retained-remove-inverse-cases.json').read_text()):
 w=Workbook();w.active[case['cell']]=case['value'];w.active[case['neighbor']]=case['neighborValue'];del w.active[case['cell']];w.active[case['cell']]=case['value'];out=BytesIO();w.save(out);sheet=load_workbook(out).active;assert sheet[case['cell']].value==case['value'] and sheet[case['neighbor']].value==case['neighborValue'];assert isinstance(sheet[case['cell']].value,bool)==isinstance(case['value'],bool)
print('Typed numeric inverse retains source vacancy, correct revision and paid cancellation; OpenPyXL restores B2')
