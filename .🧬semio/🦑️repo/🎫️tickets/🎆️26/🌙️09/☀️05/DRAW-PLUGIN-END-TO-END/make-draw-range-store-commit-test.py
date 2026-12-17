"""🧪 Exercise actual staged Store methods and range handoff with an independent SQLite law."""

import hashlib
import json
from pathlib import Path
import sqlite3
import sys


def staged(stage, suffix):
    root = Path(".cache") / stage
    bases = json.loads((root / "stage.json").read_bytes())["bases"]
    name, = [name for name in bases if name.endswith(suffix)]
    assert hashlib.sha256(Path(name).read_bytes()).hexdigest() == bases[name] if bases[name] is not None else not Path(name).exists()
    return (root / "tree" / name).read_text()


store = staged("drstore", "dispatch-and-apply-batch/🦀️.rs")
methods = store[store.index("    pub async fn dispatch(&mut self, command:"):store.index("    pub async fn dispatch_apply_exact")]
actor = staged("drpublish", "🕹️ephemeral-interaction/🦀️.rs")
assert "self.capture_tree_range_actor_source(view)" in actor
assert 'mutations.as_slice(), [InteractionConfigMutation::SetDomainSelection(_)]' in actor
assert ".dispatch_at_live_root(command, generation, revision, identity)" in actor
gate = staged("drpublish", "🌳️tree-range/🦀️.rs").split("\n",1)[1].split("#[cfg(test)]",1)[0]
gate_test = staged("drpublish", "🌳️tree-range/🧪️tests/🦀️.rs")
actor_method = actor[actor.index("    pub(super) async fn publish_prepared_tree_range("):actor.index("    pub(super) fn begin_local_interaction_query(")]
leaf = staged("drdelta", "🎯️set-domain-selection/🦀️.rs")
cold = leaf[leaf.index("impl protocol::ColdMutationKind"):]
retirement = staged("drdelta", "♻️retirement/🦀️.rs")
assert "RetirementState { text: Some(edit.domain), selection: edit.selection, ..Default::default() }" in retirement
assert "factory_retire_framed(mutation, effect, reply, InteractionRetirement::mutation)" in retirement

