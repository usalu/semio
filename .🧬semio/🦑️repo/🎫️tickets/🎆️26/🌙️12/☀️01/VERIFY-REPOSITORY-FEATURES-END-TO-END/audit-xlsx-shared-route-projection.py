"""🧪 Exercise paid SetCell projection against the actual classifier and bridge."""
import ast, subprocess, tempfile
from pathlib import Path
ticket = Path(__file__).parent
old = ast.parse((ticket / "audit-xlsx-shared-cell-route.py").read_text())
support = next(ast.literal_eval(n.value) for n in old.body if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "support" for t in n.targets))
support = support.replace("copy_bytes:usize,depth:usize", "copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize")
support = support.replace("RetirementDemand{copy_bytes:8,depth:1}", "RetirementDemand{copy_bytes:8,depth:1,..Default::default()}")
support = support.replace("pub struct RetainedWorkOutcome<T>", "pub struct RetainedWorkOutcome<T=RetainedCloneStep>")
support = support.replace(" pub fn retained_clone_grant_admits", " #[derive(Clone,Copy,PartialEq,Eq)]pub enum OriginalEffectCallbackMode{Receive,Recover} pub struct Invocation; impl Invocation{pub fn mode(&self)->OriginalEffectCallbackMode{OriginalEffectCallbackMode::Receive}} pub struct OriginalEffectReply<'a,T,E>{pub slot:&'a mut Option<Result<T,E>>} pub struct OriginalEffectReplyComplete<'a,T,E>(std::marker::PhantomData<&'a mut Option<Result<T,E>>>); impl<'a,T,E> OriginalEffectReply<'a,T,E>{pub fn complete(self,value:Result<T,E>)->OriginalEffectReplyComplete<'a,T,E>{*self.slot=Some(value);OriginalEffectReplyComplete(std::marker::PhantomData)}} pub fn retained_clone_grant_admits")
support += "\nimpl RetainedAllocationEffect<'_>{fn invocation(&self)->Option<retained_clone::Invocation>{Some(retained_clone::Invocation)}}\n"
extra = r'''
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_store;
pub use route::{SharedCellRoute,SharedCellRouteStep};
pub trait SetCellReplacementSource { fn address(&self)->&XlsxCellAddress; }
pub struct Fields<'a>{address:Ref<'a,XlsxCellAddress>}
impl<'a> Fields<'a>{pub fn address(&self)->Ref<'a,XlsxCellAddress>{self.address}}
pub fn set_cell_replacement_source_quote<M>()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:3,depth:1,..Default::default()},1))}
pub fn project_set_cell_replacement_sources<'a,M:SetCellReplacementSource>(m:Ref<'a,M>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(Fields<'a>,RetainedCloneProgress)>>{let before=e.performed_work();let result=if e.remaining_work_units().unwrap()<1||e.grant()<3{Ok(None)}else{e.performed(1).unwrap();Ok(Some((Fields{address:Ref{v:m.v.address(),id:m.id}},RetainedCloneProgress{copied_items:0,copied_bytes:3})))};RetainedWorkOutcome{result,work:e.performed_work()-before}}
struct Mutation{address:XlsxCellAddress}impl SetCellReplacementSource for Mutation{fn address(&self)->&XlsxCellAddress{&self.address}}
'''
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
route=(root/"🧬️schema/🧬️mutations/🧳️retained-store/shared-cell-route.rs").resolve()
bridge=(root/"✏️editor/🏭️store-preparation/shared-route.rs").resolve()
law=r'''
fn main(){let snapshot=XlsxSnapshot;let s=Ref{v:&snapshot,id:1};for kind in 0..4{let mutation=Mutation{address:XlsxCellAddress{kind}};let m=Ref{v:&mutation,id:2};let mut used=0;let mut slot=None;let(d,w)=bridge::quote::<Mutation>(None,8).unwrap();assert!(bridge::advance(&mut slot,s,m,8,&mut effect(&mut used,d,w-1,7)).result.unwrap().is_none());assert_eq!(used,0);assert!(matches!(bridge::advance(&mut slot,s,m,8,&mut effect(&mut used,d,w,7)).result.unwrap(),Some(SharedCellRouteStep::Progress(_))));let(d,w)=bridge::quote::<Mutation>(slot.as_ref(),8).unwrap();let before=used;assert!(bridge::advance(&mut slot,s,m,8,&mut effect(&mut used,d,w-1,7)).result.unwrap().is_none());assert_eq!(used,before);assert!(bridge::advance(&mut slot,s,m,8,&mut effect(&mut used,d,w,8)).result.is_err());let outcome=bridge::advance(&mut slot,s,m,8,&mut effect(&mut used,d,w,7)).result.unwrap().unwrap();assert!(matches!((kind,outcome),(0,SharedCellRouteStep::Other(_))|(1,SharedCellRouteStep::Shared(_))|(2,SharedCellRouteStep::Stale(_))|(3,SharedCellRouteStep::UnsupportedDepth(_))));while let Some(owner)=slot.as_ref(){let(d,w)=owner.close_quote();SharedCellRoute::close(&mut slot,&mut effect(&mut used,d,w,7)).result.unwrap();}}}
'''
law=law.replace("fn main(){","fn old_main(){",1)
law += r'''
fn selection_law(){use bridge::{SharedCellSelection as Selection,SharedCellSelectionChoice as Choice};use retained_clone::OriginalEffectReply;
 let snapshot=XlsxSnapshot;let s=Ref{v:&snapshot,id:1};
 for kind in 0..4{for cut in [0,1,16]{let mutation=Mutation{address:XlsxCellAddress{kind}};let m=Ref{v:&mutation,id:2};let mut used=0;let mut selected=None;let d=Selection::receive_demand();
  assert!(Selection::receive(s,m,&mut selected,&mut effect(&mut used,d,0,7)).result.unwrap().is_none());assert_eq!(used,0);
  Selection::receive(s,m,&mut selected,&mut effect(&mut used,d,1,7)).result.unwrap().unwrap();
  let(d,w)=selected.as_ref().unwrap().advance_quote::<Mutation>(10).unwrap();let before=used;let mut output=None;let reply=OriginalEffectReply{slot:&mut output};assert!(selected.as_mut().unwrap().advance_into(s,m,10,&mut effect(&mut used,d,w,8),reply,false).is_err());assert!(output.is_none());assert_eq!(used,before);let mut output=None;let reply=OriginalEffectReply{slot:&mut output};assert!(selected.as_mut().unwrap().advance_into(s,m,10,&mut effect(&mut used,d,w,7),reply,true).is_err());assert!(output.is_none());assert_eq!(used,before);
  assert_eq!(Selection::minimum_advance_work::<Mutation>().unwrap(),4);assert_eq!(selected.as_ref().unwrap().required_advance_work::<Mutation>().unwrap(),4);
  assert_eq!(selected.as_ref().unwrap().advance_quote::<Mutation>(3).unwrap().1,0);
  if cut==16{for _ in 0..2{let(d,w)=selected.as_ref().unwrap().advance_quote::<Mutation>(6).unwrap();assert!(w<=6&&w>0);let before=used;let mut output=None;let reply=OriginalEffectReply{slot:&mut output};selected.as_mut().unwrap().advance_into(s,m,6,&mut effect(&mut used,d,w,7),reply,false).unwrap();assert!(output.unwrap().unwrap().progress().copied_items<=1);assert!(used-before<=6);}assert_eq!(selected.as_ref().unwrap().required_advance_work::<Mutation>().unwrap(),8);assert_eq!(selected.as_ref().unwrap().advance_quote::<Mutation>(7).unwrap().1,0);}
  for _ in 0..cut{if selected.as_ref().unwrap().choice().is_some(){break}let(d,w)=selected.as_ref().unwrap().advance_quote::<Mutation>(10).unwrap();assert!(w<=10&&w>0);let before=used;let mut output=None;let reply=OriginalEffectReply{slot:&mut output};selected.as_mut().unwrap().advance_into(s,m,10,&mut effect(&mut used,d,w,7),reply,false).unwrap();assert!(output.unwrap().unwrap().progress().copied_items<=1);assert!(used-before<=10);}
  if cut==16{assert_eq!(selected.as_ref().unwrap().choice(),Some(match kind{0=>Choice::Other,1=>Choice::Shared,2=>Choice::Stale,_=>Choice::UnsupportedDepth}));}
  while let Some(owner)=selected.as_ref(){let(d,w)=owner.close_quote();let before=used;Selection::close(&mut selected,&mut effect(&mut used,d,w-1,7)).result.unwrap();assert_eq!(used,before);Selection::close(&mut selected,&mut effect(&mut used,d,w,7)).result.unwrap();}
 }}
}
fn main(){old_main();selection_law();}
'''
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+extra+f'\n#[path="{route}"] mod route;\n#[path="{bridge}"] mod bridge;\n'+law)
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=600)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Paid projection and exact shared classifier outcomes passed")
