//! 🧪️ Funded retained Puzzle2d diff laws: every diff record is a retained clone, and the funded meta fragment equals the cold apply and the independent JSON oracle under exact grants.
#[path="../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
use post_fixture::PostFixture;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::retained_clone::{RetainedClone,RetainedCloneCursor,RetainedCloneGrant,RetainedCloneRef,RetainedCloneStep};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use semio_framework_value::{OriginalRetirementFailure,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value_clone_source_testing::{FixtureSource,drive::{drive,drive_reply}};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_os_kernel as protocol;
use protocol::{RetainedDiffOwner,RetainedDiffPreflightStep,RetainedDone as Done,RetainedReply as Reply};
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::diff::*;
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::records::{Puzzle2dMeta,Puzzle2dTargetRegion};
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::Puzzle2dArtifact;
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::testkit as source_custody;
use std::sync::Arc;

const UNITS:u64=1<<20;
const BODY:usize=4096;
type Owner=RetainedDiffOwner<Puzzle2dMeta,Puzzle2dMetaPatch>;

fn corpus()->serde_json::Value{serde_json::from_str(fixture_text!("../../🧫️fixtures/🔣️.json")).unwrap()}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn denied(g:RetainedCloneGrant,d:RetirementDemand)->Vec<RetainedCloneGrant>{let mut grants=vec![RetainedCloneGrant{maximum_items:0,..g}];if d.copy_bytes>0{grants.push(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g});}if d.capacity_bytes>0{grants.push(RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g});}if d.release_bytes>0{grants.push(RetainedCloneGrant{maximum_release_bytes:d.release_bytes-1,..g});}if d.depth>0{grants.push(RetainedCloneGrant{maximum_depth:d.depth-1,..g});}grants}
fn source<T:RetireOwned+Sync+'static>(value:T)->FixtureSource<T>{FixtureSource::from_owner(value)}
fn drain<T:RetireOwned>(value:T){let mut owner=ControlledRetirement::new(value).map_err(|(e,_)|e).unwrap();while !owner.terminal_is_empty(){let d=owner.next_demand(BODY).unwrap();let units=owner.next_computational_work(BODY).unwrap();let step=drive(grant(d),units,|effect|owner.step(BODY,effect)).result.unwrap_or_else(|_|panic!("original retirement turn refused"));assert!(step.progress().fits(grant(d)));}}

fn expand(value:&serde_json::Value)->serde_json::Value{
    let mut value=value.clone();
    if let Some(repeat)=value.as_object_mut().and_then(|object|object.remove("manifestIdRepeat")){let parts=repeat.as_array().unwrap();value["manifestId"]=serde_json::Value::String(parts[0].as_str().unwrap().repeat(parts[1].as_u64().unwrap() as usize));}
    value
}
fn meta(value:&serde_json::Value)->Puzzle2dMeta{serde_json::from_value(expand(value)).unwrap()}
fn patch(value:&serde_json::Value)->Puzzle2dMetaPatch{
    let value=expand(value);let mut patch=Puzzle2dMetaPatch::default();
    if let Some(id)=value.get("manifestId"){patch.manifest_id=Some(id.as_str().map(|text|text.to_string().into()));}
    if let Some(catalogs)=value.get("kindCatalogs"){patch.kind_catalogs=Some(if catalogs.is_null(){None}else{Some(serde_json::from_value(catalogs.clone()).unwrap())});}
    if let Some(pair)=value.get("kindCompatibilityRemove"){patch.kind_compatibility=Some(Puzzle2dKindCompatibilityDelta::removal_by_id(Puzzle2dKindCompatibilityKey{source:pair[0].as_str().unwrap().to_string().into(),target:pair[1].as_str().unwrap().to_string().into()},0));}
    patch
}
fn cold(base:&Puzzle2dMeta,patch:&Puzzle2dMetaPatch)->Puzzle2dMeta{
    let snapshot=Puzzle2dSnapshot{meta:base.clone(),..Default::default()};
    let diff=Puzzle2dDiff{meta:Some(patch.clone()),..Default::default()};
    protocol::apply_diff_cold(&diff,&snapshot).unwrap().meta
}

