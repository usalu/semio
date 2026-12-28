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
use semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode;
use semio_os_kernel as protocol;
use replication::retained::{RetainedListEdits,RetainedListPlace,RetainedListPlan,RetainedListTake};
use protocol::{ColdMutationDiff,RetainedDiffFragment,RetainedDiffOwner,RetainedDiffPreflightStep,RetainedDone as Done,RetainedReply as Reply};
use semio_s_artifact_puzzle_2d_diff::standards::v1::subsets::any::schema::diff::*;
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::records::{Puzzle2dCompatSpecificity,Puzzle2dEdge,Puzzle2dHandle,Puzzle2dKindCompatibility,Puzzle2dMeta,Puzzle2dNode,Puzzle2dNodeAnchor,Puzzle2dTargetRegion};
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::Puzzle2dArtifact;
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;
use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::testkit as source_custody;
use std::sync::Arc;

const UNITS:u64=1<<20;
const BODY:usize=4096;
type Owner<R=Puzzle2dMeta,D=Puzzle2dMetaPatch>=RetainedDiffOwner<R,D>;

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
    if let Some(pair)=value.get("kindCompatibilityRemove"){patch.kind_compatibility=Some(Puzzle2dKindCompatibilityDelta::removal_by_id(Puzzle2dKindCompatibilityKey{source:pair[0].as_str().unwrap().to_string().into(),target:pair[1].as_str().unwrap().to_string().into(),..Default::default()},0));}
    patch
}
fn cold(base:&Puzzle2dMeta,patch:&Puzzle2dMetaPatch)->Puzzle2dMeta{
    let snapshot=Puzzle2dSnapshot{meta:base.clone(),..Default::default()};
    let diff=Puzzle2dDiff{meta:Some(patch.clone()),..Default::default()};
    protocol::apply_diff_cold(&diff,&snapshot).unwrap().meta
}

fn preflight<R:RetireOwned+Sync+'static,D:RetainedDiffFragment<R>>(owner:&mut Owner<R,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,R>,post:RetainedCloneRef<'_,R>,g:RetainedCloneGrant,receiving:&mut NativeDecodeControl<'_>)->RetainedDiffPreflightStep{
    drive_reply::<RetainedDiffPreflightStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightStep>,recover|->Result<Done<'_,RetainedDiffPreflightStep>,ValueError>{if recover{protocol::recover_preflight_retained_diff_into(owner,diff,original,post,BODY,UNITS,effect,&mut *receiving,reply)}else{protocol::preflight_retained_diff_into(owner,diff,original,post,BODY,UNITS,effect,&mut *receiving,reply)}}).result.unwrap_or_else(|_|panic!("original central preflight refused"))
}
fn commit<R:RetireOwned+Sync+'static,D:RetainedDiffFragment<R>>(owner:&mut Owner<R,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,R>,post:&mut PostFixture<R>,g:RetainedCloneGrant)->RetainedCloneStep{
    if owner.commit_requires_reply(){
        let(target,handback)=post.access(PagedOneItemPostMode::Mutable).unwrap().mutable_with_handback().unwrap();let mut handback=handback;
        return drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_>,recover|->Result<Done<'_>,ValueError>{owner.commit_handback_into(diff,original,target,handback.take(),None,BODY,UNITS,effect,reply,recover)}).result.unwrap_or_else(|_|panic!("original central commit refused"));
    }
    drive(g,UNITS,|effect|RetainedWorkPoll::Complete(protocol::commit_retained_diff(owner,diff,original,&mut *post,effect))).result.unwrap_or_else(|_|panic!("original central commit refused"))
}
fn close_once<R,D:RetainedDiffFragment<R>>(owner:&mut Owner<R,D>,g:RetainedCloneGrant)->RetainedCloneStep{
    drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_>,recover|->Result<Done<'_>,ValueError>{if recover{owner.recover_close_into(BODY,effect,reply)}else{owner.close_into(BODY,effect,reply)}}).result.unwrap_or_else(|_|panic!("original central close refused"))
}
fn close_owner<R,D:RetainedDiffFragment<R>>(owner:&mut Owner<R,D>){
    owner.begin_close();
    while !owner.terminal_is_empty(){let d=owner.close_demand(BODY).unwrap();for denied in denied(grant(d),d){assert_eq!(close_once(owner,denied).progress(),Default::default());}assert!(close_once(owner,grant(d)).progress().fits(grant(d)));}
}
fn new_owner<R,D:RetainedDiffFragment<R>>()->Owner<R,D>{protocol::begin_retained_diff::<R,D>(grant(protocol::retained_diff_birth_demand::<R,D>()),&mut None).unwrap().unwrap().0}

