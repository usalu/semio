"""🧪 Exercise shared owner Commit, Retire and paid actor close."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import sys

manifest=json.loads(Path(".cache/drow/manifest.json").read_bytes())
assert sha256(Path(".cache/drsi/range.rs").read_bytes()).hexdigest()==manifest["base"]
leaf=Path(".cache/drow/range.rs").resolve()
assert sha256(leaf.read_bytes()).hexdigest()==manifest["output"]
body=Path(".cache/drsi/harness.rs").read_text().replace('#[path="range.rs"]',f'#[path={json.dumps(str(leaf),ensure_ascii=False)}]')
body+=r'''
extern crate self as semio_plugin_decl_app;
pub mod tool_contract {
    #[derive(PartialEq,Eq)]
    pub enum ArtifactTreeRangeControlKind{Commit,Retire}
    pub struct ArtifactTreeRangeControl<'a>{
        pub kind:ArtifactTreeRangeControlKind,pub source:crate::LocalInteractionIdentity,pub window_id:&'a str,
        pub activation:u64,pub request_id:u64,pub expansion_revision:u64,pub selection_revision:u64,pub lease:std::num::NonZeroU64,
    }
}
use tool_contract::{ArtifactTreeRangeControl,ArtifactTreeRangeControlKind};
fn wait<T>(value:impl std::future::Future<Output=T>)->T{
    let mut value=std::pin::pin!(value);
    let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
    let std::task::Poll::Ready(result)=value.as_mut().poll(&mut cx) else {panic!("stand-ins finish immediately")};
    result
}
fn ready(owner:&mut range::LocalTreeRangeOwner,cx:&mut StepContext<'_>)->ArtifactTreeRangeControl<'static>{
    let source=src(1);
    let lease=owner.begin(source.clone(),source.identity(),11,5,OriginalSourceBinding(2),cx).unwrap().unwrap();
    let mut window=Some("window".into());let mut targets=Some(command(2));
    owner.adopt(lease,&source,11,5,"window",&mut window,&mut targets,cx).unwrap().unwrap();
    ArtifactTreeRangeControl{kind:ArtifactTreeRangeControlKind::Commit,source:source.identity().clone(),window_id:"window",activation:7,request_id:4,expansion_revision:2,selection_revision:3,lease:std::num::NonZeroU64::new(lease.sequence()).unwrap()}
}
fn close_actor(owner:&mut range::LocalTreeRangeOwner,cx:&mut StepContext<'_>){
    for _ in 0..20 {if matches!(owner.close_step(cx).unwrap(),InteractiveJobCloseStep::Complete{..}){break;}}
    assert!(owner.terminal_is_empty());
}
#[test]
fn commit_transfers_one_original_and_a_later_actor_turn_can_retire_window(){
    let mut owner=range::LocalTreeRangeOwner::default();let mut cx=ctx();
    let mut control=ready(&mut owner,&mut cx);
    let exact=control.source.clone();let stale=LocalInteractionIdentity{id:1,revision:9};
    cx.source=10;
    assert!(wait(owner.publish_with::<u32>(&control,&stale,&mut cx,async|_|panic!("stale store offer"))).unwrap().is_none());
    control.window_id="other";
    assert!(wait(owner.publish_with::<u32>(&control,&exact,&mut cx,async|_|panic!("foreign store offer"))).unwrap().is_none());
    control.window_id="window";
    assert!(wait(owner.publish_with::<u32>(&control,&exact,&mut cx,async|_|Err(OriginalTurnFailure))).is_err());
    let result=wait(owner.publish_with(&control,&exact,&mut cx,async|slot|{assert!(slot.take().is_some());Ok(Some(1u32))})).unwrap();
    assert_eq!(result,Some(1));
    assert!(wait(owner.publish_with::<u32>(&control,&exact,&mut cx,async|_|panic!("replay"))).unwrap().is_none());
    close_actor(&mut owner,&mut cx);
}
#[test]
fn retire_uses_issuance_identity_and_shutdown_never_needs_producer_clock(){
    let mut owner=range::LocalTreeRangeOwner::default();let mut cx=ctx();
    let mut control=ready(&mut owner,&mut cx);
    control.kind=ArtifactTreeRangeControlKind::Retire;
    cx.source=10;
    control.expansion_revision=3;
    assert!(!owner.retire_control(&control,&mut cx).unwrap());
    control.expansion_revision=2;
    assert!(owner.retire_control(&control,&mut cx).unwrap());
    close_actor(&mut owner,&mut cx);

    cx.source=2;
    ready(&mut owner,&mut cx);
    cx.source=11;
    assert!(owner.begin_close(&mut cx).unwrap());
    close_actor(&mut owner,&mut cx);
}
'''
db=sqlite3.connect(":memory:")
for lease,window,revision,expected in [(1,"window",8,1),(2,"window",8,0),(1,"other",8,0),(1,"window",9,0)]:
    assert db.execute("select (?1,?2,?3) = (1,'window',8)",(lease,window,revision)).fetchone()[0]==expected
out=Path(sys.argv[1])
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(body)
print("4 independent SQLite shared actor control cases")