fn preflight(owner:&mut Owner,diff:RetainedCloneRef<'_,Puzzle2dMetaPatch>,original:RetainedCloneRef<'_,Puzzle2dMeta>,post:RetainedCloneRef<'_,Puzzle2dMeta>,g:RetainedCloneGrant,receiving:&mut NativeDecodeControl<'_>)->RetainedDiffPreflightStep{
    drive_reply::<RetainedDiffPreflightStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightStep>,recover|->Result<Done<'_,RetainedDiffPreflightStep>,ValueError>{if recover{protocol::recover_preflight_retained_diff_into(owner,diff,original,post,BODY,UNITS,effect,&mut *receiving,reply)}else{protocol::preflight_retained_diff_into(owner,diff,original,post,BODY,UNITS,effect,&mut *receiving,reply)}}).result.unwrap_or_else(|_|panic!("original central preflight refused"))
}
fn commit(owner:&mut Owner,diff:RetainedCloneRef<'_,Puzzle2dMetaPatch>,original:RetainedCloneRef<'_,Puzzle2dMeta>,post:&mut PostFixture<Puzzle2dMeta>,g:RetainedCloneGrant)->RetainedCloneStep{
    drive(g,UNITS,|effect|RetainedWorkPoll::Complete(protocol::commit_retained_diff(owner,diff,original,&mut *post,effect))).result.unwrap_or_else(|_|panic!("original central commit refused"))
}
fn close_once(owner:&mut Owner,g:RetainedCloneGrant)->RetainedCloneStep{
    drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_>,recover|->Result<Done<'_>,ValueError>{if recover{owner.recover_close_into(BODY,effect,reply)}else{owner.close_into(BODY,effect,reply)}}).result.unwrap_or_else(|_|panic!("original central close refused"))
}
fn close_owner(owner:&mut Owner){
    owner.begin_close();
    while !owner.terminal_is_empty(){let d=owner.close_demand(BODY).unwrap();for denied in denied(grant(d),d){assert_eq!(close_once(owner,denied).progress(),Default::default());}assert!(close_once(owner,grant(d)).progress().fits(grant(d)));}
}
fn new_owner()->Owner{protocol::begin_retained_diff::<Puzzle2dMeta,Puzzle2dMetaPatch>(grant(protocol::retained_diff_birth_demand::<Puzzle2dMeta,Puzzle2dMetaPatch>()),&mut None).unwrap().unwrap().0}

fn run_preflight(owner:&mut Owner,diff:&FixtureSource<Puzzle2dMetaPatch>,original:&FixtureSource<Puzzle2dMeta>,post:&PostFixture<Puzzle2dMeta>,base:&Puzzle2dMeta,stop:Option<usize>)->(Option<bool>,u64){
    let mut accept=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<28,&mut accept);
    let mut paid=0u64;let mut turns=0;
    while stop.is_none_or(|stop|turns<stop){
        let d=owner.preflight_demand(diff.borrow(),original.borrow(),post.borrow(),BODY,UNITS).unwrap();
        for denied in denied(grant(d),d){assert_eq!(preflight(owner,diff.borrow(),original.borrow(),post.borrow(),denied,&mut receiving).progress(),Default::default());assert_eq!(owner.preflight_demand(diff.borrow(),original.borrow(),post.borrow(),BODY,UNITS).unwrap(),d);}
        let step=preflight(owner,diff.borrow(),original.borrow(),post.borrow(),grant(d),&mut receiving);assert!(step.progress().fits(grant(d)));assert_eq!(post.borrow().get(),base);paid+=step.progress().retained_capacity_bytes as u64;turns+=1;assert!(turns<100000);
        match step{RetainedDiffPreflightStep::Admitted(_,rows)=>{drain(rows);return (Some(true),paid)},RetainedDiffPreflightStep::Refused(_,rows)=>{drain(rows);return (Some(false),paid)},_=>{}}
    }
    (None,paid)
}
fn run_commit(owner:&mut Owner,diff:&FixtureSource<Puzzle2dMetaPatch>,original:&FixtureSource<Puzzle2dMeta>,post:&mut PostFixture<Puzzle2dMeta>)->usize{
    for turns in 1..100000{let d=owner.commit_demand(diff.borrow(),original.borrow(),post.mutable_read(),BODY).unwrap();for denied in denied(grant(d),d){assert_eq!(commit(owner,diff.borrow(),original.borrow(),post,denied).progress(),Default::default());}let step=commit(owner,diff.borrow(),original.borrow(),post,grant(d));assert!(step.progress().fits(grant(d)));if matches!(step,RetainedCloneStep::Complete(_)){return turns}}
    panic!("central commit stalled");
}

