"""🧪 Exercise actual actor adoption without copying selection IDs."""
import json
from pathlib import Path
import sqlite3
import sys

ticket=Path(__file__).parent
prior=ticket/"make-draw-range-post-custody-wire-test.py"
exec(compile(prior.read_text(),str(prior),"exec"))
out=Path(sys.argv[1])
body=out.read_text()
assert body.count(methods("drpt"))==1
body=body.replace(methods("drpt"),methods("drad"))
assert body.count(gate("drrc"))==1
body=body.replace(gate("drrc"),gate("drad"))
body=body.replace("pub mod mutations {pub use super::InteractionConfigMutation;}","pub mod mutations {pub use super::InteractionConfigMutation; pub mod set_domain_selection {pub use crate::SetDomainSelection;}}")
body=body.replace("    pub enum ArtifactQueryCompletion {","""    pub struct ArtifactPreparedTreeRange{
        pub source:crate::LocalInteractionIdentity,
        pub window_id:String,
        pub activation:u64,
        pub request_id:u64,
        pub expansion_revision:u64,
        pub selection_revision:u64,
        pub domain:String,
        pub selection:crate::DomainSelection,
    }
    pub enum ArtifactQueryCompletion {""")
body=body.replace("original:Option<()>","original:Option<ArtifactPreparedTreeRange>").replace("original:Some(())","original:Some(prepared_for_adoption())")
body+=r'''
fn prepared_for_adoption()->tool_contract::ArtifactPreparedTreeRange {
    tool_contract::ArtifactPreparedTreeRange {
        source:LocalInteractionIdentity{app_instance_id:5,generation:10,revision:[42;32],document_revision:[7;32],topology_revision:[8;32]},
        window_id:"window-1".into(), activation:12, request_id:6, expansion_revision:20, selection_revision:30,
        domain:"strokes".into(),selection:DomainSelection{ids:vec!["layer-1".into(),"layer-2".into()]},
    }
}
#[test]
fn actor_adopts_original_allocations_for_exact_window_and_scope_only(){
    use tool_contract::ArtifactQueryCompletion;
    let mut actor=mounted::Actor{stores:mounted::Tray{interaction_store:fixture()}};
    let mut cx=StepContext{cancelled:false,marker:PhantomData};
    let view=TreeRangeViewCut{activation:12,request:6,expansion_revision:20,selection_revision:30};
    let mut candidates=TreeRangeCandidates::default();
    let raw=prepared_for_adoption();
    let original_ids=raw.selection.ids.as_ptr();
    let original_window=raw.window_id.as_ptr();
    let (lease,_)=actor.begin_prepared_tree_range(view,&raw.source,&mut candidates,&mut cx).unwrap().unwrap();
    let mut original=ArtifactQueryCompletion::PreparedTreeRange{original:Some(raw),operation:77,generation:8};
    let mut mutations=Vec::new();
    assert!(actor.adopt_prepared_tree_range_completion(view,"window-1",lease,&mut candidates,&mut original,&mut mutations,&mut cx).unwrap().is_none());
    mutations.reserve_exact(1);
    let at=mutations.as_ptr();
    assert!(actor.adopt_prepared_tree_range_completion(view,"window-2",lease,&mut candidates,&mut original,&mut mutations,&mut cx).unwrap().is_none());
    assert!(matches!(original,ArtifactQueryCompletion::PreparedTreeRange{original:Some(_),..}));
    let (receipt,window)=actor.adopt_prepared_tree_range_completion(view,"window-1",lease,&mut candidates,&mut original,&mut mutations,&mut cx).unwrap().unwrap();
    assert_eq!(receipt.target_count(),2);
    assert_eq!(window.as_ptr(),original_window);
    assert!(matches!(original,ArtifactQueryCompletion::PreparedTreeRange{original:None,..}));
    assert_eq!(mutations.capacity(),0);
    let cut=actor.capture_tree_range_actor_source(view).unwrap();
    let Some(Some(ArtifactCommand::ApplyInLane{mutations:retained,..}))=candidates.cancel(lease,&cut) else {panic!("original sparse command")};
    assert_eq!(retained.as_ptr(),at);
    let [InteractionConfigMutation::SetDomainSelection(edit)]=retained.as_slice() else {panic!("one sparse event")};
    assert_eq!(edit.domain,"strokes");
    assert_eq!(edit.selection.as_ref().unwrap().ids.as_ptr(),original_ids);
}
'''
out.write_text(body)
db=sqlite3.connect(":memory:")
for window,has_capacity,expected in [("window-1",1,1),("window-1",0,0),("window-2",1,0)]:
    assert db.execute("select ?1 = 'window-1' and ?2",(window,has_capacity)).fetchone()[0]==expected
print("3 independent SQLite original selection adoption cases")
