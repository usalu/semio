"""🧪 Store-issued numeric removal selection and paid source custody."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove-decision.py'));s=prior['s']
s=s.replace('extern crate self as semio_framework_value;', 'extern crate self as semio_framework_value; extern crate self as semio_s_artifact_stdio_xlsx_base_retained_inverse;')
s=s.replace('use source::{StoreCellSource,StoreCellSource as Cursor,StoreCellSourceStatus as Status};','pub use source::StoreCellSourceStatus; use source::{StoreCellSource,StoreCellSource as Cursor,StoreCellSourceStatus as Status};')
source=next(Path('✏️s').rglob('↩️retained-inverse/remove-source.rs')).read_text().replace('//!','//',1)
marker='fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode'
extra=r"""
fn selection(source:RetainedCloneRef<'_,Remove>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,expected:&str){
 use owner::{StoreNumericRemovalSource as Owner,StoreNumericRemovalStep as Step};
 for cut in [0,1,2,10,50,100,100000]{let mut state=None;let birth=Owner::receive_demand();Owner::receive(source,snapshot,&mut state,&mut effect(birth.copy_bytes,0)).unwrap();assert!(state.is_none());Owner::receive(source,snapshot,&mut state,&mut effect(birth.copy_bytes,1)).unwrap();let mut turn=0;let mut result=None;
  loop{let owner=state.as_mut().unwrap();let(q,w)=owner.demand::<Remove>(1024).unwrap();assert_eq!(owner.advance(source,snapshot,1024,&mut effect(q.copy_bytes,w-1)).work,0);if turn==cut{break}
   let result_step=owner.advance(source,snapshot,1024,&mut effect(q.copy_bytes,w));assert!(result_step.work<=w as u128);
   match result_step.result.unwrap(){Step::Progress(p)=>assert!(p.copied_bytes<=q.copy_bytes),Step::NeedWork(_,n)=>panic!("unexpected need work {}",n),Step::Ready(p)=>{assert!(p.copied_bytes<=q.copy_bytes);result=Some(true);break},Step::Refused(p)=>{assert!(p.copied_bytes<=q.copy_bytes);result=Some(false);break}}turn+=1;
  }
  if let Some(accepted)=result{assert_eq!(accepted,expected=="ready");let owner=state.as_ref().unwrap();if accepted{let(q,w)=Owner::projection_demand::<Remove>(true).unwrap();assert!(owner.project(source,snapshot,&mut effect(q.copy_bytes,w-1)).result.unwrap().is_none());let(projected,_)=owner.project(source,snapshot,&mut effect(q.copy_bytes,w)).result.unwrap().unwrap();assert!(owner.proof().unwrap().site(projected.mutation,projected.address,projected.root,projected.node).is_some());}}
  let owner=state.as_mut().unwrap();owner.begin_close(&mut effect(usize::MAX,0)).unwrap();owner.begin_close(&mut effect(usize::MAX,1)).unwrap();assert!(owner.demand::<Remove>(1024).is_err());
  for _ in 0..32{let q=owner.close_demand().unwrap();let step=owner.close(&mut effect(q.copy_bytes,1)).result.unwrap();if matches!(step,RetainedCloneStep::Complete(_)){break}}
  assert!(owner.terminal_is_empty());Owner::retire(&mut state,&mut effect(birth.copy_bytes,1)).unwrap();assert!(state.is_none());if result.is_some(){break}
 }
}
"""
assert marker in s;s=s.replace(marker,'mod owner {'+source+'}\n'+extra+marker,1)
needle=' let mut location=None;Cursor::receive(issued,address,&mut location'
assert needle in s;s=s.replace(needle,' selection(source,issued,expected); let stale=Remove{address:XlsxWorksheetAddress{part_path:original.address.part_path.clone(),local_name:original.address.local_name.clone(),namespace_uri:original.address.namespace_uri.clone(),node_path:original.address.node_path.clone(),revision:if original.address.revision.starts_with("0"){format!("1{}",&original.address.revision[1..])}else{format!("0{}",&original.address.revision[1..])}},keep_row}; selection(RetainedCloneRef{value:&stale,identity:(88,0,0,0)},issued,"stale");'+needle,1)
with tempfile.TemporaryDirectory(prefix='numeric-removal-source-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=60)
print('Store-issued removal source and proof pass paid source, refusal and cancellation cuts')
