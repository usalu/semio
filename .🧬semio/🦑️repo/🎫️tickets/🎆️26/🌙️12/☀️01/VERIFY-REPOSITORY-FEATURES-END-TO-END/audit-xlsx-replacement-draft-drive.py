"""🧪 Exercise actual draft reply scope with same-action projection recovery."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-set-cell-projection-replay.py"
scope={"__file__":str(fixture),"__name__":"draft_drive_fixture"}
exec(compile(fixture.read_text().split("\nlaw=r",1)[0],str(fixture),"exec"),scope)
support=scope["support"]
support=support.replace("#[derive(Clone,Copy,Default)] struct RetainedCloneProgress","#[derive(Clone,Copy,Default,PartialEq,Eq)] struct RetainedCloneProgress")
support=support.replace("maximum_capacity_bytes:usize }","maximum_capacity_bytes:usize, maximum_copy_bytes:usize }")
support=support.replace("fn grant(&self)->RetirementDemand{self.granted}","fn grant(&self)->RetirementDemand{let mut g=self.granted;g.maximum_copy_bytes=g.copy_bytes;g}")
support=support.replace("fn actual(&mut self)->&mut Option<usize>{self.actual}","""fn actual(&mut self)->&mut Option<usize>{self.actual}
fn nested_within(&mut self,mut grant:RetirementDemand,maximum:u64)->RetainedAllocationEffect<'_>{grant.copy_bytes=grant.maximum_copy_bytes;RetainedAllocationEffect{granted:grant,remaining:maximum,work:self.work,source:self.source,actual:self.actual}}
""")
support=support.replace("assert!(self.awaiting&&!self.closing&&effect.performed(1).unwrap()); self.awaiting=false;","assert!(self.awaiting&&!self.closing); self.awaiting=false;")
start=support.index("pub struct Reply<'r>")
end=support.index("#[derive(Default)] pub struct Flight",start)
support=support[:start]+r'''
pub struct Reply<'r>{progress:bool,slot:Option<std::rc::Rc<std::cell::RefCell<Option<Result<RetainedCloneStep,ValueError>>>>>,marker:std::marker::PhantomData<&'r ()>}
pub type Done<'r>=Option<Result<RetainedCloneStep,ValueError>>;
impl Reply<'_>{
 fn new()->Self{Self{progress:false,slot:None,marker:Default::default()}}
 fn progress(mut self)->Self{self.progress=true;self}
 fn complete(self,value:Result<RetainedCloneStep,ValueError>)->Done<'static>{
  let result=value.map(|step|if self.progress{RetainedCloneStep::Progress(step.progress())}else{step});
  if let Some(slot)=self.slot{*slot.borrow_mut()=Some(result);}
  Some(result)
 }
 fn scope_mapped<'a,K:Copy+Eq,F:FnMut(Result<RetainedCloneStep,ValueError>)->Result<RetainedCloneStep,ValueError>>(self,resident:&'a mut Option<K>,key:K,map:F)->Result<Scope<'a,K,F>,ValueError>{
  if resident.is_some_and(|v|v!=key){return Err(ValueError("wrong receipt"))}*resident=Some(key);
  Ok(Scope{resident,slot:Default::default(),map})
 }
}
struct Scope<'a,K,F>{resident:&'a mut Option<K>,slot:std::rc::Rc<std::cell::RefCell<Option<Result<RetainedCloneStep,ValueError>>>>,map:F}
impl<K,F:FnMut(Result<RetainedCloneStep,ValueError>)->Result<RetainedCloneStep,ValueError>> Scope<'_,K,F>{
 fn borrow(&mut self)->Result<Reply<'_>,ValueError>{Ok(Reply{progress:false,slot:Some(self.slot.clone()),marker:Default::default()})}
 fn forwarded(mut self)->Done<'static>{let result=self.slot.borrow_mut().take();if let Some(value)=result{*self.resident=None;Some((self.map)(value))}else{None}}
}
''' + support[end:]
support += """
pub use root_selection::RootSelection;
pub use replay::{SetCellProjectionReceipt,SelectedCellProjectionReceipt,SelectedCellProjection,set_cell_projection_action_quote,project_set_cell_action,recover_set_cell_action,selected_cell_projection_action_quote,project_selected_cell_action,recover_selected_cell_action,quote_replacement_draft_from_roots};
pub use draft::ReplacementDraftInput;
"""
checks=scope["scope"]["scope"]["checks"].replace("use draft::{ReplacementDraftSources,StoreReplacementDraft};","use draft::ReplacementDraftSources; pub use draft::StoreReplacementDraft;")
root=scope["scope"]["sample"]["edition"].parent/"🧳️retained-store/draft-drive.rs"
mounts=scope["mounts"]+f'\n#[path="{root.resolve()}"] mod driver;'
glue=scope["glue"]
law=r"""
fn main(){
 for authored in [false,true] {
  let snapshot_value=XlsxSnapshot{root: ROOT};
  let mutation=AuthoredDraft{address:XlsxCellAddress{part_path:"xl/sheet.xml".into(),node_path:vec![0,0,0],namespace_uri:NS.into()},value:XlsxCellValue::Number(9.0),node:if authored {Some(NODE)}else{None}};
  let snapshot=Ref{value:&snapshot_value,id:2};let source=Ref{value:&mutation,id:3};let mut used=0;let mut actual=None;let mut root=None;
  let(q,w)=RootSelection::receive_quote::<AuthoredDraft>().unwrap();
  RootSelection::receive(source,snapshot,&mut root,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
  let selected=root.as_mut().unwrap();
  for _ in 0..400 {
   if selected.selected().is_some(){break}
   let(q,w)=selected.advance_quote::<AuthoredDraft>(128).unwrap();
   if let root_selection::RootSelectionStep::Refused(_,why)=selected.advance(source,snapshot,128,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap(){panic!("{}",why)}
  }
  assert!(selected.selected().is_some());
  let(q,w)=selected.sources_quote::<AuthoredDraft>().unwrap();
  let (sources,_)=selected.sources(source,snapshot,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
  let selection=selected.selected().unwrap();let mut draft=None;
  if let ReplacementSelectionSources::Authored(input)=sources {
   let eq=StoreReplacementEquality;let quoted=replay::quote_replacement_equality_from_roots(selection,snapshot,source,&eq,4096,4096).unwrap();
   let(q,w)=selection::StoreReplacementSelection::original_node_quote().unwrap();let (original,_)=selection.original_node(snapshot,input,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
   let direct=eq.advance_quote(original,input.node,4096,4096).unwrap();assert_eq!((quoted.0.copy_bytes,quoted.1),(direct.0.copy_bytes,direct.1));
  }
  match sources {
   ReplacementSelectionSources::Authored(input)=>{let q=StoreReplacementDraft::receive_demand();let w=StoreReplacementDraft::receive_work().unwrap();selection.start_draft(snapshot,input,&mut draft,&mut issued(&mut used,&mut actual,q,w)).unwrap();}
   ReplacementSelectionSources::Reconstructed(input)=>{
    let(q,w)=selection::StoreReplacementSelection::numeric_layout_quote().unwrap();
    let (layout,_)=selection.numeric_layout(snapshot,input,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();let mut layout=Some(layout);
    let(q,w)=selection::StoreReplacementSelection::numeric_draft_sources_quote().unwrap();
    let (input,_)=selection.numeric_draft_sources(snapshot,input,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
    let(q,w)=StoreReplacementDraft::receive_numeric_quote().unwrap();
    StoreReplacementDraft::receive_numeric(input,&mut layout,&mut draft,&mut issued(&mut used,&mut actual,q,w)).unwrap();
   }
  }
  let mut draft=draft.unwrap();let mut drive=driver::ReplacementDraftDrive::default();
  let mut pending_quote=None;
  for action in 71..171 {
   actual=None;let(q,w)=drive.quote(selected,snapshot,source,&draft,4096,4096).unwrap();
   RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(action));
   let turn=drive.advance_into(selected,snapshot,source,&mut draft,4096,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap();
   if turn.is_none(){pending_quote=Some((q,action));break;}
  }
  let(q,action)=pending_quote.expect("draft must suspend");assert!(drive.pending());let before=used;
  assert!(draft.begin_close_paid(&mut issued(&mut used,&mut actual,q,1)).result.is_err());
  RECOVER.with(|v|v.set(false));assert!(drive.advance_into(selected,snapshot,source,&mut draft,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).is_err());
  RECOVER.with(|v|v.set(true));ACTION.with(|v|v.set(action+1));
  assert!(drive.advance_into(selected,snapshot,source,&mut draft,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).is_err());
  ACTION.with(|v|v.set(action));let result=drive.advance_into(selected,snapshot,source,&mut draft,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).unwrap();
  assert!(result.is_some()&&!drive.pending());assert_eq!(used,before);
  RECOVER.with(|v|v.set(false));actual=None;
  draft.begin_close_paid(&mut issued(&mut used,&mut actual,q,1)).result.unwrap();
  for _ in 0..200 {if draft.terminal_is_empty(){break}let(d,w)=draft.close_quote(4096).unwrap();actual=None;draft.close_into(None,4096,&mut issued(&mut used,&mut actual,d,w),Reply::new(),false).unwrap().unwrap().unwrap();}
  assert!(draft.terminal_is_empty());
  for _ in 0..20 {if selected.terminal_is_empty(){break}let(d,w)=selected.close_quote().unwrap();selected.close(&mut issued(&mut used,&mut actual,d,w)).unwrap();}
  assert!(selected.terminal_is_empty());let q=RootSelection::custody_demand();RootSelection::retire(&mut root,&mut issued(&mut used,&mut actual,q,1)).unwrap();
 }
}
""".replace("ROOT",scope["scope"]["encode"](scope["scope"]["root"])).replace("NODE",scope["node"])
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+checks+glue+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual draft scope: both source modes, exact pending action and zero-Work recovery passed")
