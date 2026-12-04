"""🧪 Real bounded unanchor cursor against workbook XML and OpenPyXL."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil,json
ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-array-anchor-source.py'));s=prior['s'];s=s[:s.rfind('#[path=',0,s.index('mod array_anchor_source;'))]
s=s.replace('pub mod cell_address {','pub mod cell_address { pub use crate::XlsxCellVacancyAddress;',1)
s=s.replace('pub mod revision { pub use crate::{','pub mod revision { pub use crate::{WorksheetChildInsertion,',1)
s+=r'''

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum WorksheetChildInsertion{Row{sheet_data:usize,row:usize},Cell{sheet_data:usize,row:usize,cell:usize}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ScalarInsertionSite{pub insertion:WorksheetChildInsertion,pub previous:Option<u32>,pub keep_row:bool}
pub struct ScalarVacancyProof{pub identity:(u64,usize,usize,usize),pub site:ScalarInsertionSite,pub target:(u32,u32)}
impl ScalarVacancyProof{pub fn verified_site(&self,source:RetainedCloneRef<'_,XmlNode>)->Result<ScalarInsertionSite,&'static str>{if source.reference_identity()!=self.identity{Err("stale")}else{Ok(self.site)}}pub fn target(&self)->(u32,u32){self.target}}
pub struct XlsxCellPlacement{pub index:usize,pub unanchor_next:bool}pub struct XlsxCellVacancyAddress{pub worksheet:XlsxWorksheetAddress,pub row:u32,pub column:u32,pub placement:Option<XlsxCellPlacement>}
'''
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx');p=next(root.rglob('🧳️retained-insert/🧭️scalar-address/🦀️.rs')).resolve();s+='\n#[path="'+str(p)+'"] mod actual;use actual::*;\n'
# The fixture uses the real worksheet cursor and source proof, with a completed vacancy stub.
s+=r'''
fn el(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(a,b)|XmlAttr{name:(*a).into(),value:(*b).into()}).collect(),children}}
fn check(attrs:&[(&str,&str)],valid:bool){
 let root=el("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![el("sheetData",&[],vec![el("row",&[("r","1")],vec![el("c",attrs,vec![])])])]);
 let site=ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0},previous:None,keep_row:true};let issued=RetainedCloneRef{value:&root,identity:(7,0,0,0)};let proof=ScalarVacancyProof{identity:issued.reference_identity(),site,target:(1,0)};
 let addr=XlsxCellVacancyAddress{worksheet:XlsxWorksheetAddress{part_path:"xl/worksheets/sheet1.xml".into(),node_path:vec![0],namespace_uri:SPREADSHEETML_NAMESPACES[0].into(),local_name:"sheetData".into(),revision:"0123456789abcdef".into()},row:1,column:0,placement:Some(XlsxCellPlacement{index:0,unanchor_next:true})};let address=RetainedCloneRef{value:&addr,identity:(8,0,0,0)};let mut slot=None;let q=ScalarUnanchorProof::custody_demand();ScalarUnanchorProof::receive(&proof,issued,address,&mut slot,&mut effect(q.copy_bytes,63)).unwrap();assert!(slot.is_none());ScalarUnanchorProof::receive(&proof,issued,address,&mut slot,&mut effect(q.copy_bytes,64)).unwrap();let owner=slot.as_mut().unwrap();let mut wrong=effect(usize::MAX,128);wrong.issuer=9;assert!(owner.advance(&proof,issued,address,128,&mut wrong).result.is_err());let mut outcome=false;for _ in 0..10000{let(q,w)=owner.next_demand(18).unwrap();if w==0{break}let mut paid=effect(q.copy_bytes,w);let turn=owner.advance(&proof,issued,address,18,&mut paid);assert!(turn.work<=w as u128);match turn.result{Ok(ScalarUnanchorProgress::Ready(_,i))=>{assert_eq!(i,0);outcome=true;break},Err(_)=>break,_=>{}}}assert_eq!(outcome,valid);let mut binding=None;let b=ScalarAddressBinding::receive_demand();let mut wrong=effect(b.copy_bytes,ScalarAddressBinding::receive_work());wrong.issuer=9;assert!(ScalarAddressBinding::receive_with_unanchor(&proof,owner,issued,address,&mut binding,&mut wrong).is_err());if valid{ScalarAddressBinding::receive_with_unanchor(&proof,owner,issued,address,&mut binding,&mut effect(b.copy_bytes,ScalarAddressBinding::receive_work())).unwrap();assert_eq!(binding.unwrap().unanchor_successor(issued,address),Some(0));}else{assert!(ScalarAddressBinding::receive_with_unanchor(&proof,owner,issued,address,&mut binding,&mut effect(b.copy_bytes,ScalarAddressBinding::receive_work())).is_err());}let mut wrong=effect(q.copy_bytes,1);wrong.issuer=9;assert!(ScalarUnanchorProof::retire(&mut slot,&mut wrong).is_err());ScalarUnanchorProof::retire(&mut slot,&mut effect(q.copy_bytes,1)).unwrap();
}
fn ordinary(index:Option<usize>, unanchor:bool, valid:bool){
 let root=el("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![el("sheetData",&[],vec![el("row",&[("r","1")],vec![])])]);let site=ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0},previous:None,keep_row:true};let issued=RetainedCloneRef{value:&root,identity:(7,0,0,0)};let proof=ScalarVacancyProof{identity:issued.reference_identity(),site,target:(1,0)};let addr=XlsxCellVacancyAddress{worksheet:XlsxWorksheetAddress{part_path:"xl/s.xml".into(),node_path:vec![0],namespace_uri:SPREADSHEETML_NAMESPACES[0].into(),local_name:"sheetData".into(),revision:"0123456789abcdef".into()},row:1,column:0,placement:index.map(|index|XlsxCellPlacement{index,unanchor_next:unanchor})};let address=RetainedCloneRef{value:&addr,identity:(8,0,0,0)};let mut output=None;let q=ScalarAddressBinding::receive_demand();let result=ScalarAddressBinding::receive(&proof,issued,address,&mut output,&mut effect(q.copy_bytes,ScalarAddressBinding::receive_work()));assert_eq!(result.is_ok(),valid);assert_eq!(output.is_some(),valid);
}
fn main(){CASES ordinary(None,false,true);ordinary(Some(0),false,true);ordinary(Some(1),false,false);ordinary(Some(0),true,false);}
'''
cases=json.loads((ticket/'xlsx-scalar-unanchor-cases.json').read_text());checks=[]
for c in cases:
 attrs=','.join('('+json.dumps(k)+','+json.dumps(v)+')' for k,v in c['attributes']);checks.append('check(&['+attrs+'],'+str(c['accepted']).lower()+');')
s=s.replace('CASES',''.join(checks))
with tempfile.TemporaryDirectory(prefix='unanchor-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
print('Scalar unanchor proof recognizes only exact consecutive final anchor')