fn run_preflight<R:RetireOwned+Sync+PartialEq+std::fmt::Debug+'static,D:RetainedDiffFragment<R>>(owner:&mut Owner<R,D>,diff:&FixtureSource<D>,original:&FixtureSource<R>,post:&PostFixture<R>,base:&R,stop:Option<usize>)->(Option<bool>,u64){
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
fn run_commit<R:RetireOwned+Sync+'static,D:RetainedDiffFragment<R>>(owner:&mut Owner<R,D>,diff:&FixtureSource<D>,original:&FixtureSource<R>,post:&mut PostFixture<R>)->usize{
    for turns in 1..100000{let d=owner.commit_demand(diff.borrow(),original.borrow(),post.mutable_read(),BODY).unwrap();for denied in denied(grant(d),d){assert_eq!(commit(owner,diff.borrow(),original.borrow(),post,denied).progress(),Default::default());}let step=commit(owner,diff.borrow(),original.borrow(),post,grant(d));assert!(step.progress().fits(grant(d)));if matches!(step,RetainedCloneStep::Complete(_)){return turns}}
    panic!("central commit stalled");
}

#[test]
fn funded_meta_fragment_equals_the_cold_apply_and_the_json_oracle_under_exact_grants(){
    let law=corpus();
    for case in law["meta"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=meta(&case["base"]);let patch=patch(&case["patch"]);let expected=meta(&case["expected"]);
        let original=source(base.clone());let mut post=PostFixture::new(base.clone());let diff=source(patch.clone());let mut owner=new_owner::<Puzzle2dMeta,Puzzle2dMetaPatch>();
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
        let post=PostFixture::new(base.clone());let mut owner=new_owner::<Puzzle2dMeta,Puzzle2dMetaPatch>();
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
        let base=meta(&case["base"]);let original=source(base.clone());let diff=source(patch(&case["patch"]));let mut post=PostFixture::new(base.clone());let mut owner=new_owner::<Puzzle2dMeta,Puzzle2dMetaPatch>();
        let (admitted,paid)=run_preflight(&mut owner,&diff,&original,&post,&base,None);assert_eq!(admitted,Some(true));run_commit(&mut owner,&diff,&original,&mut post);close_owner(&mut owner);paid
    };
    assert!(paid(large)>paid(small),"the staged capacity must grow with the authored text, not with the untouched row");
}


fn inflate(value:&serde_json::Value)->serde_json::Value{
    match value{
        serde_json::Value::Object(object) if object.len()==1&&object.contains_key("repeat")=>{let parts=object["repeat"].as_array().unwrap();serde_json::Value::String(parts[0].as_str().unwrap().repeat(parts[1].as_u64().unwrap() as usize))}
        serde_json::Value::Object(object)=>serde_json::Value::Object(object.iter().map(|(key,value)|(key.clone(),inflate(value))).collect()),
        serde_json::Value::Array(items)=>serde_json::Value::Array(items.iter().map(inflate).collect()),
        other=>other.clone(),
    }
}
macro_rules! row{($ty:ty,$value:expr)=>{serde_json::from_value::<$ty>(inflate($value)).unwrap()}}
fn field<T>(value:&serde_json::Value,key:&str,read:impl Fn(&serde_json::Value)->T)->Option<T>{value.get(key).map(read)}
fn nullable<T>(value:&serde_json::Value,key:&str,read:impl Fn(&serde_json::Value)->T)->Option<Option<T>>{value.get(key).map(|found|(!found.is_null()).then(||read(found)))}
fn txt<T:From<String>>(value:&serde_json::Value)->T{value.as_str().unwrap().to_string().into()}
fn num(value:&serde_json::Value)->f64{value.as_f64().unwrap()}
fn flag(value:&serde_json::Value)->bool{value.as_bool().unwrap()}
macro_rules! tag{($ty:ty)=>{|value:&serde_json::Value|serde_json::from_value::<$ty>(value.clone()).unwrap()}}
fn node_patch(value:&serde_json::Value)->Puzzle2dNodePatch{
    let v=&inflate(value);
    Puzzle2dNodePatch{node_kind:nullable(v,"nodeKind",txt),shape:nullable(v,"shape",txt),x:field(v,"x",num),y:field(v,"y",num),radius:nullable(v,"radius",num),width:nullable(v,"width",num),height:nullable(v,"height",num),text:nullable(v,"text",txt),icon_kind:nullable(v,"iconKind",txt),root:nullable(v,"root",flag),scale:nullable(v,"scale",num),visible:nullable(v,"visible",flag),locked:nullable(v,"locked",flag),anchor:field(v,"anchor",tag!(Puzzle2dNodeAnchor)),handles:field(v,"handlesRemove",|id|Puzzle2dHandlesDelta::removal_by_id(id.as_str().unwrap().to_string(),0))}
}
fn handle_patch(value:&serde_json::Value)->Puzzle2dHandlePatch{
    let v=&inflate(value);
    Puzzle2dHandlePatch{handle_kind:nullable(v,"handleKind",txt),angle:field(v,"angle",num),radius:nullable(v,"radius",num),color:nullable(v,"color",txt),icon_kind:nullable(v,"iconKind",txt),scale:nullable(v,"scale",num),visible:nullable(v,"visible",flag),locked:nullable(v,"locked",flag)}
}
fn edge_patch(value:&serde_json::Value)->Puzzle2dEdgePatch{
    let v=&inflate(value);
    Puzzle2dEdgePatch{source:field(v,"source",txt),target:field(v,"target",txt),edge_kind:nullable(v,"edgeKind",txt),gap:field(v,"gap",num),shift:field(v,"shift",num),rise:field(v,"rise",num),rotation:field(v,"rotation",num),turn:field(v,"turn",num),tilt:field(v,"tilt",num),x:field(v,"x",num),y:field(v,"y",num),source_tip:nullable(v,"sourceTip",txt),target_tip:nullable(v,"targetTip",txt),visible:nullable(v,"visible",flag),locked:nullable(v,"locked",flag)}
}
fn region_patch(value:&serde_json::Value)->Puzzle2dTargetRegionPatch{
    let v=&inflate(value);
    Puzzle2dTargetRegionPatch{x:field(v,"x",num),y:field(v,"y",num),width:field(v,"width",num),height:field(v,"height",num),label:nullable(v,"label",txt),hidden:field(v,"hidden",flag),locked:field(v,"locked",flag)}
}
fn compatibility_patch(value:&serde_json::Value)->Puzzle2dKindCompatibilityPatch{
    let v=&inflate(value);
    Puzzle2dKindCompatibilityPatch{bidirectional:field(v,"bidirectional",flag),important:field(v,"important",flag),specificity:field(v,"specificity",tag!(Puzzle2dCompatSpecificity))}
}

