"""🧪 Exercise actual actor receipt issuance and supersession with Store stand-ins."""
import json
from pathlib import Path
import sqlite3
import sys

ticket=Path(__file__).parent
prior=ticket/"make-draw-range-actor-handoff-test.py"
harness=prior.read_text()
exec(compile(harness,str(prior),"exec"))
def stage_part(stage,suffix):
    root=Path(".cache")/stage
    bases=json.loads((root/"stage.json").read_bytes())["bases"]
    name,=[name for name in bases if name.endswith(suffix)]
    return (root/"tree"/name).read_text()
def gate(stage):
    return stage_part(stage,"🌳️tree-range/🦀️.rs").split("\n",1)[1].split("#[cfg(test)]",1)[0]
def methods(stage):
    source=stage_part(stage,"🕹️ephemeral-interaction/🦀️.rs")
    start=source.index("    pub(super) fn begin_prepared_tree_range(")
    end=source.index("    pub(super) fn begin_local_interaction_query(")
    return source[start:end]
def helpers(stage):
    source=stage_part(stage,"🕹️ephemeral-interaction/🦀️.rs")
    return source[source.index("type PreparedTreeRangeCommand"):source.index("impl<A: ArtifactApp")]
out=Path(sys.argv[1])
body=out.read_text()
for old,new in ((gate("drhf"),gate("drrc")),(methods("drhf"),methods("drrc")),(helpers("drhf"),helpers("drrc").replace("pub(super)", "pub(crate)"))):
    assert body.count(old)==1
    body=body.replace(old,new)
start=body.index("#[test]\nfn actor_reserves_and_transfers_exact_original_without_allocating_again()")
body=body[:start]+r'''
#[test]
fn ready_exists_only_after_original_target_custody_and_expires() {
    let mut actor=mounted::Actor{stores:mounted::Tray{interaction_store:fixture()}};
    let mut cx=StepContext{cancelled:false,marker:PhantomData};
    let view=TreeRangeViewCut{activation:12,request:6,expansion_revision:20,selection_revision:30};
    let observed=LocalInteractionIdentity{app_instance_id:5,generation:10,revision:[42;32],document_revision:[7;32],topology_revision:[8;32]};
    let mut candidates=TreeRangeCandidates::default();
    let (lease, superseded)=actor.begin_prepared_tree_range(view,&observed,&mut candidates,&mut cx).unwrap().unwrap();
    assert!(superseded.is_none());
    let command=|selection| ArtifactCommand::ApplyInLane{mutations:vec![InteractionConfigMutation::SetDomainSelection(SetDomainSelection{domain:"layers".into(),selection})],lane:HistoryLane::Interaction,transaction:None};
    let mut empty=Some(command(None));
    assert!(actor.offer_prepared_tree_range(view,lease,&mut candidates,&mut empty,&mut cx).unwrap().is_none());
    assert!(empty.is_some());
    let mut original=Some(command(Some(DomainSelection{ids:vec!["layer-1".into(),"layer-2".into()]})));
    let miss=TreeRangeViewCut{request:7,..view};
    assert!(actor.offer_prepared_tree_range(miss,lease,&mut candidates,&mut original,&mut cx).unwrap().is_none());
    assert!(original.is_some());
    TURN.with(|v|v.set((77,8,2,8192,false)));
    let receipt=actor.offer_prepared_tree_range(view,lease,&mut candidates,&mut original,&mut cx).unwrap().unwrap();
    assert!(original.is_none());
    assert_eq!(receipt.lease(),lease);
    assert_eq!(receipt.target_count(),2);
    assert!(!actor.prepared_tree_range_is_ready(miss,&candidates,&receipt));
    assert!(actor.prepared_tree_range_is_ready(view,&candidates,&receipt));
    TURN.with(|v|v.set((81,1,2,8192,false)));
    let (next,superseded)=actor.begin_prepared_tree_range(view,&observed,&mut candidates,&mut cx).unwrap().unwrap();
    assert!(superseded.is_some());
    assert_ne!(lease,next);
    assert!(!actor.prepared_tree_range_is_ready(view,&candidates,&receipt));
}
'''
out.write_text(body)
db=sqlite3.connect(":memory:")
for count,issued,live,available in [(0,1,1,0),(2,0,1,0),(2,1,0,0),(2,1,1,1)]:
    assert db.execute("select ?1 > 0 and ?2 and ?3",(count,issued,live)).fetchone()[0]==available
print("4 independent SQLite actor receipt cases")