#[test]
fn funded_meta_fragment_equals_the_cold_apply_and_the_json_oracle_under_exact_grants(){
    let law=corpus();
    for case in law["meta"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=meta(&case["base"]);let patch=patch(&case["patch"]);let expected=meta(&case["expected"]);
        let original=source(base.clone());let mut post=PostFixture::new(base.clone());let diff=source(patch.clone());let mut owner=new_owner();
        let (admitted,_)=run_preflight(&mut owner,&diff,&original,&post,&base,None);
        assert_eq!(admitted,case["admitted"].as_bool(),"{id}");
        if admitted==Some(true){
            let turns=run_commit(&mut owner,&diff,&original,&mut post);
            assert_eq!(*post,expected,"{id}: funded post differs from the JSON oracle");
            assert_eq!(*post,cold(&base,&patch),"{id}: funded post differs from the cold apply");
            assert!(turns>1,"{id}: exchange must be funded turn by turn");
        }else{
            assert_eq!(*post,base,"{id}: a refused fragment must not write");
        }
        close_owner(&mut owner);
    }
}

#[test]
fn funded_meta_fragment_quotes_are_stable_across_refused_grants_and_cancellation_returns_every_frontier(){
    let law=corpus();
    let case=law["meta"].as_array().unwrap().iter().find(|case|case["id"]=="both-fields").unwrap();
    let base=meta(&case["base"]);let patch=patch(&case["patch"]);
    let original=source(base.clone());let diff=source(patch);
    let mut completed=false;
    for stop in 0..1000{
        let post=PostFixture::new(base.clone());let mut owner=new_owner();
        let (admitted,_)=run_preflight(&mut owner,&diff,&original,&post,&base,Some(stop));
        assert_eq!(post.borrow().get(),&base);close_owner(&mut owner);
        if admitted==Some(true){completed=true;break;}
    }
    assert!(completed);
}

#[test]
fn funded_meta_fragment_staged_capacity_grows_with_the_authored_text_not_the_untouched_row(){
    let law=corpus();
    let small=law["meta"].as_array().unwrap().iter().find(|case|case["id"]=="manifest-set").unwrap();
    let large=law["meta"].as_array().unwrap().iter().find(|case|case["id"]=="manifest-large").unwrap();
    let paid=|case:&serde_json::Value|{
        let base=meta(&case["base"]);let original=source(base.clone());let diff=source(patch(&case["patch"]));let mut post=PostFixture::new(base.clone());let mut owner=new_owner();
        let (admitted,paid)=run_preflight(&mut owner,&diff,&original,&post,&base,None);assert_eq!(admitted,Some(true));run_commit(&mut owner,&diff,&original,&mut post);close_owner(&mut owner);paid
    };
    assert!(paid(large)>paid(small),"the staged capacity must grow with the authored text, not with the untouched row");
}

fn is_retained_clone<T:RetainedClone+RetireOwned>(){}

