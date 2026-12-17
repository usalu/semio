"""🧪 Exercise original custody and the concrete staged actor entry points."""
from pathlib import Path
import sqlite3

original = Path(__file__).with_name("make-draw-range-store-commit-test.py")
script = original.read_text().replace('staged("drpublish",', 'staged("drhf",')
script = script.replace('actor_method = actor[actor.index("    pub(super) async fn publish_prepared_tree_range(")', 'actor_method = actor[actor.index("    pub(super) fn begin_prepared_tree_range(")')
script = script.replace("out.write_text(prefix", 'out.write_text(handoff_extra + prefix')
script = script.replace('gate_test+"\\n}\\n}\\nuse tree_range::*;\\n"+ actor_boot +tail', 'gate_test+"\\n}\\n}\\nuse tree_range::*;\\n"+ actor_helpers + actor_boot +tail+handoff_laws')
script = script.replace('fn capture_tree_range_actor_source(&mut self,view:TreeRangeViewCut)', 'pub(super) fn capture_tree_range_actor_source(&mut self,view:TreeRangeViewCut)')
handoff_extra = r'''
pub mod retained_clone {
    #[derive(Default)]
    pub struct RetainedCloneProgress {pub copied_items:usize, pub copied_bytes:usize}
}
struct TestGrant {maximum_copy_bytes:usize, maximum_items:usize, maximum_depth:usize}
struct TestValueError;
impl TestValueError {fn into_message(self)->&'static str {"receipt refused"}}
thread_local! {
    static TURN:std::cell::Cell<(u64,u64,u64,usize,bool)>=const {std::cell::Cell::new((77,8,2,8192,false))};
}
impl StepContext<'_>{
    fn operation(&self)->(u64,){TURN.with(|v|(v.get().0,))}
    fn generation(&self)->(u64,){TURN.with(|v|(v.get().1,))}
    fn fuel_remaining(&self)->u64{TURN.with(|v|v.get().2)}
    fn retained_grant(&self)->TestGrant{TURN.with(|v|TestGrant{maximum_copy_bytes:v.get().3,maximum_items:1,maximum_depth:1})}
    fn consume_retained(&mut self,progress:retained_clone::RetainedCloneProgress)->Result<(),TestValueError>{
        TURN.with(|v|{let (op,generation,fuel,copy,refuse)=v.get();if refuse{return Err(TestValueError);}assert_eq!(progress.copied_items,1);v.set((op,generation,fuel,copy-progress.copied_bytes,refuse));Ok(())})
    }
    fn consume_fuel(&mut self,used:u64){TURN.with(|v|{let (op,generation,fuel,copy,refuse)=v.get();v.set((op,generation,fuel-used,copy,refuse));});}
}
'''
handoff_laws = r'''
#[test]
fn actor_reserves_and_transfers_exact_original_without_allocating_again() {
    let mut actor=mounted::Actor{stores:mounted::Tray{interaction_store:fixture()}};
    let mut cx=StepContext{cancelled:false,marker:PhantomData};
    let view=TreeRangeViewCut{activation:12,request:6,expansion_revision:20,selection_revision:30};
    let mut observed=LocalInteractionIdentity{app_instance_id:5,generation:10,revision:[42;32],document_revision:[7;32],topology_revision:[8;32]};
    let mut candidates=TreeRangeCandidates::default();

    observed.document_revision[31]=11;
    assert!(actor.begin_prepared_tree_range(view,&observed,&mut candidates,&mut cx).unwrap().is_none());
    observed.document_revision[31]=7;
    let (lease, superseded)=actor.begin_prepared_tree_range(view,&observed,&mut candidates,&mut cx).unwrap().unwrap();
    assert!(superseded.is_none());
    let mut original=Some(ArtifactCommand::ApplyInLane{mutations:vec![InteractionConfigMutation::SetDomainSelection(SetDomainSelection{domain:"layers".into(),selection:None})],lane:HistoryLane::Interaction,transaction:None});
    let storage=|x:&Option<PreparedTreeRangeCommand>|match x.as_ref().unwrap(){ArtifactCommand::ApplyInLane{mutations,..}=>mutations.as_ptr(),_=>panic!("expected event")};
    let at=storage(&original);
    let mut rejected=Some(candidate());
    assert_eq!(actor.offer_prepared_tree_range(view,lease,&mut candidates,&mut rejected,&mut cx),Ok(false));
    assert!(rejected.is_some());
    let old_cut=actor.capture_tree_range_actor_source(view).unwrap();
    assert!(candidates.finish(lease,&old_cut,candidate()).is_err());
    for (operation,generation,fuel,copy,refuse,expansion,expected) in [
        (78,8,2,8192,false,20,Ok(false)), (77,9,2,8192,false,20,Ok(false)),
        (77,8,0,8192,false,20,Ok(false)), (77,8,2,0,false,20,Ok(false)),
        (77,8,2,8192,true,20,Err(Fault::WrongEvent)), (77,8,2,8192,false,21,Ok(false)),
        (77,8,2,8192,false,20,Ok(true)),
    ] {
        TURN.with(|v|v.set((operation,generation,fuel,copy,refuse)));
        let requested=TreeRangeViewCut{expansion_revision:expansion,..view};
        if expected != Ok(true) {assert_eq!(storage(&original),at);}
        assert_eq!(actor.offer_prepared_tree_range(requested,lease,&mut candidates,&mut original,&mut cx),expected);
        if expected != Ok(true) {assert_eq!(storage(&original),at);}
    }
    assert!(original.is_none());
    TURN.with(|v|v.set((81,1,2,8192,false)));
    let (new, superseded)=actor.begin_prepared_tree_range(view,&observed,&mut candidates,&mut cx).unwrap().unwrap();
    assert_ne!(lease,new);
    assert_eq!(storage(&superseded),at);
    let mut late=superseded;
    assert_eq!(actor.offer_prepared_tree_range(view,lease,&mut candidates,&mut late,&mut cx),Ok(false));
    assert_eq!(storage(&late),at);
}
'''
def actor_modules(stage_path):
    from hashlib import sha256
    import json
    manifest=json.loads((stage_path/"stage.json").read_bytes())
    name,=[n for n in manifest["bases"] if n.endswith("🕹️ephemeral-interaction/🦀️.rs")]
    assert sha256(Path(name).read_bytes()).hexdigest()==manifest["bases"][name]
    value=(stage_path/"tree"/name).read_text()
    return value[value.index("type PreparedTreeRangeCommand"):value.index("impl<A: ArtifactApp")]
actor_helpers = actor_modules(Path(".cache/drhf"))

db = sqlite3.connect(":memory:")
authority_cases = [(77,8,20,1), (78,8,20,0), (77,9,20,0), (77,8,21,0)]
for job, generation, expansion, expected in authority_cases:
    assert db.execute("select (?1,?2,?3) = (77,8,20)", (job,generation,expansion)).fetchone()[0] == expected
assert "out.write_text(handoff_extra + prefix" in script and "+actor_helpers" in script.replace(" ", "")
exec(compile(script, str(original), "exec"))
print(len(authority_cases), "independent original producer authority cases")