fn funded_law<R,D>(id:&str,base:&R,patch:&D,expected:&R,cold:Option<&R>)
where R:RetireOwned+Sync+Clone+PartialEq+std::fmt::Debug+'static,D:RetainedDiffFragment<R>+Clone{
    let original=source(base.clone());let diff=source(patch.clone());
    let mut post=PostFixture::new(base.clone());let mut owner=new_owner::<R,D>();
    let (admitted,_)=run_preflight(&mut owner,&diff,&original,&post,base,None);
    assert_eq!(admitted,Some(cold.is_some()),"{id}: admission");
    if let Some(cold)=cold{
        let turns=run_commit(&mut owner,&diff,&original,&mut post);
        assert_eq!(&*post,expected,"{id}: funded post differs from the JSON oracle");
        assert_eq!(&*post,cold,"{id}: funded post differs from the cold apply");
        assert!(turns>1,"{id}: exchange must be funded turn by turn");
    }else{
        assert_eq!(&*post,base,"{id}: a refused fragment must not write");
    }
    close_owner(&mut owner);assert!(owner.terminal_is_empty(),"{id}: owner custody after close");
    for stop in 0..10000{
        let post=PostFixture::new(base.clone());let mut owner=new_owner::<R,D>();
        let (admitted,_)=run_preflight(&mut owner,&diff,&original,&post,base,Some(stop));
        assert_eq!(post.borrow().get(),base,"{id}: cancelled preflight at turn {stop} wrote");
        close_owner(&mut owner);assert!(owner.terminal_is_empty(),"{id}: cancelled owner at turn {stop} leaked");
        if admitted.is_some(){return}
    }
    panic!("{id}: preflight never settled");
}

fn cold_row<R,S:Clone,D:ColdMutationDiff<S>>(diff:&D,base:S,read:impl Fn(&S)->R)->R{read(&protocol::apply_diff_cold(diff,&base).unwrap())}

#[test]
fn funded_node_scalar_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["nodes"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=row!(Puzzle2dNode,&case["base"]);let patch=node_patch(&case["patch"]);let expected=row!(Puzzle2dNode,&case["expected"]);
        let cold=case["admitted"].as_bool().unwrap_or(true).then(||{let mut snapshot=Puzzle2dSnapshot::default();snapshot.nodes.push(base.clone());cold_row(&Puzzle2dDiff{nodes:Some(Puzzle2dNodesDelta::modification(base.id.clone(),patch.clone())),..Default::default()},snapshot,|post|post.nodes[0].clone())});
        funded_law(id,&base,&patch,&expected,cold.as_ref());
    }
}

#[test]
fn funded_handle_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["handles"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=row!(Puzzle2dHandle,&case["base"]);let patch=handle_patch(&case["patch"]);let expected=row!(Puzzle2dHandle,&case["expected"]);
        let cold={let mut snapshot=Puzzle2dSnapshot::default();let mut node=Puzzle2dNode::default();node.handles.push(base.clone());snapshot.nodes.push(node);cold_row(&Puzzle2dDiff{nodes:Some(Puzzle2dNodesDelta::modification(snapshot.nodes[0].id.clone(),Puzzle2dNodePatch{handles:Some(Puzzle2dHandlesDelta::modification(base.id.clone(),patch.clone())),..Default::default()})),..Default::default()},snapshot,|post|post.nodes[0].handles[0].clone())};
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_edge_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["edges"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=row!(Puzzle2dEdge,&case["base"]);let patch=edge_patch(&case["patch"]);let expected=row!(Puzzle2dEdge,&case["expected"]);
        let cold=case["admitted"].as_bool().unwrap_or(true).then(||{let mut snapshot=Puzzle2dSnapshot::default();snapshot.edges.push(base.clone());cold_row(&Puzzle2dDiff{edges:Some(Puzzle2dEdgesDelta::modification(base.id.clone(),patch.clone())),..Default::default()},snapshot,|post|post.edges[0].clone())});
        funded_law(id,&base,&patch,&expected,cold.as_ref());
    }
}