#[test]
fn every_puzzle2d_diff_record_is_a_retained_clone_and_an_owned_retirement(){
    is_retained_clone::<Puzzle2dDiff>();
    is_retained_clone::<Puzzle2dKindCompatibilityKey>();
    is_retained_clone::<Puzzle2dHandlePatch>();is_retained_clone::<Puzzle2dNodePatch>();is_retained_clone::<Puzzle2dEdgePatch>();is_retained_clone::<Puzzle2dTargetRegionPatch>();is_retained_clone::<Puzzle2dKindCompatibilityPatch>();is_retained_clone::<Puzzle2dMetaPatch>();
    is_retained_clone::<Puzzle2dHandlesDelta>();is_retained_clone::<Puzzle2dNodesDelta>();is_retained_clone::<Puzzle2dEdgesDelta>();is_retained_clone::<Puzzle2dTargetRegionsDelta>();is_retained_clone::<Puzzle2dKindCompatibilityDelta>();
    is_retained_clone::<Puzzle2dHandleRemoval>();is_retained_clone::<Puzzle2dHandleInsertion>();is_retained_clone::<Puzzle2dHandleRelocation>();is_retained_clone::<Puzzle2dHandleModification>();
    is_retained_clone::<Puzzle2dNodeRemoval>();is_retained_clone::<Puzzle2dNodeInsertion>();is_retained_clone::<Puzzle2dNodeRelocation>();is_retained_clone::<Puzzle2dNodeModification>();
    is_retained_clone::<Puzzle2dEdgeRemoval>();is_retained_clone::<Puzzle2dEdgeInsertion>();is_retained_clone::<Puzzle2dEdgeRelocation>();is_retained_clone::<Puzzle2dEdgeModification>();
    is_retained_clone::<Puzzle2dTargetRegionRemoval>();is_retained_clone::<Puzzle2dTargetRegionInsertion>();is_retained_clone::<Puzzle2dTargetRegionRelocation>();is_retained_clone::<Puzzle2dTargetRegionModification>();
    is_retained_clone::<Puzzle2dKindCompatibilityRemoval>();is_retained_clone::<Puzzle2dKindCompatibilityInsertion>();is_retained_clone::<Puzzle2dKindCompatibilityRelocation>();is_retained_clone::<Puzzle2dKindCompatibilityModification>();
}

fn clone_grant()->RetainedCloneGrant{let control=&corpus()["control"];RetainedCloneGrant{maximum_items:control["maximumItems"].as_u64().unwrap() as usize,maximum_copy_bytes:control["maximumCopyBytes"].as_u64().unwrap() as usize,maximum_capacity_bytes:control["maximumCapacityBytes"].as_u64().unwrap() as usize,maximum_release_bytes:control["maximumReleaseBytes"].as_u64().unwrap() as usize,maximum_depth:control["maximumDepth"].as_u64().unwrap() as usize}}
fn turn_grant<T:RetainedClone,C:RetainedCloneCursor<T>>(cursor:&C,source:RetainedCloneRef<'_,T>,limit:RetainedCloneGrant)->RetainedCloneGrant{
    let demand=cursor.advance_demands(source,limit.maximum_copy_bytes,4096).unwrap();
    assert!(demand.copy_bytes<=limit.maximum_copy_bytes&&demand.capacity_bytes<=limit.maximum_capacity_bytes&&demand.release_bytes<=limit.maximum_release_bytes&&demand.depth<=limit.maximum_depth,"clone turn demand {demand:?} exceeds the exact grants {limit:?}");
    RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:limit.maximum_depth}
}
fn settle_clone<T:RetainedClone,C:RetainedCloneCursor<T>>(cursor:&mut C){
    source_custody::begin_close(cursor);
    for _ in 0..1_000_000{
        if cursor.terminal_is_empty(){return}
        let copy=cursor.next_close_copy_byte_demand().unwrap();let capacity=cursor.next_close_capacity_byte_demand(copy).unwrap();let release=cursor.next_close_release_byte_demand().unwrap();let depth=cursor.next_close_depth_demand().unwrap();
        assert!(copy+capacity+release<=4096&&depth<=128,"clone close quote exceeds the turn bound: copy {copy} capacity {capacity} release {release} depth {depth}");
        let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};
        let step=source_custody::close_turn(g,|effect|cursor.close_step(4096,effect)).unwrap();assert!(step.progress().fits(g));
    }
    panic!("diff clone retained owners after granted close");
}
fn settle_owned<T:RetireOwned>(value:T){
    let mut retirement=ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();
    for _ in 0..1_000_000{
        if retirement.terminal_is_empty(){return}
        let copy=retirement.next_copy_byte_demand().unwrap();let capacity=retirement.next_capacity_byte_demand(copy).unwrap();let release=retirement.next_release_byte_demand().unwrap();let depth=retirement.next_depth_demand().unwrap();
        assert!(copy+capacity+release<=4096&&depth<=128,"owner close quote exceeds the turn bound: copy {copy} capacity {capacity} release {release} depth {depth}");
        let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};
        let step=source_custody::close_turn(g,|effect|retirement.step(4096,effect)).unwrap();assert!(step.progress().fits(g));
    }
    panic!("diff owner retained owners after granted close");
}
fn clone_round_trip<T:RetainedClone+RetireOwned+Clone+PartialEq+std::fmt::Debug+Send+Sync+'static>(value:T){
    let limit=clone_grant();
    let mut source=source_custody::admit_source(Arc::new(value.clone()));
    let mut cursor=T::retained_clone_cursor();
    let mut completed=false;
    for _ in 0..1_000_000{
        let granted=turn_grant(&cursor,source.borrow(),limit);
        let step=source_custody::advance(&mut cursor,source.borrow(),limit.maximum_copy_bytes,4096,granted).unwrap();
        assert!(step.progress().fits(granted));
        assert!(step.progress().copied_bytes+step.progress().retained_capacity_bytes+step.progress().released_bytes<=4096);
        if matches!(step,RetainedCloneStep::Complete(_)){completed=true;break}
    }
    assert!(completed,"diff clone did not complete within its exact grants");
    let cloned=source_custody::take(&mut cursor).unwrap();
    assert_eq!(cloned,value);assert!(source_custody::take(&mut cursor).is_none());
    settle_clone::<T,_>(&mut cursor);settle_owned(cloned);
    assert!(cursor.terminal_is_empty());
    source_custody::close_source(&mut source);
}

