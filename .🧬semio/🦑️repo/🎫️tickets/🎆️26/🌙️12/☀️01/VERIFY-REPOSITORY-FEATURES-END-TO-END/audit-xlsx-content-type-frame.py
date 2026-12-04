"""🧪 Exercise actual paid content-type diff and inverse frame against neutral cases."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
T=Path(__file__).parent
s=runpy.run_path(str(T/"audit-xlsx-retained-content-type-source.py"))["s"].rsplit("fn main(){",1)[0]
s+="\nimpl RetainedCloneProgress{fn checked_add(self,other:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items+other.copied_items,copied_bytes:self.copied_bytes+other.copied_bytes})}}impl RetainedCloneStep{fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}\n"
s=s.replace("extern crate self as semio_s_artifact_stdio_xlsx_base_model;","extern crate self as semio_s_artifact_stdio_xlsx_base_model;extern crate self as semio_s_artifact_stdio_zip;")
s=s.replace("pub mod snapshot{pub struct XlsxSnapshot{pub opc:crate::Opc}}","pub mod snapshot{pub struct XlsxSnapshot{pub opc:crate::Opc}} pub mod diff{#[derive(Default)]pub struct XlsxDiff{pub opc:Option<crate::opc::diff::OpcDiff>,pub xml_parts:Option<()>}}")
s+=r'''
pub mod opc{pub mod diff{
 #[derive(Default)]pub struct OpcDiff{pub content_types:Option<OpcContentTypesDiff>}
 #[derive(Default)]pub struct OpcContentTypesDiff{pub overrides:Option<OpcContentTypeEntriesDelta>,pub defaults:Option<OpcContentTypeEntriesDelta>}
 #[derive(Default)]pub struct OpcContentTypeEntriesDelta{pub inserted:Vec<OpcContentTypeInsertion>,pub modified:Vec<OpcContentTypeModification>,pub removed:Vec<OpcContentTypeRemoval>}
 pub struct OpcContentTypeInsertion{pub index:usize,pub row:OpcContentTypeRow} pub struct OpcContentTypeModification{pub id:String,pub patch:OpcContentTypePatch} pub struct OpcContentTypeRemoval{pub id:String,pub index:usize}
 pub struct OpcContentTypePatch{pub content_type:Option<String>}pub struct OpcContentTypeRow{pub name:String,pub content_type:String}
}}
'''
base=next(Path("✏️s").rglob("content-type-text.rs")).parent
s+='\n#[path="'+str((base/"content-type-text.rs").resolve())+'"] mod text_owner;pub use text_owner::*;\n#[path="'+str((base/"content-type-frame.rs").resolve())+'"] mod frame;use frame::*;\n'
leaf=next(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx").rglob("📇set-content-type/🦀️.rs")).read_text()
a=leaf.index("impl semio_s_artifact_stdio_xlsx_base_retained_store::ContentTypeInverseMutation")
b=leaf.index("\nimpl protocol::MutationKind",a)
s+="\nmod remove_content_type{pub(crate) use crate::RemoveContentType;}\n"+leaf[a:b].replace("semio_s_artifact_stdio_xlsx_base_retained_store::ContentTypeInverseMutation","ContentTypeInverseMutation")
s+=r'''

fn staged(source:RetainedCloneRef<'_,String>)->Option<ContentTypeStagedText>{let mut text=Some(source.get().clone());let mut owner=None;ContentTypeStagedText::receive(source,&mut text,&mut owner,&mut effect(usize::MAX,1,9)).unwrap();let owner_ref=owner.as_mut().unwrap();for _ in 0..source.get().len()+1{owner_ref.advance(source,&mut effect(usize::MAX,1,9)).unwrap();}assert!(owner_ref.is_ready());owner}
fn main(){
 for mode in 0..4{
 let mut snapshot=XlsxSnapshot{opc:Opc::default()};if mode!=0{snapshot.opc.content_types.defaults.push(("xml".into(),if mode==3{"new"}else{"old"}.into()));}
 let mutation=if mode==2{XlsxMutation::RemoveContentType(RemoveContentType{is_override:false,name:"xml".into()})}else{XlsxMutation::SetContentType(SetContentType{is_override:false,name:"xml".into(),content_type:"new".into(),index:None})};
 let mr=RetainedCloneRef{value:&mutation,id:(1,2,3,4)};let sr=RetainedCloneRef{value:&snapshot,id:(1,5,6,7)};let mut selection=None;StoreContentTypeSelection::receive(mr,sr,&mut selection,&mut effect(usize::MAX,1,9)).unwrap();let sel=selection.as_mut().unwrap();for _ in 0..100{let(_,w)=sel.next_demand(1).unwrap();if w==0{break}sel.advance(mr,sr,1,&mut effect(usize::MAX,w,9)).result.unwrap();}
 let fields=mutation.content_type_fields().unwrap();let name=RetainedCloneRef{value:fields.name,id:(1,2,8,1)};let value=if mode==3{None}else{fields.value.map(|v|RetainedCloneRef{value:v,id:(1,2,8,2)})};let prev=snapshot.opc.content_types.defaults.first().map(|v|RetainedCloneRef{value:&v.1,id:(1,5,8,3)});
 let mut inputs=ContentTypeFrameInputs{forward_name:if mode==3{None}else{staged(name)},forward_value:value.and_then(staged),inverse_name:staged(name),inverse_value:prev.and_then(staged),inserted:Vec::with_capacity(1),modified:Vec::with_capacity(1),removed:Vec::with_capacity(1),inverse:Vec::with_capacity(1)};
 let mut diff=None;let mut inverse=None;let(q,w)=content_type_frame_quote::<XlsxMutation>();
 let source=||ContentTypeFrameSources{name,value,previous:prev};frame_content_type(sel,mr,sr,source(),&mut inputs,&mut diff,&mut inverse,&mut effect(q.copy_bytes-1,w,9)).unwrap();assert!(diff.is_none()&&inputs.inverse_name.is_some());frame_content_type(sel,mr,sr,source(),&mut inputs,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w-1,9)).unwrap();assert!(diff.is_none()&&inputs.inverse_name.is_some());let wrong=RetainedCloneRef{value:name.get(),id:(8,2,8,1)};assert!(frame_content_type(sel,mr,sr,ContentTypeFrameSources{name:wrong,value,previous:prev},&mut inputs,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w,9)).is_err());assert!(frame_content_type(sel,mr,sr,source(),&mut inputs,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w,10)).is_err());assert!(inputs.inverse_name.is_some());
 frame_content_type(sel,mr,sr,source(),&mut inputs,&mut diff,&mut inverse,&mut effect(q.copy_bytes,w,9)).unwrap();let patch=diff.unwrap();let inv=inverse.unwrap().pop().unwrap();if mode==3{assert!(patch.opc.is_none()&&patch.xml_parts.is_none());let XlsxMutation::SetContentType(v)=inv else{panic!()};assert_eq!(v.content_type,"new");assert_eq!(v.index,Some(0));}else{let rows=patch.opc.unwrap().content_types.unwrap().defaults.unwrap();match mode{0=>{assert_eq!(rows.inserted[0].row.name,"xml");assert_eq!(rows.inserted[0].row.content_type,"new");assert!(matches!(inv,XlsxMutation::RemoveContentType(_)));},1=>{assert_eq!(rows.modified[0].id,"xml");assert_eq!(rows.modified[0].patch.content_type.as_deref(),Some("new"));let XlsxMutation::SetContentType(v)=inv else{panic!()};assert_eq!(v.content_type,"old");assert_eq!(v.index,Some(0));},_=>{assert_eq!(rows.removed[0].id,"xml");assert_eq!(rows.removed[0].index,0);let XlsxMutation::SetContentType(v)=inv else{panic!()};assert_eq!(v.content_type,"old");assert_eq!(v.index,Some(0));}}}
 StoreContentTypeSelection::retire(&mut selection,&mut effect(usize::MAX,1,9)).unwrap();
 }
}
'''
with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:
 src=Path(d)/"law.rs";exe=Path(d)/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True);subprocess.run([str(exe)],check=True)
print("actual source-bound frame publishes insert/update/remove and exact inverse")
