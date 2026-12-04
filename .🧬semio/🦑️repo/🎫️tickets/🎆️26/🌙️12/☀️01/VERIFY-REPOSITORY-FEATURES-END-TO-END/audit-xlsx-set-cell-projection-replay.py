"""🧪 Exercise paid SetCell projection replay against exact original action and source."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-root-selection.py"
scope={"__file__":str(fixture),"__name__":"projection_replay_fixture"}
exec(compile(fixture.read_text().split("\nlaw=r",1)[0],str(fixture),"exec"),scope)
support=scope["support"]
support=support.replace("mod retained_clone {","""mod retained_clone {
#[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalEffectInvocationIdentity(pub u64);
#[derive(Clone,Copy,PartialEq,Eq)] pub enum OriginalEffectCallbackMode{Receive,Recover}
pub struct Invocation { pub id:OriginalEffectInvocationIdentity, pub mode:OriginalEffectCallbackMode }
impl Invocation { pub fn identity(&self)->OriginalEffectInvocationIdentity{self.id} pub fn mode(&self)->OriginalEffectCallbackMode{self.mode} }
""")
support+="""
use std::cell::Cell;
thread_local! {static ACTION:Cell<u64>=Cell::new(1);static RECOVER:Cell<bool>=Cell::new(false);}
impl RetainedAllocationEffect<'_>{
 fn invocation(&self)->Option<retained_clone::Invocation>{
  Some(retained_clone::Invocation{id:retained_clone::OriginalEffectInvocationIdentity(ACTION.with(Cell::get)),mode:if RECOVER.with(Cell::get){retained_clone::OriginalEffectCallbackMode::Recover}else{retained_clone::OriginalEffectCallbackMode::Receive}})
 }
}
use issuing as replacement_source;
pub struct StoreReplacementEquality;
impl StoreReplacementEquality{fn advance_quote(&self,left:Ref<'_,XmlNode>,right:Ref<'_,XmlNode>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:body.min(left.id as usize+right.id as usize),depth:1,..Default::default()},maximum.min(7)))}}
use selection as replacement_selection;
"""
root=scope["sample"]["edition"]
mounts=scope["mounts"]+f'\n#[path="{(root/"replacement-source-replay.rs").resolve()}"] mod replay;'
glue=scope["scope"]["glue"].replace("use selection::{StoreReplacementSelection as Selection,ReplacementSelectionStep,ReplacementSelectionSources};","pub use selection::{ReplacementSelectionStep,ReplacementSelectionSources};\nuse selection::StoreReplacementSelection as Selection;")
glue=glue.replace("impl StoreCellSource {", '''impl StoreCellSource {
    fn reborrow_node<'a>(&self,snapshot:Ref<'a,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>)->Result<Ref<'a,XmlNode>,ValueError>{
        snapshot.try_project(0,|doc|{let mut n=&doc.root;for i in self.0.path {let XmlNode::Element{children,..}=n else {return Err(ValueError("node"));};n=&children[i];}Ok(n)})
    }
''')
glue=glue.replace("let (quote,work)=draft.demand(input,4096,4096).unwrap();","let (quote,work)=draft.demand(input,4096,4096).unwrap();let derived=replay::quote_replacement_draft_from_roots(owner,snapshot,Ref{value:&mutation,id:3},&draft,4096,4096).unwrap();assert_eq!((derived.0.copy_bytes,derived.1),(quote.copy_bytes,work));")
glue=glue.replace("let (quote,work)=Selection::original_node_quote().unwrap();", '''RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(71));
                    let (q,w)=replay::selected_cell_projection_action_quote(reconstructed).unwrap();
                    assert!(replay::project_selected_cell_action(owner,snapshot,original,&mut issued(&mut used,&mut actual,q,w-1)).result.unwrap().is_none());
                    let projected=replay::project_selected_cell_action(owner,snapshot,original,&mut issued(&mut used,&mut actual,q,w));
                    assert_eq!(projected.work,u128::from(w));
                    let (input,receipt,mark)=projected.result.unwrap().unwrap();
                    assert_eq!(mark.copied_bytes,q.copy_bytes);
                    assert_eq!(matches!(input,replay::SelectedCellProjection::Reconstructed(_)),reconstructed);
                    RECOVER.with(|v|v.set(true));let before=used;
                    let replayed=replay::recover_selected_cell_action(&receipt,owner,snapshot,original,&issued(&mut used,&mut actual,q,0)).unwrap();
                    assert_eq!(input.original().reference_identity(),replayed.original().reference_identity());
                    let foreign_snapshot=Ref{value:snapshot.value,id:99};
                    assert!(replay::recover_selected_cell_action(&receipt,owner,foreign_snapshot,original,&issued(&mut used,&mut actual,q,0)).is_err());
                    assert!(replay::recover_selected_cell_action(&receipt,owner,snapshot,foreign,&issued(&mut used,&mut actual,q,0)).is_err());
                    let mut another_dispatch=issued(&mut used,&mut actual,q,0);another_dispatch.source=Some(Turn(107));
                    assert!(replay::recover_selected_cell_action(&receipt,owner,snapshot,original,&another_dispatch).is_err());
                    ACTION.with(|v|v.set(72));assert!(replay::recover_selected_cell_action(&receipt,owner,snapshot,original,&issued(&mut used,&mut actual,q,0)).is_err());
                    ACTION.with(|v|v.set(71));RECOVER.with(|v|v.set(false));assert!(replay::recover_selected_cell_action(&receipt,owner,snapshot,original,&issued(&mut used,&mut actual,q,0)).is_err());
                    assert_eq!(used,before);
                    let (quote,work)=Selection::original_node_quote().unwrap();''')
node=scope["encode"](scope["node"])
law=r"""
fn main(){
 selection_case(ROOT,NODE,Some(7.0),true,&[0],0);
 selection_case(ROOT,NODE,Some(7.0),false,&[0],0);
 for authored in [false,true] {
  let mutation=AuthoredDraft{address:XlsxCellAddress{part_path:"sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()},value:XlsxCellValue::Number(9.0),node:if authored {Some(NODE)}else{None}};
  let draft=Ref{value:&mutation,id:3};let mut used=0;let mut actual=None;
  RECOVER.with(|v|v.set(false));
  let (q,w)=replay::set_cell_projection_action_quote::<AuthoredDraft>(authored).unwrap();
  assert!(replay::project_set_cell_action(draft,authored,&mut issued(&mut used,&mut actual,q,w-1)).result.unwrap().is_none());
  RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(71));
  let (fields,node,receipt,_) = replay::project_set_cell_action(draft,authored,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
  let ids=[fields.address().reference_identity(),fields.part_path().reference_identity(),fields.value().reference_identity()];
  let before=used;
  {let mut foreign=issued(&mut used,&mut actual,q,0);foreign.source=Some(Turn(8));RECOVER.with(|v|v.set(true));assert!(replay::recover_set_cell_action(&receipt,draft,&foreign).is_err());RECOVER.with(|v|v.set(false));}
  let exhausted=issued(&mut used,&mut actual,q,0);
  assert!(replay::recover_set_cell_action(&receipt,draft,&exhausted).is_err());
  RECOVER.with(|v|v.set(true));ACTION.with(|v|v.set(72));
  assert!(replay::recover_set_cell_action(&receipt,draft,&exhausted).is_err());
  ACTION.with(|v|v.set(71));
  let wrong=Ref{value:&mutation,id:99};
  assert!(replay::recover_set_cell_action(&receipt,wrong,&exhausted).is_err());
  let (again,after)=replay::recover_set_cell_action(&receipt,draft,&exhausted).unwrap();
  assert_eq!(ids,[again.address().reference_identity(),again.part_path().reference_identity(),again.value().reference_identity()]);
  assert_eq!(node.map(|n|n.node.reference_identity()),after.map(|n|n.node.reference_identity()));
  assert_eq!(used,before);
 }
}
""".replace("NODE",node).replace("ROOT",scope["encode"](scope["root"]))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["scope"]["checks"]+glue+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual SetCell projection replay: exhausted Work and wrong invocation, mode and source denial passed")