#[test]
fn a_populated_puzzle2d_diff_clones_under_exact_grants_and_retires_within_the_turn_bound(){
    let original:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let snapshot:Puzzle2dSnapshot=serde_json::from_value(original["snapshot"].clone()).unwrap();
    let handles=Puzzle2dHandlesDelta::modification("h".to_string(),Puzzle2dHandlePatch{angle:Some(1.5),color:Some(Some("red".to_string().into())),..Default::default()});
    let nodes=Puzzle2dNodesDelta{inserted:vec![Puzzle2dNodeInsertion{index:0,row:snapshot.nodes[0].clone()}],removed:vec![Puzzle2dNodeRemoval{id:"gone".to_string().into(),index:1}],moved:vec![Puzzle2dNodeRelocation{id:"moved".to_string().into(),from:0,to:2}],modified:vec![Puzzle2dNodeModification{id:"n".to_string().into(),patch:Puzzle2dNodePatch{x:Some(1.0),text:Some(Some("text".to_string().into())),handles:Some(handles),..Default::default()}}]};
    let edges=Puzzle2dEdgesDelta{inserted:vec![Puzzle2dEdgeInsertion{index:0,row:snapshot.edges[0].clone()}],modified:vec![Puzzle2dEdgeModification{id:"e".to_string().into(),patch:Puzzle2dEdgePatch{gap:Some(2.0),source_tip:Some(None),..Default::default()}}],..Default::default()};
    let regions=Puzzle2dTargetRegionsDelta{inserted:vec![Puzzle2dTargetRegionInsertion{index:0,row:Puzzle2dTargetRegion::default()}],modified:vec![Puzzle2dTargetRegionModification{id:"r".to_string().into(),patch:Puzzle2dTargetRegionPatch{hidden:Some(true),..Default::default()}}],..Default::default()};
    let mut meta_patch=patch(&corpus()["meta"][6]["patch"]);
    meta_patch.kind_compatibility=Some(Puzzle2dKindCompatibilityDelta::removal_by_id(Puzzle2dKindCompatibilityKey{source:"a".to_string().into(),target:"b".to_string().into()},0));
    let diff=Puzzle2dDiff{artifact:Some(Box::new(Puzzle2dArtifact::from_snapshot(snapshot.clone()))),schema:Some("schema".to_string().into()),camera:Some(snapshot.camera.clone()),nodes:Some(nodes),edges:Some(edges),target_regions:Some(regions),meta:Some(meta_patch)};
    clone_round_trip(diff);
    clone_round_trip(Puzzle2dDiff::default());
}