#[test]
fn funded_target_region_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["targetRegions"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=row!(Puzzle2dTargetRegion,&case["base"]);let patch=region_patch(&case["patch"]);let expected=row!(Puzzle2dTargetRegion,&case["expected"]);
        let mut snapshot=Puzzle2dSnapshot::default();snapshot.target_regions.push(base.clone());
        let cold=cold_row(&Puzzle2dDiff{target_regions:Some(Puzzle2dTargetRegionsDelta::modification(base.id.clone(),patch.clone())),..Default::default()},snapshot,|post|post.target_regions[0].clone());
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_kind_compatibility_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["kindCompatibility"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=row!(Puzzle2dKindCompatibility,&case["base"]);let patch=compatibility_patch(&case["patch"]);let expected=row!(Puzzle2dKindCompatibility,&case["expected"]);
        let mut snapshot=Puzzle2dSnapshot::default();snapshot.meta.kind_compatibility.push(base.clone());
        let cold=cold_row(&Puzzle2dDiff{meta:Some(Puzzle2dMetaPatch{kind_compatibility:Some(Puzzle2dKindCompatibilityDelta::modification(Puzzle2dKindCompatibilityKey{source:base.source.clone(),target:base.target.clone(),..Default::default()},patch.clone())),..Default::default()}),..Default::default()},snapshot,|post|post.meta.kind_compatibility[0].clone());
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_kind_compatibility_patch_replaces_and_reorders_only_the_owned_catalog() {
    let source = corpus();
    let fixture = &source["ownedCompatibility"];
    let rows = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| row!(Puzzle2dKindCompatibility, value)).collect();
    let mut before = Puzzle2dSnapshot::default();
    before.meta.kind_compatibility = rows("before");
    let mut expected = before.clone();
    expected.meta.kind_compatibility = rows("after");
    let old = &before.meta.kind_compatibility[1];
    let key = Puzzle2dKindCompatibilityKey {
        source: old.source.clone(), target: old.target.clone(),
        catalog_id: old.catalog_id.clone(), rule_id: old.id.clone(),
    };
    let mut delta = Puzzle2dKindCompatibilityDelta::removal_by_id(key, 1);
    delta.absorb(Puzzle2dKindCompatibilityDelta::insertion(0, expected.meta.kind_compatibility[0].clone()));
    let diff = Puzzle2dDiff {meta: Some(Puzzle2dMetaPatch {kind_compatibility: Some(delta), ..Default::default()}), ..Default::default()};
    let cold = cold_row(&diff, before.clone(), Clone::clone);
    funded_law("replace authored compatibility by its catalog identity", &before, &diff, &expected, Some(&cold));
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
    meta_patch.kind_compatibility=Some(Puzzle2dKindCompatibilityDelta::removal_by_id(Puzzle2dKindCompatibilityKey{source:"a".to_string().into(),target:"b".to_string().into(),..Default::default()},0));
    let diff=Puzzle2dDiff{artifact:Some(Box::new(Puzzle2dArtifact::from_snapshot(snapshot.clone()))),schema:Some("schema".to_string().into()),camera:Some(snapshot.camera.clone()),nodes:Some(nodes),edges:Some(edges),target_regions:Some(regions),meta:Some(meta_patch)};
    clone_round_trip(diff);
    clone_round_trip(Puzzle2dDiff::default());
}

fn text(value:&serde_json::Value)->String{value.as_str().unwrap().to_string()}
fn indices(value:&serde_json::Value)->Vec<usize>{value.as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect()}
fn region(id:&str)->Puzzle2dTargetRegion{Puzzle2dTargetRegion{id:id.to_string().into(),..Default::default()}}
fn pair(id:&str)->Puzzle2dKindCompatibility{serde_json::from_value(serde_json::json!({"source":id,"target":id,"specificity":"general"})).unwrap()}
fn key(id:&str)->Puzzle2dKindCompatibilityKey{Puzzle2dKindCompatibilityKey{source:id.to_string().into(),target:id.to_string().into(),..Default::default()}}
fn region_id(row:&Puzzle2dTargetRegion)->String{serde_json::to_value(&row.id).unwrap().as_str().unwrap().to_string()}
fn pair_id(row:&Puzzle2dKindCompatibility)->String{serde_json::to_value(&row.source).unwrap().as_str().unwrap().to_string()}

fn replay<R:Clone,L:Fn(&R)->String>(plan:&RetainedListPlan<'_,impl RetainedListEdits>,base:&[R],inserted:&[R],moved_to:usize,label:L)->Vec<String>{
    let mut rows=base.to_vec();let mut carried:Vec<Option<R>>=vec![None;moved_to];
    let mut previous=None;while let Some((at,take))=plan.next_take(previous){let row=rows.remove(at);if let RetainedListTake::Carry{moved}=take{carried[moved]=Some(row)}previous=Some(at)}
    let mut previous=None;while let Some((at,place))=plan.next_place(previous){let row=match place{RetainedListPlace::Inserted{inserted:i}=>inserted[i].clone(),RetainedListPlace::Carried{moved}=>carried[moved].take().unwrap()};rows.insert(at,row);previous=Some(at)}
    rows.iter().map(label).collect()
}

#[test]
fn the_list_plan_over_the_generated_deltas_equals_the_cold_apply_and_the_json_oracle_for_regions_and_kind_compatibility(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/📋️lists.json")).unwrap();
    for case in law["cases"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base:Vec<String>=case["base"].as_array().unwrap().iter().map(text).collect();
        let removed=indices(&case["removed"]);
        let moved:Vec<(usize,usize)>=case["moved"].as_array().unwrap().iter().map(|v|(v[0].as_u64().unwrap() as usize,v[1].as_u64().unwrap() as usize)).collect();
        let inserted:Vec<(usize,String)>=case["inserted"].as_array().unwrap().iter().map(|v|(v[0].as_u64().unwrap() as usize,text(&v[1]))).collect();
        let expected=case["expected"].as_array().map(|rows|rows.iter().map(text).collect::<Vec<_>>());
        let name=|at:usize|base.get(at).cloned().unwrap_or_default();

        let mut regions=Puzzle2dTargetRegionsDelta::default();
        regions.removed=removed.iter().map(|&at|Puzzle2dTargetRegionRemoval{id:name(at).into(),index:at}).collect();
        regions.moved=moved.iter().map(|&(from,to)|Puzzle2dTargetRegionRelocation{id:name(from).into(),from,to}).collect();
        regions.inserted=inserted.iter().map(|(at,row)|Puzzle2dTargetRegionInsertion{index:*at,row:region(row)}).collect();
        let mut snapshot=Puzzle2dSnapshot::default();for row in &base{snapshot.target_regions.push(region(row));}
        let cold_regions=protocol::apply_diff_cold(&Puzzle2dDiff{target_regions:Some(regions.clone()),..Default::default()},&snapshot).ok().map(|post|post.target_regions.iter().map(region_id).collect::<Vec<_>>());
        let funded_base={let mut list=Puzzle2dSnapshot::default().target_regions;for row in &base{list.push(region(row));}list};
        let funded_expected={let mut list=Puzzle2dSnapshot::default().target_regions;for row in expected.as_ref().unwrap_or(&base){list.push(region(row));}list};
        let funded_cold=protocol::apply_diff_cold(&Puzzle2dDiff{target_regions:Some(regions.clone()),..Default::default()},&snapshot).ok().map(|post|post.target_regions);
        funded_law(id,&funded_base,&regions,&funded_expected,funded_cold.as_ref());
        let plan=RetainedListPlan::new(&regions,base.len());
        assert_eq!(cold_regions,expected,"{id}: cold regions differ from the JSON oracle");
        assert_eq!(plan.validate().is_ok(),expected.is_some(),"{id}: regions plan admission");
        if let Some(expected)=&expected{
            let rows:Vec<_>=base.iter().map(|row|region(row)).collect();let added:Vec<_>=inserted.iter().map(|(_,row)|region(row)).collect();
            assert_eq!(&replay(&plan,&rows,&added,moved.len(),region_id),expected,"{id}: regions plan replay");
            for (at,row) in base.iter().enumerate(){assert_eq!(plan.final_index(at).map(|final_at|&expected[final_at]),(!removed.contains(&at)).then_some(row),"{id}: final index of {at}")}
        }

        let mut pairs=Puzzle2dKindCompatibilityDelta::default();
        pairs.removed=removed.iter().map(|&at|Puzzle2dKindCompatibilityRemoval{id:key(&name(at)),index:at}).collect();
        pairs.moved=moved.iter().map(|&(from,to)|Puzzle2dKindCompatibilityRelocation{id:key(&name(from)),from,to}).collect();
        pairs.inserted=inserted.iter().map(|(at,row)|Puzzle2dKindCompatibilityInsertion{index:*at,row:pair(row)}).collect();
        let mut snapshot=Puzzle2dSnapshot::default();for row in &base{snapshot.meta.kind_compatibility.push(pair(row));}
        let cold_pairs=protocol::apply_diff_cold(&Puzzle2dDiff{meta:Some(Puzzle2dMetaPatch{kind_compatibility:Some(pairs.clone()),..Default::default()}),..Default::default()},&snapshot).ok().map(|post|post.meta.kind_compatibility.iter().map(pair_id).collect::<Vec<_>>());
        let funded_base={let mut list=Puzzle2dSnapshot::default().meta.kind_compatibility;for row in &base{list.push(pair(row));}list};
        let funded_expected={let mut list=Puzzle2dSnapshot::default().meta.kind_compatibility;for row in expected.as_ref().unwrap_or(&base){list.push(pair(row));}list};
        let funded_cold=protocol::apply_diff_cold(&Puzzle2dDiff{meta:Some(Puzzle2dMetaPatch{kind_compatibility:Some(pairs.clone()),..Default::default()}),..Default::default()},&snapshot).ok().map(|post|post.meta.kind_compatibility);
        funded_law(id,&funded_base,&pairs,&funded_expected,funded_cold.as_ref());
        let meta_base={let mut meta=Puzzle2dMeta::default();meta.kind_compatibility=funded_base.clone();meta};
        let meta_expected={let mut meta=Puzzle2dMeta::default();meta.kind_compatibility=funded_expected.clone();meta};
        let meta_patch=Puzzle2dMetaPatch{kind_compatibility:Some(pairs.clone()),..Default::default()};
        let meta_cold=funded_cold.as_ref().map(|list|{let mut meta=Puzzle2dMeta::default();meta.kind_compatibility=list.clone();meta});
        funded_law(&format!("{id}/meta"),&meta_base,&meta_patch,&meta_expected,meta_cold.as_ref());
        let plan=RetainedListPlan::new(&pairs,base.len());
        assert_eq!(cold_pairs,expected,"{id}: cold kind compatibility differs from the JSON oracle");
        assert_eq!(plan.validate().is_ok(),expected.is_some(),"{id}: kind compatibility plan admission");
        if let Some(expected)=&expected{
            let rows:Vec<_>=base.iter().map(|row|pair(row)).collect();let added:Vec<_>=inserted.iter().map(|(_,row)|pair(row)).collect();
            assert_eq!(&replay(&plan,&rows,&added,moved.len(),pair_id),expected,"{id}: kind compatibility plan replay");
        }
    }
}

#[test]
fn funded_keyed_list_deltas_with_modified_rows_equal_the_cold_apply_for_regions_edges_and_pairs(){
    let mut regions=Puzzle2dTargetRegionsDelta::default();
    regions.modified=vec![Puzzle2dTargetRegionModification{id:"b".to_string().into(),patch:Puzzle2dTargetRegionPatch{x:Some(5.),label:Some(Some("L".to_string().into())),..Default::default()}}];
    regions.removed=vec![Puzzle2dTargetRegionRemoval{id:"a".to_string().into(),index:0}];
    regions.inserted=vec![Puzzle2dTargetRegionInsertion{index:1,row:region("z")}];
    let mut base=Puzzle2dSnapshot::default();for id in ["a","b","c"]{base.target_regions.push(region(id));}
    let cold=protocol::apply_diff_cold(&Puzzle2dDiff{target_regions:Some(regions.clone()),..Default::default()},&base).unwrap().target_regions;
    funded_law("regions-modified",&base.target_regions,&regions,&cold,Some(&cold));
    assert_eq!(cold.iter().map(region_id).collect::<Vec<_>>(),["b","z","c"]);

    let edge=|id:&str,source:&str|{let mut row=Puzzle2dEdge::default();row.id=id.to_string().into();row.source=source.to_string().into();row};
    let mut edges=Puzzle2dEdgesDelta::default();
    edges.modified=vec![Puzzle2dEdgeModification{id:"e2".to_string().into(),patch:Puzzle2dEdgePatch{source:Some("s2".to_string().into()),gap:Some(3.),..Default::default()}}];
    let mut base=Puzzle2dSnapshot::default();for (id,source) in [("e1","s0"),("e2","s1")]{base.edges.push(edge(id,source));}
    let cold=protocol::apply_diff_cold(&Puzzle2dDiff{edges:Some(edges.clone()),..Default::default()},&base).unwrap().edges;
    funded_law("edges-source-rewrite",&base.edges,&edges,&cold,Some(&cold));

    let mut pairs=Puzzle2dKindCompatibilityDelta::default();
    pairs.modified=vec![Puzzle2dKindCompatibilityModification{id:key("p"),patch:Puzzle2dKindCompatibilityPatch{important:Some(true),..Default::default()}}];
    let mut base=Puzzle2dSnapshot::default();for id in ["o","p"]{base.meta.kind_compatibility.push(pair(id));}
    let patch=Puzzle2dMetaPatch{kind_compatibility:Some(pairs),..Default::default()};
    let cold=protocol::apply_diff_cold(&Puzzle2dDiff{meta:Some(patch.clone()),..Default::default()},&base).unwrap().meta;
    funded_law("pairs-modified",&base.meta,&patch,&cold,Some(&cold));
}

#[test]
fn funded_nodes_list_delta_applies_each_nested_handles_delta_and_refuses_before_any_write(){
    let node=|id:&str,handles:&[&str]|{let mut row=Puzzle2dNode::default();row.id=id.to_string().into();for handle in handles{let mut h=Puzzle2dHandle::default();h.id=handle.to_string().into();row.handles.push(h);}row};
    let removal=|id:&str|Puzzle2dHandlesDelta::removal_by_id(id.to_string(),0);
    for (label,first,second) in [("both-nodes-lose-a-handle","a1","b1"),("absent-handle-refused","missing","b1")]{
        let mut base=Puzzle2dSnapshot::default();for (id,handles) in [("a",&["a1","a2"][..]),("b",&["b1"][..]),("c",&[][..])]{base.nodes.push(node(id,handles));}
        let mut nodes=Puzzle2dNodesDelta::default();
        nodes.modified=vec![
            Puzzle2dNodeModification{id:"a".to_string().into(),patch:Puzzle2dNodePatch{x:Some(7.),handles:Some(removal(first)),..Default::default()}},
            Puzzle2dNodeModification{id:"b".to_string().into(),patch:Puzzle2dNodePatch{handles:Some(removal(second)),..Default::default()}},
            Puzzle2dNodeModification{id:"c".to_string().into(),patch:Puzzle2dNodePatch{y:Some(3.),..Default::default()}},
        ];
        let cold=protocol::apply_diff_cold(&Puzzle2dDiff{nodes:Some(nodes.clone()),..Default::default()},&base).ok().map(|post|post.nodes);
        assert_eq!(cold.is_some(),label=="both-nodes-lose-a-handle");
        let expected=cold.clone().unwrap_or_else(||base.nodes.clone());
        funded_law(label,&base.nodes,&nodes,&expected,cold.as_ref());
    }
}

fn node_row(id:&str)->Puzzle2dNode{Puzzle2dNode{id:id.to_string().into(),..Default::default()}}
fn edge_row(id:&str)->Puzzle2dEdge{Puzzle2dEdge{id:id.to_string().into(),..Default::default()}}
fn router_world(value:&serde_json::Value)->Puzzle2dSnapshot{
    let mut snapshot=Puzzle2dSnapshot::default();
    for row in value["nodes"].as_array().unwrap(){snapshot.nodes.push(Puzzle2dNode{x:row.get("x").map_or(0.0,num),..node_row(row["id"].as_str().unwrap())});}
    for row in value["edges"].as_array().unwrap(){snapshot.edges.push(edge_row(row.as_str().unwrap()));}
    for row in value["regions"].as_array().unwrap(){snapshot.target_regions.push(region(row.as_str().unwrap()));}
    if let Some(id)=value.get("manifestId"){snapshot.meta.manifest_id=Some(txt(id));}
    snapshot
}
fn pairs(value:Option<&serde_json::Value>)->Vec<(usize,String)>{value.map(|rows|rows.as_array().unwrap().iter().map(|row|(row[0].as_u64().unwrap() as usize,text(&row[1]))).collect()).unwrap_or_default()}
fn router_diff(value:&serde_json::Value)->Puzzle2dDiff{
    let mut diff=Puzzle2dDiff::default();
    let (inserted,removed)=(pairs(value.get("nodesInserted")),pairs(value.get("nodesRemoved")));
    let modified:Vec<(String,Puzzle2dNodePatch)>=value.get("nodesModified").map(|rows|rows.as_array().unwrap().iter().map(|row|(text(&row[0]),node_patch(&row[1]))).collect()).unwrap_or_default();
    if !inserted.is_empty()||!removed.is_empty()||!modified.is_empty(){
        let mut delta=Puzzle2dNodesDelta::default();
        delta.inserted=inserted.iter().map(|(index,id)|Puzzle2dNodeInsertion{index:*index,row:node_row(id)}).collect();
        delta.removed=removed.iter().map(|(index,id)|Puzzle2dNodeRemoval{id:id.clone().into(),index:*index}).collect();
        for (id,patch) in modified{delta=Puzzle2dNodesDelta::modification(id,patch);}
        diff.nodes=Some(delta);
    }
    let (inserted,removed)=(pairs(value.get("edgesInserted")),pairs(value.get("edgesRemoved")));
    if !inserted.is_empty()||!removed.is_empty(){
        let mut delta=Puzzle2dEdgesDelta::default();
        delta.inserted=inserted.iter().map(|(index,id)|Puzzle2dEdgeInsertion{index:*index,row:edge_row(id)}).collect();
        delta.removed=removed.iter().map(|(index,id)|Puzzle2dEdgeRemoval{id:id.clone().into(),index:*index}).collect();
        diff.edges=Some(delta);
    }
    let removed=pairs(value.get("regionsRemoved"));
    if !removed.is_empty(){let mut delta=Puzzle2dTargetRegionsDelta::default();delta.removed=removed.iter().map(|(index,id)|Puzzle2dTargetRegionRemoval{id:id.clone().into(),index:*index}).collect();diff.target_regions=Some(delta);}
    if let Some(id)=value.get("manifestId"){diff.meta=Some(Puzzle2dMetaPatch{manifest_id:Some(Some(txt(id))),..Default::default()});}
    diff
}

#[test]
fn funded_full_diff_cases_from_the_json_fixture_equal_the_cold_apply_and_the_oracle_under_exact_grants_and_cancel_without_leaks(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/🧭️router.json")).unwrap();
    let base=router_world(&fixture["base"]);
    for case in fixture["cases"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let diff=router_diff(&case["diff"]);
        match case["expected"].as_object(){
            Some(_)=>{let expected=router_world(&case["expected"]);let cold=protocol::apply_diff_cold(&diff,&base).unwrap();funded_law(id,&base,&diff,&expected,Some(&cold));}
            None=>{assert!(protocol::apply_diff_cold(&diff,&base).is_err(),"{id}: cold apply must refuse");funded_law(id,&base,&diff,&base,None);}
        }
    }
}

#[test]
fn funded_full_diff_without_fields_commits_in_one_paid_turn(){
    let base=router_world(&serde_json::json!({"nodes":[{"id":"a"}],"edges":[],"regions":[]}));
    let original=source(base.clone());let diff=source(Puzzle2dDiff::default());
    let mut post=PostFixture::new(base.clone());let mut owner=new_owner::<Puzzle2dSnapshot,Puzzle2dDiff>();
    let (admitted,_)=run_preflight(&mut owner,&diff,&original,&post,&base,None);
    assert_eq!(admitted,Some(true));
    run_commit(&mut owner,&diff,&original,&mut post);
    assert_eq!(&*post,&base);
    close_owner(&mut owner);assert!(owner.terminal_is_empty());
}

fn refused_foreign_field(foreign:Puzzle2dDiff){
    let base=router_world(&serde_json::json!({"nodes":[{"id":"a"}],"edges":[],"regions":[]}));
    let original=source(base.clone());let diff=source(foreign);let post=PostFixture::new(base.clone());
    let mut owner=new_owner::<Puzzle2dSnapshot,Puzzle2dDiff>();
    let mut accept=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<28,&mut accept);
    let mut turns=0;
    let error=loop{
        match owner.preflight_demand(diff.borrow(),original.borrow(),post.borrow(),BODY,UNITS){
            Err(error)=>break error,
            Ok(d)=>{let step=preflight(&mut owner,diff.borrow(),original.borrow(),post.borrow(),grant(d),&mut receiving);assert!(matches!(step,RetainedDiffPreflightStep::Progress(_)),"a foreign field must not settle the preflight");turns+=1;assert!(turns<16,"the foreign field was never refused");}
        }
    };
    assert!(format!("{error:?}").contains("UnsupportedOwner"),"unexpected refusal {error:?}");
    assert_eq!(post.borrow().get(),&base);
    close_owner(&mut owner);assert!(owner.terminal_is_empty());
}