prefix = r'''
use std::collections::BTreeMap;
use std::marker::PhantomData;
extern crate self as protocol;
extern crate self as semio_framework_value;
extern crate self as semio_plugin_interaction;
extern crate self as semio_plugin_ownership;
extern crate self as semio_framework_job;
extern crate self as semio_os_kernel;
extern crate self as store;
pub mod mutations {pub use super::InteractionConfigMutation;}
pub mod sdk_fault {pub fn plugin_sdk_fault(_: &str)->super::Fault{super::Fault::WrongEvent}}
pub mod os_store {pub mod store_schema {pub(crate) use crate::{ArtifactCommand,HistoryLane};}}
pub mod os_vcs {pub mod io {pub mod binary {pub mod entity_identity {pub mod control {pub(crate) use crate::EntityIdentityAuthority;}}}}}
#[derive(Debug,PartialEq,Eq)] pub enum Fault{WrongEvent,Store}
pub struct StepContext<'a>{ cancelled:bool, marker:PhantomData<&'a()> }
impl StepContext<'_>{fn is_cancelled(&self)->bool{self.cancelled} fn should_yield(&self)->bool{false}}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalInteractionIdentity {
    pub app_instance_id: u32, pub generation: u64,
    pub revision: [u8;32], pub document_revision: [u8;32], pub topology_revision: [u8;32],
}
pub struct ValueError;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainSelection{pub ids:Vec<String>}
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct InteractionState{pub selection:BTreeMap<String,DomainSelection>,pub hover:BTreeMap<String,usize>}
#[derive(Clone)]
pub struct SetDomainSelection {pub domain:String,pub selection:Option<DomainSelection>}
pub enum InteractionConfigMutation{SetDomainSelection(SetDomainSelection)}
#[derive(Clone)]
pub struct DomainEdit{pub domain:String,pub value:Option<DomainSelection>}
#[derive(Default)] pub struct InteractionStateDiff{pub selection:Vec<DomainEdit>}
pub struct MutationOutcome<T>(pub T);
impl<T> MutationOutcome<T>{fn new(value:T)->Self{Self(value)}}
pub trait ColdMutationKind<S,M>{
 fn diff(&self,base:&S)->MutationOutcome<InteractionStateDiff>;
 fn inverse(&self,base:&S)->Result<Vec<M>,ValueError>;
}

trait ColdMutation<P>{}
impl<P> ColdMutation<P> for InteractionConfigMutation{}
enum HistoryLane{Interaction,Document}
enum ArtifactCommand<M>{ ApplyInLane {mutations:Vec<M>,lane:HistoryLane,transaction:Option<usize>}, Ordinary(Vec<u8>) }
impl<M> ArtifactCommand<M> {
 async fn projection_cause(&self)->Option<u8>{Some(1)}
}
#[derive(Debug,PartialEq,Eq)]
enum VcsError{Report,AfterCommit}
impl VcsError {fn into_fault(self)->Fault{Fault::Store}}
struct EntityIdentityAuthority<'a>(PhantomData<&'a ()>);
#[derive(Debug,PartialEq,Eq)]
struct CommandReceipt{edit_ids:Vec<u64>,generation:u64,messages:Vec<u8>,worst:Option<u8>}
#[derive(Default)]
struct PendingCommandReport;
impl PendingCommandReport {
 fn take_receipt(&mut self, get:impl FnOnce()->Vec<u64>)->(Vec<u64>,Vec<u8>,Option<u8>){(get(),Vec::new(),None)}
}
#[derive(Default)]
struct Applied{edits:Vec<u64>}
impl Applied { fn len(&self)->usize{self.edits.len()} fn cloned_from(&self,i:usize)->Vec<u64>{self.edits[i..].to_vec()}}
#[derive(Default)]
struct Log{applied_edit_ids:Applied}
#[derive(Default)]
struct Cursor{last_projection_cause:Option<u8>}
#[derive(Default)]
struct Replay{pending_report:PendingCommandReport}

struct ArtifactStore<P,M>{
    generation:u64, digest:[u8;32], queued:Option<(u64,[u8;32])>, pumps:usize, dispatched:usize,
    report_failure:bool, flush_failure:bool, marker:PhantomData<(P,M)>,
    log:Log,cursor:Cursor,replay:Replay,
}
impl<P,M> ArtifactStore<P,M>{
 fn ensure_durable_group_idle(&self)->Result<(),VcsError>{Ok(())}
 async fn pump(&mut self)->Result<(),VcsError>{self.pumps+=1;if let Some((g,r))=self.queued.take(){self.generation=g;self.digest=r;}Ok(())}
 fn generation(&self)->u64{self.generation}
 fn generation_now(&self)->u64{self.generation}
 fn content_revision_now(&self)->[u8;32]{self.digest}
 fn replace_pending_report_retained(&mut self,report:PendingCommandReport)->Result<(),VcsError>{if self.report_failure{return Err(VcsError::Report);}self.replay.pending_report=report;Ok(())}
 async fn dispatch_inner(&mut self,command:ArtifactCommand<M>,_:&mut EntityIdentityAuthority<'_>)->Result<(),VcsError>{
    if let ArtifactCommand::Ordinary(input)=command {assert_eq!(input,&[4,5,6]);}
    self.dispatched+=1;self.generation+=1;self.log.applied_edit_ids.edits.push(self.generation);Ok(())
 }
 async fn flush_outbound(&self)->Result<(),VcsError>{if self.flush_failure{Err(VcsError::AfterCommit)}else{Ok(())}}
}
impl<P,M> ArtifactStore<P,M>{
'''
prefix = prefix.rsplit("impl<P,M> ArtifactStore<P,M>{",1)[0] + "impl<P,Mutation> ArtifactStore<P,Mutation>{\n"
tail = r'''
fn wait<T>(future:impl std::future::Future<Output=T>)->T {
 let mut f=std::pin::pin!(future);
 let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
 if let std::task::Poll::Ready(result)=f.as_mut().poll(&mut cx){result}else{panic!("stand-ins settle immediately")}
}
fn fixture()->ArtifactStore<(),InteractionConfigMutation>{
    ArtifactStore{generation:10,digest:[42;32],queued:None,pumps:0,dispatched:0,report_failure:false,flush_failure:false,marker:PhantomData,log:Log::default(),cursor:Cursor::default(),replay:Replay::default()}
}
fn candidate()->ArtifactCommand<InteractionConfigMutation>{ArtifactCommand::Ordinary(vec![4,5,6])}
#[test]
fn existing_app_dispatch_has_one_pump_and_one_receipt() {
 let mut s=fixture();
 let receipt=wait(s.dispatch(candidate(),&mut EntityIdentityAuthority(PhantomData))).unwrap();
 assert_eq!(receipt.generation,11);assert_eq!(s.pumps,1);assert_eq!(s.dispatched,1);
}
#[test]
fn stale_store_input_retains_the_original_candidate() {
 let mut s=fixture();let mut slot=Some(candidate());s.queued=Some((11,[42;32]));
 let ptr=|slot:&Option<ArtifactCommand<InteractionConfigMutation>>|{let Some(ArtifactCommand::Ordinary(bytes))=slot.as_ref()else{panic!("original command")};bytes.as_ptr()};
 let at=ptr(&slot);
 assert_eq!(wait(s.dispatch_at_live_root(&mut slot,10,[42;32],&mut EntityIdentityAuthority(PhantomData))),Ok(None));
 assert_eq!(s.dispatched,0);assert_eq!(ptr(&slot),at);
 let mut new=[42;32];new[31]=11;s.queued=Some((11,new));
 assert_eq!(wait(s.dispatch_at_live_root(&mut slot,11,[42;32],&mut EntityIdentityAuthority(PhantomData))),Ok(None));
 assert_eq!(s.dispatched,0);assert_eq!(ptr(&slot),at);
}
#[test]
fn report_refusal_is_retryable_and_outbound_failure_is_not() {
 let mut s=fixture();let mut slot=Some(candidate());s.report_failure=true;
 assert_eq!(wait(s.dispatch_at_live_root(&mut slot,10,[42;32],&mut EntityIdentityAuthority(PhantomData))),Err(VcsError::Report));
 assert!(slot.is_some());assert_eq!(s.dispatched,0);
 s.report_failure=false;s.flush_failure=true;
 assert_eq!(wait(s.dispatch_at_live_root(&mut slot,10,[42;32],&mut EntityIdentityAuthority(PhantomData))),Err(VcsError::AfterCommit));
 assert!(slot.is_none());assert_eq!(s.dispatched,1);
}
#[test]
fn range_slot_hands_one_mutation_to_guarded_store() {
 let mut s=fixture();
 let mut candidates=TreeRangeCandidates::default();let lease=candidates.begin(100u64).unwrap().0;
 assert!(candidates.finish(lease,&100,candidate()).is_ok());
 s.queued=Some((11,[42;32]));
 assert_eq!(wait(candidates.publish_with(lease,&100,async|slot|s.dispatch_at_live_root(slot,10,[42;32],&mut EntityIdentityAuthority(PhantomData)).await)),Ok(None));
 assert_eq!(s.dispatched,0);
 let committed=wait(candidates.publish_with(lease,&100,async|slot|s.dispatch_at_live_root(slot,11,[42;32],&mut EntityIdentityAuthority(PhantomData)).await)).unwrap();
 assert!(committed.is_some());assert_eq!(s.dispatched,1);
 assert_eq!(wait(candidates.publish_with::<(),()>(lease,&100,async|_|panic!("replay"))),Ok(None));
}
#[test]
fn sparse_event_and_inverse_touch_only_the_one_selection_domain() {
 let mut before=InteractionState::default();
 let original=DomainSelection{ids:vec!["old".into()]};
 before.selection.insert("layers".into(),original.clone());before.selection.insert("points".into(),original.clone());before.hover.insert("layers".into(),1);
 let write=SetDomainSelection{domain:"layers".into(),selection:Some(DomainSelection{ids:vec!["new".into()]})};
 let diff=write.diff(&before).0;
 assert_eq!(diff.selection.len(),1);assert_eq!(diff.selection[0].domain,"layers");
 let mut after=before.clone();
 for step in diff.selection {after.selection.insert(step.domain,step.value.unwrap());}
 assert_eq!(write.diff(&after).0.selection.len(),0);assert_eq!(after.hover,before.hover);assert_eq!(after.selection.get("points"),Some(&original));
 let mut inverse=write.inverse(&before).ok().unwrap();
 let InteractionConfigMutation::SetDomainSelection(restored)=inverse.pop().unwrap();
 assert_eq!(restored.diff(&after).0.selection[0].value,Some(original));
 let clear=SetDomainSelection{domain:"layers".into(),selection:None};
 assert_eq!(clear.diff(&after).0.selection[0].value,None);
}
'''
db=sqlite3.connect(":memory:")
cases = json.loads((Path(__file__).parent/"draw-range-store-at-commit-cases.json").read_bytes())
for row in cases:
    took=db.execute("select ?1 = ?2 and ?3 = ?4", (row["generation"],row["afterPumpGeneration"],row["revision"],row["afterPumpRevision"])).fetchone()[0]
    assert bool(took)==row["applied"]
    tail+='''
#[test]
fn law_%s(){
 let mut s=fixture();let mut slot=Some(candidate());s.queued=Some((%d,[%d;32]));
 let applied=wait(s.dispatch_at_live_root(&mut slot,%d,[%d;32],&mut EntityIdentityAuthority(PhantomData))).unwrap();
 assert_eq!(applied.is_some(),%s);
 assert_eq!(slot.is_none(),%s);
}
''' % (row["name"],row["afterPumpGeneration"],row["afterPumpRevision"],row["generation"],row["revision"],str(row["applied"]).lower(),str(row["applied"]).lower())
out=Path(sys.argv[1]);out.parent.mkdir(parents=True,exist_ok=True)
actor_boot = r'''
mod mounted {
    use super::*;
    pub(super) struct Tray {pub interaction_store:ArtifactStore<(),InteractionConfigMutation>}
    pub(super) struct Actor {pub stores:Tray}
    impl Actor {
        fn capture_tree_range_actor_source(&mut self,view:TreeRangeViewCut)->Option<TreeRangeActorSource>{
            Some(TreeRangeActorSource::from_actor_capture(LocalInteractionIdentity{
                app_instance_id:5,generation:self.stores.interaction_store.generation,revision:self.stores.interaction_store.digest,
                document_revision:[7;32],topology_revision:[8;32]},view))
        }
        ACTOR_METHOD
    }
    #[test]
    fn actual_actor_route_preserves_post_pump_stale_candidate_and_issues_only_the_local_selection_event(){
        let mut a=Actor{stores:Tray{interaction_store:fixture()}};
        let view=TreeRangeViewCut{activation:1,request:2,expansion_revision:3,selection_revision:4};
        let cut=a.capture_tree_range_actor_source(view).unwrap();
        let mut candidates=TreeRangeActorCandidates::default();let lease=candidates.begin(cut.clone()).unwrap().0;
        let command=ArtifactCommand::ApplyInLane{mutations:vec![InteractionConfigMutation::SetDomainSelection(SetDomainSelection{
            domain:"layers".into(),selection:Some(DomainSelection{ids:vec!["layer-a".into()]})})],
            lane:HistoryLane::Interaction,transaction:None};
        assert!(candidates.finish(lease,&cut,command).is_ok());
        let mut cx=StepContext{cancelled:true,marker:PhantomData};let mut identity=EntityIdentityAuthority(PhantomData);
        assert_eq!(wait(a.publish_prepared_tree_range(view,lease,&mut candidates,&mut identity,&mut cx)),Ok(false));
        assert_eq!(a.stores.interaction_store.pumps,0);
        cx.cancelled=false;
        a.stores.interaction_store.queued=Some((11,[42;32]));
        assert_eq!(wait(a.publish_prepared_tree_range(view,lease,&mut candidates,&mut identity,&mut cx)),Ok(false));
        assert_eq!(a.stores.interaction_store.dispatched,0);
        assert!(matches!(candidates.cancel(lease,&cut),Some(Some(ArtifactCommand::ApplyInLane{..}))));
        let current=a.capture_tree_range_actor_source(view).unwrap();
        let lease=candidates.begin(current.clone()).unwrap().0;
        let command=ArtifactCommand::ApplyInLane{mutations:vec![InteractionConfigMutation::SetDomainSelection(SetDomainSelection{domain:"layers".into(),selection:None})],lane:HistoryLane::Interaction,transaction:None};
        assert!(candidates.finish(lease,&current,command).is_ok());
        assert_eq!(wait(a.publish_prepared_tree_range(view,lease,&mut candidates,&mut identity,&mut cx)),Ok(true));
        assert_eq!(a.stores.interaction_store.dispatched,1);
        assert_eq!(wait(a.publish_prepared_tree_range(view,lease,&mut candidates,&mut identity,&mut cx)),Ok(false));
    }
}
'''.replace('ACTOR_METHOD',actor_method)
out.write_text(prefix+methods+"}\n"+cold+"\nmod tree_range {\n"+gate+"\nmod tests {\n"+gate_test+"\n}\n}\nuse tree_range::*;\n"+ actor_boot +tail)
print(len(cases),"independent SQLite Store cases")
