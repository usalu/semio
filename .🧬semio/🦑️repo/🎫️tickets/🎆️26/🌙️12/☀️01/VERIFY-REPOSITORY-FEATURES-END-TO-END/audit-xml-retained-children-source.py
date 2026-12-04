"""🧪 Exercise actual original-element children projection against shaped Source effects."""
import ast
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/retained-children-source.rs').resolve()
tree=ast.parse((ticket/'audit-xlsx-retained-part-index.py').read_text())
raw=next(n.value for n in ast.walk(tree) if isinstance(n,ast.Constant) and isinstance(n.value,str) and n.value.startswith('\n#![allow(dead_code'))
header=raw.split('#[path = "PROJECTION"] mod live;',1)[0]
law=r'''
pub enum XmlNode{Element{children:Vec<XmlNode>},Text}
#[path = "PROJECTION"] mod live;
fn effect(copy:usize,work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{copy,work,done:0,issued:1,p:PhantomData}}
fn main(){use retained_clone::*;use live::RetainedXmlChildrenSource as Owner;
 let parent=XmlNode::Element{children:vec![XmlNode::Text,XmlNode::Text]};let source=RetainedCloneRef{v:&parent,id:(7,0,&parent as *const _ as usize,0)};let mut witness=None;
 let mut denied=effect(Owner::birth_demand().copy_bytes,1);assert!(Owner::receive(source,&mut witness,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);
 let mut paid=effect(Owner::birth_demand().copy_bytes,2);assert!(Owner::receive(source,&mut witness,&mut paid).result.unwrap().is_some());
 let witness_ref=witness.as_ref().unwrap();let mut out=RetainedOwnedProjectionAdmission{value:None};let demand=witness_ref.demand(source,&out).unwrap();let work=witness_ref.work_demand(source,&out).unwrap();let mut reply=None;
 let mut short=effect(demand.copy_bytes-1,work);drop(witness_ref.admit_into(source,&mut out,&mut short,OriginalEffectReply{slot:&mut reply}).unwrap());assert!(matches!(reply.take(),Some(Ok(RetainedCloneStep::Progress(_)))));assert!(out.value.is_none());assert_eq!(short.done,0);
 let foreign=RetainedCloneRef{v:&parent,id:(8,0,&parent as *const _ as usize,0)};let mut paid=effect(demand.copy_bytes,work);drop(witness_ref.admit_into(foreign,&mut out,&mut paid,OriginalEffectReply{slot:&mut reply}).unwrap());assert!(reply.take().unwrap().is_err());assert!(out.value.is_none());assert_eq!(paid.done,1);
 let mut paid=effect(demand.copy_bytes,work);drop(witness_ref.admit_into(source,&mut out,&mut paid,OriginalEffectReply{slot:&mut reply}).unwrap());assert!(matches!(reply.take(),Some(Ok(RetainedCloneStep::Complete(_)))));assert_eq!(paid.done,work as u128);
 let selected=unsafe{out.value.unwrap().as_ref()};let XmlNode::Element{children}=source.get() else{panic!()};assert!(std::ptr::eq(selected,children));assert_eq!(selected.len(),2);
 let mut foreign_turn=effect(Owner::birth_demand().copy_bytes,2);foreign_turn.issued=2;assert!(Owner::retire(&mut witness,&mut foreign_turn).result.is_err());assert!(witness.is_some());
 out.value=None;let mut paid=effect(Owner::birth_demand().copy_bytes,2);assert!(Owner::retire(&mut witness,&mut paid).result.unwrap().is_some());assert!(witness.is_none());
 let text=XmlNode::Text;let text_source=RetainedCloneRef{v:&text,id:(9,0,&text as *const _ as usize,0)};let mut bad=None;assert!(Owner::receive(text_source,&mut bad,&mut effect(usize::MAX,2)).result.is_err());assert!(bad.is_none());
 println!("live original element projected its exact child vector; denial, foreign source and witness retirement passed shaped contracts");
}
'''.replace('PROJECTION',str(source))
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';src.write_text(header+law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