#[test]
fn funded_full_diff_refuses_the_artifact_schema_and_camera_fields_through_the_owner_and_closes_empty(){
    refused_foreign_field(Puzzle2dDiff{artifact:Some(Box::new(Puzzle2dArtifact::default())),..Default::default()});
    refused_foreign_field(Puzzle2dDiff{schema:Some("s".to_string().into()),..Default::default()});
    refused_foreign_field(Puzzle2dDiff{camera:Some(Default::default()),..Default::default()});
}

fn refusal_of<R:RetireOwned+Sync+PartialEq+std::fmt::Debug+Clone+'static,D:RetainedDiffFragment<R>+Clone>(base:&R,patch:&D)->Option<(String,String)>{
    let original=source(base.clone());let diff=source(patch.clone());let post=PostFixture::new(base.clone());let mut owner=new_owner::<R,D>();
    let mut accept=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<28,&mut accept);
    let mut found=None;
    for _ in 0..100000{
        let d=owner.preflight_demand(diff.borrow(),original.borrow(),post.borrow(),BODY,UNITS).unwrap();
        match preflight(&mut owner,diff.borrow(),original.borrow(),post.borrow(),grant(d),&mut receiving){
            RetainedDiffPreflightStep::Admitted(_,rows)=>{drain(rows);break}
            RetainedDiffPreflightStep::Refused(_,rows)=>{found=rows.first().map(|row|(row.code.0.clone(),row.message.clone()));drain(rows);break}
            _=>{}
        }
    }
    close_owner(&mut owner);found
}

#[test]
fn funded_refusals_in_every_router_field_equal_the_cold_code_and_message_leave_the_post_untouched_and_cancel_without_leaks(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/🧭️router.json")).unwrap();
    let base=router_world(&fixture["base"]);
    let mut fields=std::collections::BTreeSet::new();
    for case in fixture["refusals"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();fields.insert(case["field"].as_str().unwrap().to_string());
        let diff=router_diff(&case["diff"]);let cold=protocol::apply_diff_cold(&diff,&base).expect_err("cold apply must refuse");
        assert_eq!(refusal_of(&base,&diff),Some((cold.code.as_str().to_string(),cold.message.to_string())),"{id}: refusal differs from the cold apply");
        funded_law(id,&base,&diff,&base,None);
    }
    assert_eq!(fields,["edges","nodes","regions"].iter().map(|field|field.to_string()).collect(),"every refusable router field needs a refusing case");
}
