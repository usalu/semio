"""🧪 Store-issued array-anchor projections and authored formula content."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil,json
from io import BytesIO
from openpyxl import Workbook,load_workbook
from openpyxl.worksheet.formula import ArrayFormula

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-store-cell-source.py'));s=prior['s'];s=s[:s.index('use source::{')]
s=s.replace('pub mod retained_clone{','pub mod retained_clone{ #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIdentity(pub u64,pub u64); #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u64); impl OriginalSourceTurnIdentity{pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0)}}')
s=s.replace("work:u128,_p:PhantomData<&'a()>","work:u128,issuer:u64,dispatch:u64,_p:PhantomData<&'a()>")
s=s.replace('fn grant(&self)->RetainedCloneGrant{self.grant}','fn work_source_turn(&self)->Option<retained_clone::OriginalSourceTurnIdentity>{Some(retained_clone::OriginalSourceTurnIdentity(self.issuer,self.dispatch))} fn grant(&self)->RetainedCloneGrant{self.grant}')
s=s.replace('work:0,_p:PhantomData','work:0,issuer:7,dispatch:DISPATCH.fetch_add(1,std::sync::atomic::Ordering::Relaxed),_p:PhantomData')
s=s.replace('use std::marker::PhantomData;','use std::marker::PhantomData; static DISPATCH:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);')
s=s.replace('pub enum RetainedCloneStep{','impl RetainedCloneProgress{fn saturating_add(self,o:Self)->Self{Self{copied_items:self.copied_items.saturating_add(o.copied_items),copied_bytes:self.copied_bytes.saturating_add(o.copied_bytes)}} fn checked_add(self,o:Self)->Result<Self,ValueError>{Ok(self.saturating_add(o))}}\npub enum RetainedCloneStep{',1)
s=s.replace('pub mod vocabulary {','pub mod vocabulary { pub mod formula { pub mod content {pub use crate::FormulaContentCursor;} } pub mod array_anchor_lexemes {pub use crate::ArrayAnchorCoordinates;} ',1)
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx');p=next(root.rglob('🗣️vocabulary/array-anchor-lexemes.rs'));a=p.read_text();coord=a[a.index('const REFERENCE_BYTES:'):a.index('/// 🏷 Finds the exact reborrowed')];vocab=next(root.rglob('🗣️vocabulary/🦀️.rs')).read_text();i=vocab.index('fn column_letter_in');j=vocab.index('/// 🔤️ Inverse of',i);column=vocab[i:j];content=next(root.rglob('🧮️formula/🔎️content/🦀️.rs')).read_text();content=content[content.index('#[derive('):content.index('#[cfg(test)]')]
coord=coord.replace('pub(super) fn decimal_row','fn decimal_row')
s=s.replace('fn with_retained_progress(self, _: RetainedCloneProgress)', 'fn retained_progress(&self) -> RetainedCloneProgress { Default::default() } fn with_retained_progress(self, _: RetainedCloneProgress)')
s+='\nuse std::io::{Cursor,Write};\n'+column+coord+content
path=next(Path('✏️s').rglob('🧳️retained-store/array-anchor-source.rs'));s+='\n#[path="'+str(path.resolve())+'"] mod array_anchor_source;\nuse array_anchor_source::*;\n'
law=r"""
struct Payload{worksheet:XlsxWorksheetAddress,first_row:u32,first_col:u32,last_row:u32,last_col:u32,row_index:Option<usize>,child_index:usize,result_revision:String,formula:Option<String>}
impl ArrayAnchorMutationSource for Payload{fn array_anchor_fields(&self)->Option<ArrayAnchorFields<'_>>{Some(ArrayAnchorFields{worksheet:&self.worksheet,first_row:self.first_row,first_col:self.first_col,last_row:self.last_row,last_col:self.last_col,row_index:self.row_index,child_index:self.child_index,result_revision:&self.result_revision,formula:&self.formula})}}
fn check(bounds:[u32;4],row:Option<usize>,index:usize,formula:Option<&str>,reference:&str,range:&str,valid:bool,invalid:bool){
 let payload=Payload{worksheet:XlsxWorksheetAddress{part_path:"xl/表/1.xml".into(),node_path:vec![0],namespace_uri:SPREADSHEETML_NAMESPACES[0].into(),local_name:"sheetData".into(),revision:"0123456789abcdef".into()},first_row:bounds[0],first_col:bounds[1],last_row:bounds[2],last_col:bounds[3],row_index:row,child_index:index,result_revision:"fedcba9876543210".into(),formula:formula.map(str::to_owned)};
 let issued=RetainedCloneRef{value:&payload,identity:(7,0,0,0)};let(q,w)=array_anchor_source_quote::<Payload>().unwrap();assert!(project_array_anchor_sources(issued,&mut effect(q.copy_bytes,w-1)).result.unwrap().is_none());let turn=project_array_anchor_sources(issued,&mut effect(q.copy_bytes,w));assert!(turn.work<=w as u128);if invalid{assert!(turn.result.is_err());return}let(view,mark)=turn.result.unwrap().unwrap();assert!(mark.copied_bytes<=q.copy_bytes);assert_eq!((view.coordinates().reference(),view.coordinates().range()),(reference,range));assert_eq!((view.row_index(),view.child_index()),(row,index));assert!(std::ptr::eq(view.worksheet().get(),&payload.worksheet));assert!(std::ptr::eq(view.result_revision().get(),&payload.result_revision));assert!(std::ptr::eq(view.formula_slot().get(),&payload.formula));
 let mut slot=None;let q=ArrayAnchorContentGuard::custody_demand();ArrayAnchorContentGuard::receive(view,&mut slot,&mut effect(q.copy_bytes,0)).unwrap();assert!(slot.is_none());ArrayAnchorContentGuard::receive(view,&mut slot,&mut effect(q.copy_bytes,1)).unwrap();let owner=slot.as_mut().unwrap();let mut wrong=effect(usize::MAX,500);wrong.issuer=9;assert!(owner.advance(view,1,&mut wrong).result.is_err());for _ in 0..10000{let(q,w)=owner.next_demand(1).unwrap();if w==0{break}assert_eq!(owner.advance(view,1,&mut effect(q.copy_bytes.saturating_sub(1),w)).work,0);let t=owner.advance(view,1,&mut effect(q.copy_bytes,w));assert!(t.work<=w as u128);if matches!(t.result.unwrap(),ArrayAnchorContentStep::Ready(_, _)){break}}
 assert_eq!(owner.content_valid(view),Some(valid));let mut wrong=effect(q.copy_bytes,1);wrong.issuer=9;assert!(ArrayAnchorContentGuard::retire(&mut slot,&mut wrong).is_err());ArrayAnchorContentGuard::retire(&mut slot,&mut effect(q.copy_bytes,1)).unwrap();assert!(slot.is_none());
}
"""
leaf=next(root.rglob('🧮️set-array-anchor/🦀️.rs')).read_text();start=leaf.index('impl semio_s_artifact_stdio_xlsx_base_retained_store::ArrayAnchorMutationSource');end=leaf.index('\npub mod inverse_transfer',start);hook=leaf[start:end].replace('semio_s_artifact_stdio_xlsx_base_retained_store::','crate::array_anchor_source::')
law=law.replace('struct Payload{','struct SetArrayAnchor{',1)
start=law.index('impl ArrayAnchorMutationSource for Payload');end=law.index('fn check(',start)
law=law[:start]+"enum XlsxMutation { SetArrayAnchor(SetArrayAnchor), Other }\n"+hook+"\n"+law[end:]
law=law.replace('let payload=Payload{','let payload=SetArrayAnchor{',1).replace('let issued=RetainedCloneRef{value:&payload,','let mutation=XlsxMutation::SetArrayAnchor(payload); let XlsxMutation::SetArrayAnchor(payload)=&mutation else {unreachable!()}; let issued=RetainedCloneRef{value:&mutation,',1).replace('array_anchor_source_quote::<Payload>()','array_anchor_source_quote::<XlsxMutation>()')
checks=[]
for item in json.loads((ticket/'xlsx-retained-array-anchor-source-cases.json').read_text()):
 bounds=','.join(map(str,item['bounds']));row='None' if item['rowIndex'] is None else 'Some('+str(item['rowIndex'])+')';formula='None' if item['formula'] is None else 'Some('+json.dumps(item['formula'],ensure_ascii=False)+')';checks.append('check(['+bounds+'],'+row+','+str(item['childIndex'])+','+formula+','+json.dumps(item.get('coordinate',''))+','+json.dumps(item.get('range',''))+','+str(item.get('content',False)).lower()+','+str(item.get('invalid',False)).lower()+');')
s+=law+'fn main(){assert!(XlsxMutation::Other.array_anchor_fields().is_none());'+''.join(checks)+'}'
with tempfile.TemporaryDirectory(prefix='array-anchor-source-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
w=Workbook();w.active['B2']=ArrayFormula(ref='B2:C3',text='=SUM(A1:A2)');b=BytesIO();w.save(b);cell=load_workbook(b,data_only=False).active['B2'];assert cell.value.ref=='B2:C3' and cell.value.text=='=SUM(A1:A2)'
print('Array-anchor original projection and content match neutral cases and OpenPyXL array formula')
