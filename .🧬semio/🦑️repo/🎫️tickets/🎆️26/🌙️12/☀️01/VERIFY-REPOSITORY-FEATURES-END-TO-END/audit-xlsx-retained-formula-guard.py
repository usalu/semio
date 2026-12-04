"""🧪 Source-bound formula eligibility against XML and OpenPyXL."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil,json
from zipfile import ZipFile
import xml.etree.ElementTree as ET
from xml.dom import minidom
from io import BytesIO
from openpyxl import Workbook,load_workbook

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-store-cell-source.py'));s=prior['s'];s=s[:s.index('use source::{')]
s=s.replace('pub use crate::XmlNode;','pub use crate::{XmlNode,XmlAttr};')
s=s.replace('pub mod retained_clone{','pub mod retained_clone{ #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIdentity(pub u64,pub u64); #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u64); impl OriginalSourceTurnIdentity{pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0)}}')
s=s.replace("work:u128,_p:PhantomData<&'a()>","work:u128,issuer:u64,dispatch:u64,_p:PhantomData<&'a()>")
s=s.replace('fn grant(&self)->RetainedCloneGrant{self.grant}','fn work_source_turn(&self)->Option<retained_clone::OriginalSourceTurnIdentity>{Some(retained_clone::OriginalSourceTurnIdentity(self.issuer,self.dispatch))} fn grant(&self)->RetainedCloneGrant{self.grant}')
s=s.replace('work:0,_p:PhantomData','work:0,issuer:7,dispatch:DISPATCH.fetch_add(1,std::sync::atomic::Ordering::Relaxed),_p:PhantomData')
s=s.replace('use std::marker::PhantomData;','use std::marker::PhantomData; static DISPATCH:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);')
s+='\nuse source::{StoreCellSource,StoreCellSourceStatus};\n'
path=next(Path('✏️s').rglob('↩️retained-inverse/formula-guard.rs'))
s+='#[path="'+str(path.resolve())+'"] mod formula_guard;\nuse formula_guard::*;\n'
law=r"""
fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(name,value)|XmlAttr{name:(*name).into(),value:(*value).into()}).collect(),children}}
fn check(root:XmlNode,revision:&str,kind:&str,expected:Option<bool>){
 let snapshot=XlsxSnapshot{xml_parts:vec![XmlPart{path:"xl/worksheets/sheet1.xml".into(),document:XmlDocument{root:Some(root)}}]};
 let address=XlsxWorksheetAddress{part_path:"xl/worksheets/sheet1.xml".into(),local_name:"c".into(),namespace_uri:SPREADSHEETML_NAMESPACES[0].into(),node_path:vec![0,0,0],revision:revision.into()};
 let issued=RetainedCloneRef{value:&snapshot,identity:(7,0,0,0)};let address=RetainedCloneRef{value:&address,identity:(8,0,0,0)};
 let mut location=None;StoreCellSource::receive(issued,address,&mut location,&mut effect(StoreCellSource::receive_demand().copy_bytes,1)).unwrap();let location=location.as_mut().unwrap();
 for _ in 0..30000{let d=StoreCellSource::advance_demand(126).unwrap();match location.advance(issued,address,128,&mut effect(d.copy_bytes,128)).result.unwrap().status{StoreCellSourceStatus::Accepted=>break,StoreCellSourceStatus::Progress=>{},other=>panic!("source {:?}",other)}}
 let mut slot=None;let q=StoreFormulaGuard::custody_demand();StoreFormulaGuard::receive(location,issued,address,&mut slot,&mut effect(q.copy_bytes,0)).unwrap();assert!(slot.is_none());StoreFormulaGuard::receive(location,issued,address,&mut slot,&mut effect(q.copy_bytes,4)).unwrap();
 let guard=slot.as_mut().unwrap();let alien=RetainedCloneRef{value:&snapshot,identity:(99,0,0,0)};let mut wrong=effect(usize::MAX,500);wrong.issuer=9;assert!(guard.advance(location,issued,address,1,&mut wrong).result.is_err());assert!(guard.advance(location,alien,address,1,&mut effect(usize::MAX,500)).result.is_err());
 let mut actual=None;for _ in 0..50000{let(q,w)=guard.next_demand(1).unwrap();assert_eq!(guard.advance(location,issued,address,1,&mut effect(q.copy_bytes.saturating_sub(1),w)).work,0);let t=guard.advance(location,issued,address,1,&mut effect(q.copy_bytes,w));assert!(t.work<=w as u128);match t.result.unwrap(){StoreFormulaGuardStep::Progress(p)=>assert!(p.copied_bytes<=q.copy_bytes),StoreFormulaGuardStep::Ready(p,k)=>{assert!(p.copied_bytes<=q.copy_bytes);actual=Some(k);break},StoreFormulaGuardStep::NeedWork(_)=>panic!("budget")}}
 let actual=actual.expect("formula guard completed");assert_eq!(match actual{StoreFormulaKind::Scalar=>"scalar",StoreFormulaKind::Ordinary=>"ordinary",StoreFormulaKind::Array=>"array",StoreFormulaKind::SharedMaster=>"shared-master",StoreFormulaKind::SharedFollower=>"shared-follower",StoreFormulaKind::Other=>"other",StoreFormulaKind::Malformed=>"malformed"},kind);assert_eq!(guard.shared_materialization_needed(location,issued,address),expected);assert_eq!(guard.shared_materialization_needed(location,alien,address),None);
 let mut wrong=effect(q.copy_bytes,1);wrong.issuer=9;assert!(StoreFormulaGuard::retire(&mut slot,&mut wrong).is_err());StoreFormulaGuard::retire(&mut slot,&mut effect(q.copy_bytes,1)).unwrap();assert!(slot.is_none());
}
"""
cases=json.loads((ticket/'xlsx-retained-formula-guard-cases.json').read_text());checks=[];ns='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
for item in cases:
 xml='<worksheet xmlns="'+ns+'"><sheetData><row r="2">'+item['cell'].replace('$NS',ns)+'</row></sheetData></worksheet>';doc=minidom.parseString(xml).documentElement;revision=prior['oracle']['revision'](doc,[0,0,0]);expected='None' if item['materialize'] is None else 'Some('+str(item['materialize']).lower()+')';checks.append('check('+prior['oracle']['rust'](doc)+','+json.dumps(revision)+','+json.dumps(item['kind'])+','+expected+');')
s+=law+'fn main(){'+''.join(checks)+'}'
with tempfile.TemporaryDirectory(prefix='formula-guard-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
w=Workbook();w.active['B2']='=A1+1';b=BytesIO();w.save(b);c=load_workbook(b,data_only=False).active['B2'];assert c.data_type=='f' and c.value=='=A1+1'
w=Workbook();w.active['B2']='=A1+1';w.active['B3']='=A2+1';original=BytesIO();w.save(original);rewritten=BytesIO();main='{'+ns+'}'
with ZipFile(original) as src, ZipFile(rewritten,'w') as dst:
 for entry in src.infolist():
  data=src.read(entry.filename)
  if entry.filename=='xl/worksheets/sheet1.xml':
   doc=ET.fromstring(data)
   for cell in doc.iter(main+'c'):
    if cell.get('r') in ('B2','B3'):
     formula=cell.find(main+'f');formula.set('t','shared');formula.set('si','2')
     if cell.get('r')=='B2':formula.set('ref','B2:B3')
     else:formula.text=None
     cell.find(main+'v').text='999'
   data=ET.tostring(doc,encoding='utf-8',xml_declaration=True)
  dst.writestr(entry,data)
rewritten.seek(0);sheet=load_workbook(rewritten,data_only=False).active;assert sheet['B2'].value=='=A1+1' and sheet['B3'].value=='=A2+1'
rewritten.seek(0);assert load_workbook(rewritten,data_only=True).active['B3'].value==999
print('Formula guard matches language-neutral cases; OpenPyXL distinguishes shared formulas from their cached value')
