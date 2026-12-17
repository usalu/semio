//! 🧪️ Funded retained Puzzle3d diff laws: every diff record is a retained clone, every row patch and every list delta fragment equals the cold apply and the independent JSON oracle under exact grants, refuses with the cold verdict, and leaks nothing when cancelled before any turn.
#[path="../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
#[path="../../../../../../../../../◻️2d/🧪️tests/🔗️source-custody/🦀️.rs"]
mod source_custody;
use post_fixture::PostFixture;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::retained_clone::{RetainedClone,RetainedCloneCursor,RetainedCloneGrant,RetainedCloneRef,RetainedCloneStep};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use semio_framework_value::{OriginalRetirementFailure,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value_clone_source_testing::{FixtureSource,drive::{drive,drive_reply}};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeDecodeProgress};
use semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode;
use semio_os_kernel as protocol;
use replication::retained::RetainedKeyBytes;
use protocol::{RetainedDiffFragment,RetainedDiffOwner,RetainedDiffPreflightStep,RetainedDone as Done,RetainedReply as Reply};
use semio_s_artifact_puzzle_3d_diff::*;
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_s_artifact_puzzle_3d_model::{kind_pair_key_byte,kind_pair_key_len,Puzzle3dArtifact,Puzzle3dAttraction,Puzzle3dKindCatalogs,Puzzle3dKindCompatibility,Puzzle3dMeta,Puzzle3dObject,Puzzle3dObjectAnchor,Puzzle3dCompatSpecificity,Puzzle3dReference,Puzzle3dReferenceSource,Puzzle3dScale,Puzzle3dTargetVolume,Puzzle3dVortex};
use std::fmt::Debug;
use std::sync::Arc;

const UNITS:u64=1<<20;
const BODY:usize=4096;
type Owner<S,D>=RetainedDiffOwner<S,D>;

fn corpus()->serde_json::Value{serde_json::from_str(fixture_text!("../../🧫️fixtures/🔣️.json")).unwrap()}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn denied(g:RetainedCloneGrant,d:RetirementDemand)->Vec<RetainedCloneGrant>{let mut grants=vec![RetainedCloneGrant{maximum_items:0,..g}];if d.copy_bytes>0{grants.push(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g});}if d.capacity_bytes>0{grants.push(RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g});}if d.release_bytes>0{grants.push(RetainedCloneGrant{maximum_release_bytes:d.release_bytes-1,..g});}if d.depth>0{grants.push(RetainedCloneGrant{maximum_depth:d.depth-1,..g});}grants}
fn source<T:RetireOwned+Sync+'static>(value:T)->FixtureSource<T>{FixtureSource::from_owner(value)}
fn drain<T:RetireOwned>(value:T){let mut owner=ControlledRetirement::new(value).map_err(|(e,_)|e).unwrap();while !owner.terminal_is_empty(){let d=owner.next_demand(BODY).unwrap();let units=owner.next_computational_work(BODY).unwrap();let step=drive(grant(d),units,|effect|owner.step(BODY,effect)).result.unwrap_or_else(|_|panic!("original retirement turn refused"));assert!(step.progress().fits(grant(d)));}}

fn preflight<S:RetireOwned+Sync+'static,D:RetainedDiffFragment<S>>(owner:&mut Owner<S,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,g:RetainedCloneGrant,receiving:&mut NativeDecodeControl<'_>)->RetainedDiffPreflightStep{
    drive_reply::<RetainedDiffPreflightStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightStep>,recover|->Result<Done<'_,RetainedDiffPreflightStep>,ValueError>{if recover{protocol::recover_preflight_retained_diff_into(owner,diff,original,post,BODY,UNITS,effect,&mut *receiving,reply)}else{protocol::preflight_retained_diff_into(owner,diff,original,post,BODY,UNITS,effect,&mut *receiving,reply)}}).result.unwrap_or_else(|_|panic!("original central preflight refused"))
}
fn commit<S:RetireOwned+Sync+'static,D:RetainedDiffFragment<S>>(owner:&mut Owner<S,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&mut PostFixture<S>,g:RetainedCloneGrant)->RetainedCloneStep{
    if owner.commit_requires_reply(){
        let(target,handback)=post.access(PagedOneItemPostMode::Mutable).unwrap().mutable_with_handback().unwrap();let mut handback=handback;
        drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_>,recover|owner.commit_handback_into(diff,original,target,handback.take(),None,BODY,UNITS,effect,reply,recover)).result.unwrap_or_else(|_|panic!("original central list commit refused"))
    }else{
        drive(g,UNITS,|effect|RetainedWorkPoll::Complete(protocol::commit_retained_diff(owner,diff,original,&mut *post,effect))).result.unwrap_or_else(|_|panic!("original central commit refused"))
    }
}
fn close_once<S,D:RetainedDiffFragment<S>>(owner:&mut Owner<S,D>,g:RetainedCloneGrant)->RetainedCloneStep{
    drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,UNITS,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect,reply:Reply<'_>,recover|->Result<Done<'_>,ValueError>{if recover{owner.recover_close_into(BODY,effect,reply)}else{owner.close_into(BODY,effect,reply)}}).result.unwrap_or_else(|_|panic!("original central close refused"))
}
fn close_owner<S,D:RetainedDiffFragment<S>>(owner:&mut Owner<S,D>){
    owner.begin_close();
    for _ in 0..100000{
        if owner.terminal_is_empty(){return}
        let d=owner.close_demand(BODY).unwrap();for denied in denied(grant(d),d){assert_eq!(close_once(owner,denied).progress(),Default::default());}assert!(close_once(owner,grant(d)).progress().fits(grant(d)));
    }
    panic!("central close stalled");
}
fn new_owner<S,D:RetainedDiffFragment<S>>()->Owner<S,D>{protocol::begin_retained_diff::<S,D>(grant(protocol::retained_diff_birth_demand::<S,D>()),&mut None).unwrap().unwrap().0}

struct Run<S>{admitted:Option<bool>,committed:bool,post:S,turns:usize,refusal:Option<(String,String)>,capacity:u64}
fn run<S:RetireOwned+Sync+Clone+PartialEq+Debug+'static,D:RetainedDiffFragment<S>+RetireOwned+Sync+Clone+'static>(base:&S,delta:&D,cancel:Option<usize>)->Run<S>{
    let diff=source(delta.clone());let original=source(base.clone());let mut post=PostFixture::new(base.clone());let mut owner=new_owner::<S,D>();
    let mut accept=|_:NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<28,&mut accept);
    let mut turns=0usize;let mut admitted=None;let mut refusal=None;let mut capacity=0u64;
    loop{
        if cancel==Some(turns){break}
        turns+=1;assert!(turns<200_000,"preflight stalled");
        let d=owner.preflight_demand(diff.borrow(),original.borrow(),post.borrow(),BODY,UNITS).unwrap();
        for denied in denied(grant(d),d){assert_eq!(preflight(&mut owner,diff.borrow(),original.borrow(),post.borrow(),denied,&mut receiving).progress(),Default::default(),"a denied preflight grant must change nothing");assert_eq!(owner.preflight_demand(diff.borrow(),original.borrow(),post.borrow(),BODY,UNITS).unwrap(),d,"a denied preflight grant must not move the quote");}
        let step=preflight(&mut owner,diff.borrow(),original.borrow(),post.borrow(),grant(d),&mut receiving);assert!(step.progress().fits(grant(d)));assert_eq!(post.borrow().get(),base,"preflight must not write");capacity+=(step.progress().retained_capacity_bytes+step.progress().copied_bytes) as u64;
        match step{RetainedDiffPreflightStep::Admitted(_,rows)=>{drain(rows);admitted=Some(true);break}RetainedDiffPreflightStep::Refused(_,rows)=>{refusal=rows.first().map(|row|(row.code.0.clone(),row.message.clone()));drain(rows);admitted=Some(false);break}_=>{}}
    }
    let mut committed=false;
    if admitted==Some(true){
        loop{
            if cancel==Some(turns){break}
            turns+=1;assert!(turns<200_000,"commit stalled");
            let d=owner.commit_demand(diff.borrow(),original.borrow(),post.mutable_read(),BODY).unwrap();let before=(*post).clone();
            for denied in denied(grant(d),d){assert_eq!(commit(&mut owner,diff.borrow(),original.borrow(),&mut post,denied).progress(),Default::default(),"a denied commit grant must change nothing");assert_eq!(*post,before,"a denied commit grant must not write");assert_eq!(owner.commit_demand(diff.borrow(),original.borrow(),post.mutable_read(),BODY).unwrap(),d,"a denied commit grant must not move the quote");}
            let step=commit(&mut owner,diff.borrow(),original.borrow(),&mut post,grant(d));assert!(step.progress().fits(grant(d)));
            if matches!(step,RetainedCloneStep::Complete(_)){committed=true;break}
        }
    }
    close_owner(&mut owner);assert!(owner.terminal_is_empty(),"owner custody after close");
    Run{admitted,committed,post:(*post).clone(),turns,refusal,capacity}
}

fn cancels_cleanly<S:RetireOwned+Sync+Clone+PartialEq+Debug+'static,D:RetainedDiffFragment<S>+RetireOwned+Sync+Clone+'static>(id:&str,base:&S,delta:&D,turns:usize){
    for stop in 0..=turns{let cancelled=run(base,delta,Some(stop));if stop<turns&&cancelled.admitted!=Some(true){assert_eq!(&cancelled.post,base,"{id}: cancelled preflight at turn {stop} wrote");}}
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
fn txt(value:&serde_json::Value)->String{value.as_str().unwrap().to_string()}
fn num(value:&serde_json::Value)->f64{value.as_f64().unwrap()}
fn flag(value:&serde_json::Value)->bool{value.as_bool().unwrap()}
fn vec3(value:&serde_json::Value)->[f64;3]{let a=value.as_array().unwrap();[num(&a[0]),num(&a[1]),num(&a[2])]}
fn vec4(value:&serde_json::Value)->[f64;4]{let a=value.as_array().unwrap();[num(&a[0]),num(&a[1]),num(&a[2]),num(&a[3])]}
macro_rules! tag{($ty:ty)=>{|value:&serde_json::Value|serde_json::from_value::<$ty>(value.clone()).unwrap()}}

fn vortex_patch(value:&serde_json::Value)->Puzzle3dVortexPatch{let v=&inflate(value);Puzzle3dVortexPatch{vortex_kind:nullable(v,"vortexKind",txt),label:nullable(v,"label",txt),position:field(v,"position",vec3),direction:nullable(v,"direction",vec3),radius:nullable(v,"radius",num),hidden:field(v,"hidden",flag),locked:field(v,"locked",flag)}}
fn object_patch(value:&serde_json::Value)->Puzzle3dObjectPatch{let v=&inflate(value);Puzzle3dObjectPatch{label:nullable(v,"label",txt),object_kind:nullable(v,"objectKind",txt),anchor:field(v,"anchor",tag!(Puzzle3dObjectAnchor)),origin:field(v,"origin",vec3),orientation:nullable(v,"orientation",vec4),scale:nullable(v,"scale",tag!(Puzzle3dScale)),mesh_url:nullable(v,"meshUrl",txt),vortices:field(v,"vortices",vortex_delta),hidden:field(v,"hidden",flag),locked:field(v,"locked",flag)}}
fn attraction_patch(value:&serde_json::Value)->Puzzle3dAttractionPatch{let v=&inflate(value);Puzzle3dAttractionPatch{attracting:field(v,"attracting",txt),attracted:field(v,"attracted",txt),gap:field(v,"gap",num),shift:field(v,"shift",num),rise:field(v,"rise",num),rotation:field(v,"rotation",num),turn:field(v,"turn",num),tilt:field(v,"tilt",num),x:field(v,"x",num),y:field(v,"y",num)}}
fn volume_patch(value:&serde_json::Value)->Puzzle3dTargetVolumePatch{let v=&inflate(value);Puzzle3dTargetVolumePatch{origin:field(v,"origin",vec3),orientation:nullable(v,"orientation",vec4),scale:nullable(v,"scale",tag!(Puzzle3dScale)),hidden:field(v,"hidden",flag),locked:field(v,"locked",flag)}}
fn reference_patch(value:&serde_json::Value)->Puzzle3dReferencePatch{let v=&inflate(value);Puzzle3dReferencePatch{source:field(v,"source",tag!(Puzzle3dReferenceSource)),origin:field(v,"origin",vec3),width_world:field(v,"widthWorld",num),locked:field(v,"locked",flag),hidden:field(v,"hidden",flag)}}
fn compatibility_patch(value:&serde_json::Value)->Puzzle3dKindCompatibilityPatch{let v=&inflate(value);Puzzle3dKindCompatibilityPatch{bidirectional:field(v,"bidirectional",flag),important:field(v,"important",flag),specificity:field(v,"specificity",tag!(Puzzle3dCompatSpecificity))}}
fn meta_patch(value:&serde_json::Value)->Puzzle3dMetaPatch{let v=&inflate(value);Puzzle3dMetaPatch{kind_catalogs:nullable(v,"kindCatalogs",tag!(Puzzle3dKindCatalogs)),kind_compatibility:field(v,"kindCompatibility",kind_delta)}}

macro_rules! delta_json{($delta:ident,$removal:ident,$insertion:ident,$relocation:ident,$modification:ident,$row:ty,$key:expr,$patch:expr,$value:expr)=>{{
    let v=inflate($value);let list=|name:&str|v.get(name).and_then(|rows|rows.as_array()).cloned().unwrap_or_default();
    $delta{
        removed:list("removed").iter().map(|e|$removal{id:($key)(&e[1]),index:e[0].as_u64().unwrap() as usize}).collect(),
        moved:list("moved").iter().map(|e|$relocation{id:($key)(&e[0]),from:e[1].as_u64().unwrap() as usize,to:e[2].as_u64().unwrap() as usize}).collect(),
        inserted:list("inserted").iter().map(|e|$insertion{index:e[0].as_u64().unwrap() as usize,row:row!($row,&e[1])}).collect(),
        modified:list("modified").iter().map(|e|$modification{id:($key)(&e[0]),patch:($patch)(&e[1])}).collect(),
    }
}}}
fn pair_of(value:&serde_json::Value)->Puzzle3dKindCompatibilityKey{Puzzle3dKindCompatibilityKey{source:txt(&value[0]),target:txt(&value[1])}}
fn vortex_delta(value:&serde_json::Value)->Puzzle3dVorticesDelta{delta_json!(Puzzle3dVorticesDelta,Puzzle3dVortexRemoval,Puzzle3dVortexInsertion,Puzzle3dVortexRelocation,Puzzle3dVortexModification,Puzzle3dVortex,txt,vortex_patch,value)}
fn object_delta(value:&serde_json::Value)->Puzzle3dObjectsDelta{delta_json!(Puzzle3dObjectsDelta,Puzzle3dObjectRemoval,Puzzle3dObjectInsertion,Puzzle3dObjectRelocation,Puzzle3dObjectModification,Puzzle3dObject,txt,object_patch,value)}
fn attraction_delta(value:&serde_json::Value)->Puzzle3dAttractionsDelta{delta_json!(Puzzle3dAttractionsDelta,Puzzle3dAttractionRemoval,Puzzle3dAttractionInsertion,Puzzle3dAttractionRelocation,Puzzle3dAttractionModification,Puzzle3dAttraction,txt,attraction_patch,value)}
fn volume_delta(value:&serde_json::Value)->Puzzle3dTargetVolumesDelta{delta_json!(Puzzle3dTargetVolumesDelta,Puzzle3dTargetVolumeRemoval,Puzzle3dTargetVolumeInsertion,Puzzle3dTargetVolumeRelocation,Puzzle3dTargetVolumeModification,Puzzle3dTargetVolume,txt,volume_patch,value)}
fn reference_delta(value:&serde_json::Value)->Puzzle3dReferencesDelta{delta_json!(Puzzle3dReferencesDelta,Puzzle3dReferenceRemoval,Puzzle3dReferenceInsertion,Puzzle3dReferenceRelocation,Puzzle3dReferenceModification,Puzzle3dReference,txt,reference_patch,value)}
fn kind_delta(value:&serde_json::Value)->Puzzle3dKindCompatibilityDelta{delta_json!(Puzzle3dKindCompatibilityDelta,Puzzle3dKindCompatibilityRemoval,Puzzle3dKindCompatibilityInsertion,Puzzle3dKindCompatibilityRelocation,Puzzle3dKindCompatibilityModification,Puzzle3dKindCompatibility,pair_of,compatibility_patch,value)}

fn cold<P:Clone,T>(diff:&Puzzle3dDiff,base:Puzzle3dSnapshot,read:impl Fn(&Puzzle3dSnapshot)->T)->T where P:Sized{read(&protocol::apply_diff_cold(diff,&base).unwrap())}

fn cold_try<T>(diff:&Puzzle3dDiff,base:Puzzle3dSnapshot,read:impl Fn(&Puzzle3dSnapshot)->T)->Option<T>{protocol::apply_diff_cold(diff,&base).ok().map(|post|read(&post))}

fn funded_law<R,D>(id:&str,base:&R,patch:&D,expected:&R,cold:Option<&R>)
where R:RetireOwned+Sync+Clone+PartialEq+Debug+'static,D:RetainedDiffFragment<R>+RetireOwned+Sync+Clone+'static{
    let outcome=run(base,patch,None);
    assert_eq!(outcome.admitted,Some(cold.is_some()),"{id}: admission");
    match cold{
        Some(cold)=>{assert!(outcome.committed,"{id}: committed");assert_eq!(&outcome.post,expected,"{id}: funded post differs from the JSON oracle");assert_eq!(&outcome.post,cold,"{id}: funded post differs from the cold apply");assert!(outcome.turns>2,"{id}: exchange must be funded turn by turn");}
        None=>assert_eq!(&outcome.post,base,"{id}: a refused fragment must not write"),
    }
    cancels_cleanly(id,base,patch,outcome.turns);
}
fn admitted(case:&serde_json::Value)->bool{case["admitted"].as_bool().unwrap_or(true)}
fn snapshot()->Puzzle3dSnapshot{Puzzle3dSnapshot::default()}

#[test]
fn funded_vortex_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["vortices"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!(Puzzle3dVortex,&case["base"]);let patch=vortex_patch(&case["patch"]);let expected=row!(Puzzle3dVortex,&case["expected"]);
        let mut shot=snapshot();let mut host=row!(Puzzle3dObject,&serde_json::json!({"id":"host"}));host.vortices.push(base.clone());shot.objects.push(host);
        let diff=Puzzle3dDiff{objects:Some(Puzzle3dObjectsDelta::modification("host".to_string(),Puzzle3dObjectPatch{vortices:Some(Puzzle3dVorticesDelta::modification(base.id.clone(),patch.clone())),..Default::default()})),..Default::default()};
        let cold=cold::<(),_>(&diff,shot,|post|post.objects[0].vortices[0].clone());
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_object_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["objects"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!(Puzzle3dObject,&case["base"]);let patch=object_patch(&case["patch"]);let expected=row!(Puzzle3dObject,&case["expected"]);
        let mut shot=snapshot();shot.objects.push(base.clone());
        let cold=cold_try(&Puzzle3dDiff{objects:Some(Puzzle3dObjectsDelta::modification(base.id.clone(),patch.clone())),..Default::default()},shot,|post|post.objects[0].clone());
        assert_eq!(cold.is_some(),admitted(case),"{id}: cold admission differs from the JSON oracle");
        funded_law(id,&base,&patch,&expected,cold.as_ref());
    }
}

#[test]
fn funded_attraction_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["attractions"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!(Puzzle3dAttraction,&case["base"]);let patch=attraction_patch(&case["patch"]);let expected=row!(Puzzle3dAttraction,&case["expected"]);
        let mut shot=snapshot();shot.attractions.push(base.clone());
        let cold=cold::<(),_>(&Puzzle3dDiff{attractions:Some(Puzzle3dAttractionsDelta::modification(base.id.clone(),patch.clone())),..Default::default()},shot,|post|post.attractions[0].clone());
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_target_volume_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["targetVolumes"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!(Puzzle3dTargetVolume,&case["base"]);let patch=volume_patch(&case["patch"]);let expected=row!(Puzzle3dTargetVolume,&case["expected"]);
        let mut shot=snapshot();shot.target_volumes.push(base.clone());
        let cold=cold::<(),_>(&Puzzle3dDiff{target_volumes:Some(Puzzle3dTargetVolumesDelta::modification(base.id.clone(),patch.clone())),..Default::default()},shot,|post|post.target_volumes[0].clone());
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_reference_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["references"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!(Puzzle3dReference,&case["base"]);let patch=reference_patch(&case["patch"]);let expected=row!(Puzzle3dReference,&case["expected"]);
        let mut shot=snapshot();shot.references.push(base.clone());
        let cold=cold::<(),_>(&Puzzle3dDiff{references:Some(Puzzle3dReferencesDelta::modification(base.id.clone(),patch.clone())),..Default::default()},shot,|post|post.references[0].clone());
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_kind_compatibility_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["kindCompatibility"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!(Puzzle3dKindCompatibility,&case["base"]);let patch=compatibility_patch(&case["patch"]);let expected=row!(Puzzle3dKindCompatibility,&case["expected"]);
        let mut shot=snapshot();shot.meta.kind_compatibility.push(base.clone());
        let cold=cold::<(),_>(&Puzzle3dDiff{meta:Some(Puzzle3dMetaPatch{kind_compatibility:Some(Puzzle3dKindCompatibilityDelta::modification(Puzzle3dKindCompatibilityKey{source:base.source.clone(),target:base.target.clone()},patch.clone())),..Default::default()}),..Default::default()},shot,|post|post.meta.kind_compatibility[0].clone());
        funded_law(id,&base,&patch,&expected,Some(&cold));
    }
}

#[test]
fn funded_meta_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    for case in corpus()["meta"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!(Puzzle3dMeta,&case["base"]);let patch=meta_patch(&case["patch"]);let expected=row!(Puzzle3dMeta,&case["expected"]);
        let mut shot=snapshot();shot.meta=base.clone();
        let cold=cold_try(&Puzzle3dDiff{meta:Some(patch.clone()),..Default::default()},shot,|post|post.meta.clone());
        assert_eq!(cold.is_some(),admitted(case),"{id}: cold admission differs from the JSON oracle");
        funded_law(id,&base,&patch,&expected,cold.as_ref());
    }
}

#[test]
fn staged_bytes_grow_with_the_authored_text_and_never_with_the_untouched_row(){
    let paid=|untouched:usize,authored:usize|{let base=row!(Puzzle3dObject,&serde_json::json!({"id":"o","meshUrl":"u".repeat(untouched)}));let patch=Puzzle3dObjectPatch{hidden:Some(true),label:Some(Some("l".repeat(authored))),..Default::default()};let outcome=run(&base,&patch,None);assert_eq!(outcome.admitted,Some(true));outcome.capacity};
    assert_eq!(paid(8,8),paid(6000,8),"an untouched row field must not be staged");
    assert!(paid(8,6000)>paid(8,8),"the staged bytes must grow with the authored text");
}

trait Kind{
    type Row:RetireOwned+Sync+Clone+PartialEq+Debug+'static;
    type Delta:RetainedDiffFragment<Vec<Self::Row>>+RetireOwned+Sync+Clone+Debug+'static;
    const NESTED:bool;
    fn row(id:&str)->Self::Row;
    fn id(row:&Self::Row)->String;
    fn marked(row:&Self::Row)->bool;
    fn delta(removed:&[(String,usize)],moved:&[(String,usize,usize)],inserted:&[(usize,String)],modified:&[String])->Self::Delta;
    fn embed(rows:&[Self::Row],delta:&Self::Delta)->(Puzzle3dSnapshot,Puzzle3dDiff);
    fn rows(post:&Puzzle3dSnapshot)->Vec<Self::Row>;
}
fn cold_list<K:Kind>(base:&[K::Row],delta:&K::Delta)->Result<Vec<K::Row>,(String,String)>{
    let(shot,diff)=K::embed(base,delta);
    protocol::apply_diff_cold(&diff,&shot).map(|post|K::rows(&post)).map_err(|error|(error.code.as_str().to_string(),error.message.clone()))
}
macro_rules! kind{($kind:ident,$row:ty,$delta:ident,$removal:ident,$insertion:ident,$relocation:ident,$modification:ident,$nested:expr,$build:expr,$id:expr,$key:expr,$mark:expr,$marked:expr,$embed:expr,$rows:expr)=>{
    struct $kind;
    impl Kind for $kind{
        type Row=$row;type Delta=$delta;const NESTED:bool=$nested;
        fn row(id:&str)->$row{($build)(id)}
        fn id(row:&$row)->String{($id)(row)}
        fn marked(row:&$row)->bool{($marked)(row)}
        fn delta(removed:&[(String,usize)],moved:&[(String,usize,usize)],inserted:&[(usize,String)],modified:&[String])->$delta{
            $delta{removed:removed.iter().map(|(id,index)|$removal{id:($key)(id),index:*index}).collect(),moved:moved.iter().map(|(id,from,to)|$relocation{id:($key)(id),from:*from,to:*to}).collect(),inserted:inserted.iter().map(|(index,id)|$insertion{index:*index,row:($build)(id)}).collect(),modified:modified.iter().map(|id|$modification{id:($key)(id),patch:($mark)()}).collect()}
        }
        fn embed(rows:&[$row],delta:&$delta)->(Puzzle3dSnapshot,Puzzle3dDiff){($embed)(rows,delta)}
        fn rows(post:&Puzzle3dSnapshot)->Vec<$row>{($rows)(post)}
    }
}}
fn string(id:&str)->String{id.to_string()}
kind!(Vortices,Puzzle3dVortex,Puzzle3dVorticesDelta,Puzzle3dVortexRemoval,Puzzle3dVortexInsertion,Puzzle3dVortexRelocation,Puzzle3dVortexModification,true,
    |id:&str|row!(Puzzle3dVortex,&serde_json::json!({"id":id})),|row:&Puzzle3dVortex|row.id.clone(),string,||Puzzle3dVortexPatch{hidden:Some(true),..Default::default()},|row:&Puzzle3dVortex|row.hidden,
    |rows:&[Puzzle3dVortex],delta:&Puzzle3dVorticesDelta|{let mut shot=snapshot();let mut host=row!(Puzzle3dObject,&serde_json::json!({"id":"host"}));host.vortices=rows.to_vec();shot.objects.push(host);(shot,Puzzle3dDiff{objects:Some(Puzzle3dObjectsDelta::modification("host".to_string(),Puzzle3dObjectPatch{vortices:Some(delta.clone()),..Default::default()})),..Default::default()})},
    |post:&Puzzle3dSnapshot|post.objects[0].vortices.clone());
kind!(Objects,Puzzle3dObject,Puzzle3dObjectsDelta,Puzzle3dObjectRemoval,Puzzle3dObjectInsertion,Puzzle3dObjectRelocation,Puzzle3dObjectModification,false,
    |id:&str|row!(Puzzle3dObject,&serde_json::json!({"id":id})),|row:&Puzzle3dObject|row.id.clone(),string,||Puzzle3dObjectPatch{hidden:Some(true),..Default::default()},|row:&Puzzle3dObject|row.hidden,
    |rows:&[Puzzle3dObject],delta:&Puzzle3dObjectsDelta|{let mut shot=snapshot();shot.objects=rows.to_vec();(shot,Puzzle3dDiff{objects:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle3dSnapshot|post.objects.clone());
kind!(Attractions,Puzzle3dAttraction,Puzzle3dAttractionsDelta,Puzzle3dAttractionRemoval,Puzzle3dAttractionInsertion,Puzzle3dAttractionRelocation,Puzzle3dAttractionModification,false,
    |id:&str|row!(Puzzle3dAttraction,&serde_json::json!({"id":id,"attracting":"a","attracted":"b"})),|row:&Puzzle3dAttraction|row.id.clone(),string,||Puzzle3dAttractionPatch{gap:Some(9.0),..Default::default()},|row:&Puzzle3dAttraction|row.gap==9.0,
    |rows:&[Puzzle3dAttraction],delta:&Puzzle3dAttractionsDelta|{let mut shot=snapshot();shot.attractions=rows.to_vec();(shot,Puzzle3dDiff{attractions:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle3dSnapshot|post.attractions.clone());
kind!(TargetVolumes,Puzzle3dTargetVolume,Puzzle3dTargetVolumesDelta,Puzzle3dTargetVolumeRemoval,Puzzle3dTargetVolumeInsertion,Puzzle3dTargetVolumeRelocation,Puzzle3dTargetVolumeModification,false,
    |id:&str|row!(Puzzle3dTargetVolume,&serde_json::json!({"id":id})),|row:&Puzzle3dTargetVolume|row.id.clone(),string,||Puzzle3dTargetVolumePatch{hidden:Some(true),..Default::default()},|row:&Puzzle3dTargetVolume|row.hidden,
    |rows:&[Puzzle3dTargetVolume],delta:&Puzzle3dTargetVolumesDelta|{let mut shot=snapshot();shot.target_volumes=rows.to_vec();(shot,Puzzle3dDiff{target_volumes:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle3dSnapshot|post.target_volumes.clone());
kind!(References,Puzzle3dReference,Puzzle3dReferencesDelta,Puzzle3dReferenceRemoval,Puzzle3dReferenceInsertion,Puzzle3dReferenceRelocation,Puzzle3dReferenceModification,false,
    |id:&str|row!(Puzzle3dReference,&serde_json::json!({"id":id,"source":{"url":"u"}})),|row:&Puzzle3dReference|row.id.clone(),string,||Puzzle3dReferencePatch{hidden:Some(true),..Default::default()},|row:&Puzzle3dReference|row.hidden,
    |rows:&[Puzzle3dReference],delta:&Puzzle3dReferencesDelta|{let mut shot=snapshot();shot.references=rows.to_vec();(shot,Puzzle3dDiff{references:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle3dSnapshot|post.references.clone());
fn pair_key(id:&str)->Puzzle3dKindCompatibilityKey{Puzzle3dKindCompatibilityKey{source:id.to_string(),target:id.to_string()}}
kind!(KindCompatibility,Puzzle3dKindCompatibility,Puzzle3dKindCompatibilityDelta,Puzzle3dKindCompatibilityRemoval,Puzzle3dKindCompatibilityInsertion,Puzzle3dKindCompatibilityRelocation,Puzzle3dKindCompatibilityModification,true,
    |id:&str|row!(Puzzle3dKindCompatibility,&serde_json::json!({"source":id,"target":id})),|row:&Puzzle3dKindCompatibility|row.source.clone(),pair_key,||Puzzle3dKindCompatibilityPatch{important:Some(true),..Default::default()},|row:&Puzzle3dKindCompatibility|row.important,
    |rows:&[Puzzle3dKindCompatibility],delta:&Puzzle3dKindCompatibilityDelta|{let mut shot=snapshot();shot.meta.kind_compatibility=rows.to_vec();(shot,Puzzle3dDiff{meta:Some(Puzzle3dMetaPatch{kind_compatibility:Some(delta.clone()),..Default::default()}),..Default::default()})},
    |post:&Puzzle3dSnapshot|post.meta.kind_compatibility.clone());

fn texts(value:&serde_json::Value)->Vec<String>{value.as_array().unwrap().iter().map(|item|txt(&inflate(item))).collect()}
fn list_law<K:Kind>(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/📋️lists.json")).unwrap();
    for case in law["cases"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base_ids=texts(&case["base"]);
        let removed:Vec<(String,usize)>=case["removed"].as_array().unwrap().iter().map(|at|{let at=at.as_u64().unwrap() as usize;(base_ids.get(at).cloned().unwrap_or_default(),at)}).collect();
        let moved:Vec<(String,usize,usize)>=case["moved"].as_array().unwrap().iter().map(|pair|{let from=pair[0].as_u64().unwrap() as usize;(base_ids[from].clone(),from,pair[1].as_u64().unwrap() as usize)}).collect();
        let inserted:Vec<(usize,String)>=case["inserted"].as_array().unwrap().iter().map(|pair|(pair[0].as_u64().unwrap() as usize,txt(&inflate(&pair[1])))).collect();
        let modified=texts(&case["modified"]);
        let expected=case["expected"].as_array().map(|_|texts(&case["expected"]));
        let base:Vec<K::Row>=base_ids.iter().map(|id|K::row(id)).collect();
        let delta=K::delta(&removed,&moved,&inserted,&modified);
        let cold=cold_list::<K>(&base,&delta);
        assert_eq!(cold.is_ok(),expected.is_some(),"{id}: cold admission differs from the JSON oracle");
        let outcome=run(&base,&delta,None);
        assert_eq!(outcome.admitted,Some(expected.is_some()),"{id}: funded admission differs from the JSON oracle");
        match(&cold,&expected){
            (Ok(cold),Some(expected))=>{
                assert!(outcome.committed,"{id}: committed");
                assert_eq!(&outcome.post,cold,"{id}: funded post differs from the cold apply");
                assert_eq!(&outcome.post.iter().map(K::id).collect::<Vec<_>>(),expected,"{id}: funded post differs from the JSON oracle");
                for row in &outcome.post{assert_eq!(K::marked(row),modified.contains(&K::id(row)),"{id}: modification of {}",K::id(row));}
            }
            (Err(error),None)=>{
                assert_eq!(&outcome.post,&base,"{id}: a refused list must not write");
                if !K::NESTED{assert_eq!(outcome.refusal.as_ref(),Some(error),"{id}: refusal differs from the cold verdict");}
            }
            _=>unreachable!(),
        }
        cancels_cleanly(id,&base,&delta,outcome.turns);
    }
}
#[test] fn funded_vortices_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<Vortices>()}
#[test] fn funded_objects_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<Objects>()}
#[test] fn funded_attractions_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<Attractions>()}
#[test] fn funded_target_volumes_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<TargetVolumes>()}
#[test] fn funded_references_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<References>()}
#[test] fn funded_kind_compatibility_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<KindCompatibility>()}

#[test]
fn kind_pair_key_bytes_agree_between_the_row_and_its_key_and_separate_ambiguous_splits(){
    let bytes=|len:usize,at:&dyn Fn(usize)->u8|(0..len).map(at).collect::<Vec<u8>>();
    for(source,target)in [("a","b"),("ab","c"),("a","bc"),("","abc"),("abc",""),("","")]{
        let row=row!(Puzzle3dKindCompatibility,&serde_json::json!({"source":source,"target":target}));let key=Puzzle3dKindCompatibilityKey{source:source.to_string(),target:target.to_string()};
        assert_eq!(bytes(row.key_len(),&|at|row.key_byte(at)),bytes(key.key_len(),&|at|key.key_byte(at)));
        assert_eq!(row.key_len(),kind_pair_key_len(source,target));
        assert_eq!(bytes(row.key_len(),&|at|row.key_byte(at)),bytes(kind_pair_key_len(source,target),&|at|kind_pair_key_byte(source,target,at)));
    }
    let key=|source:&str,target:&str|{let key=Puzzle3dKindCompatibilityKey{source:source.to_string(),target:target.to_string()};bytes(key.key_len(),&|at|key.key_byte(at))};
    assert_ne!(key("ab","c"),key("a","bc"));
}

fn is_retained_clone<T:RetainedClone+RetireOwned>(){}

#[test]
fn every_puzzle3d_diff_record_is_a_retained_clone_and_an_owned_retirement(){
    is_retained_clone::<Puzzle3dDiff>();is_retained_clone::<Puzzle3dKindCompatibilityKey>();
    is_retained_clone::<Puzzle3dVortexPatch>();is_retained_clone::<Puzzle3dObjectPatch>();is_retained_clone::<Puzzle3dAttractionPatch>();is_retained_clone::<Puzzle3dTargetVolumePatch>();is_retained_clone::<Puzzle3dReferencePatch>();is_retained_clone::<Puzzle3dKindCompatibilityPatch>();is_retained_clone::<Puzzle3dMetaPatch>();
    is_retained_clone::<Puzzle3dVorticesDelta>();is_retained_clone::<Puzzle3dObjectsDelta>();is_retained_clone::<Puzzle3dAttractionsDelta>();is_retained_clone::<Puzzle3dTargetVolumesDelta>();is_retained_clone::<Puzzle3dReferencesDelta>();is_retained_clone::<Puzzle3dKindCompatibilityDelta>();
    is_retained_clone::<Puzzle3dVortexRemoval>();is_retained_clone::<Puzzle3dVortexInsertion>();is_retained_clone::<Puzzle3dVortexRelocation>();is_retained_clone::<Puzzle3dVortexModification>();
    is_retained_clone::<Puzzle3dObjectRemoval>();is_retained_clone::<Puzzle3dObjectInsertion>();is_retained_clone::<Puzzle3dObjectRelocation>();is_retained_clone::<Puzzle3dObjectModification>();
    is_retained_clone::<Puzzle3dAttractionRemoval>();is_retained_clone::<Puzzle3dAttractionInsertion>();is_retained_clone::<Puzzle3dAttractionRelocation>();is_retained_clone::<Puzzle3dAttractionModification>();
    is_retained_clone::<Puzzle3dTargetVolumeRemoval>();is_retained_clone::<Puzzle3dTargetVolumeInsertion>();is_retained_clone::<Puzzle3dTargetVolumeRelocation>();is_retained_clone::<Puzzle3dTargetVolumeModification>();
    is_retained_clone::<Puzzle3dReferenceRemoval>();is_retained_clone::<Puzzle3dReferenceInsertion>();is_retained_clone::<Puzzle3dReferenceRelocation>();is_retained_clone::<Puzzle3dReferenceModification>();
    is_retained_clone::<Puzzle3dKindCompatibilityRemoval>();is_retained_clone::<Puzzle3dKindCompatibilityInsertion>();is_retained_clone::<Puzzle3dKindCompatibilityRelocation>();is_retained_clone::<Puzzle3dKindCompatibilityModification>();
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
fn clone_round_trip<T:RetainedClone+RetireOwned+Clone+PartialEq+Debug+Send+Sync+'static>(value:T){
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

fn populated()->Puzzle3dDiff{
    let law=corpus();
    let object=row!(Puzzle3dObject,&law["objects"][0]["expected"]);
    let mut shot=snapshot();shot.objects.push(object.clone());shot.attractions.push(row!(Puzzle3dAttraction,&law["attractions"][0]["expected"]));shot.target_volumes.push(row!(Puzzle3dTargetVolume,&law["targetVolumes"][0]["expected"]));shot.references.push(row!(Puzzle3dReference,&law["references"][0]["expected"]));shot.meta=row!(Puzzle3dMeta,&law["meta"][0]["expected"]);shot.meta.kind_compatibility.push(row!(Puzzle3dKindCompatibility,&law["kindCompatibility"][0]["expected"]));
    let vortices=Puzzle3dVorticesDelta{inserted:vec![Puzzle3dVortexInsertion{index:0,row:Vortices::row("v")}],removed:vec![Puzzle3dVortexRemoval{id:"gone".to_string(),index:1}],moved:vec![Puzzle3dVortexRelocation{id:"moved".to_string(),from:0,to:2}],modified:vec![Puzzle3dVortexModification{id:"v".to_string(),patch:vortex_patch(&law["vortices"][0]["patch"])}]};
    let objects=Puzzle3dObjectsDelta{inserted:vec![Puzzle3dObjectInsertion{index:0,row:object.clone()}],modified:vec![Puzzle3dObjectModification{id:"o".to_string(),patch:Puzzle3dObjectPatch{vortices:Some(vortices),..object_patch(&law["objects"][0]["patch"])}}],..Default::default()};
    let attractions=Puzzle3dAttractionsDelta{inserted:vec![Puzzle3dAttractionInsertion{index:0,row:shot.attractions[0].clone()}],modified:vec![Puzzle3dAttractionModification{id:"t".to_string(),patch:attraction_patch(&law["attractions"][0]["patch"])}],..Default::default()};
    let volumes=Puzzle3dTargetVolumesDelta{modified:vec![Puzzle3dTargetVolumeModification{id:"w".to_string(),patch:volume_patch(&law["targetVolumes"][0]["patch"])}],..Default::default()};
    let references=Puzzle3dReferencesDelta{modified:vec![Puzzle3dReferenceModification{id:"r".to_string(),patch:reference_patch(&law["references"][0]["patch"])}],..Default::default()};
    let mut meta=meta_patch(&law["meta"][0]["patch"]);meta.kind_compatibility=Some(Puzzle3dKindCompatibilityDelta::removal_by_id(pair_key("a"),0));
    Puzzle3dDiff{artifact:Some(Box::new(Puzzle3dArtifact::from_snapshot(shot))),schema:Some("schema".to_string()),domain:Some("domain".to_string()),meta:Some(meta),objects:Some(objects),attractions:Some(attractions),target_volumes:Some(volumes),references:Some(references)}
}

#[test]
fn every_populated_puzzle3d_diff_field_clones_under_exact_grants_and_retires_within_the_turn_bound(){
    let full=populated();
    let none=||Puzzle3dDiff::default();
    for diff in [
        none(),
        Puzzle3dDiff{artifact:full.artifact.clone(),..none()},
        Puzzle3dDiff{schema:full.schema.clone(),domain:full.domain.clone(),..none()},
        Puzzle3dDiff{meta:full.meta.clone(),..none()},
        Puzzle3dDiff{objects:full.objects.clone(),..none()},
        Puzzle3dDiff{attractions:full.attractions.clone(),..none()},
        Puzzle3dDiff{target_volumes:full.target_volumes.clone(),..none()},
        Puzzle3dDiff{references:full.references.clone(),..none()},
    ]{clone_round_trip(diff)}
}

fn overlay(base:&serde_json::Value,patch:&serde_json::Value)->serde_json::Value{let mut world=base.clone();for(key,value)in patch.as_object().unwrap(){world[key]=value.clone();}world}
fn world(value:&serde_json::Value)->Puzzle3dSnapshot{let mut shot=serde_json::to_value(Puzzle3dSnapshot::default()).unwrap();for(key,part)in value.as_object().unwrap(){shot[key]=inflate(part);}serde_json::from_value(shot).unwrap()}
fn router_diff(value:&serde_json::Value)->Puzzle3dDiff{
    Puzzle3dDiff{domain:field(value,"domain",txt),meta:field(value,"meta",meta_patch),objects:field(value,"objects",object_delta),attractions:field(value,"attractions",attraction_delta),target_volumes:field(value,"targetVolumes",volume_delta),references:field(value,"references",reference_delta),..Default::default()}
}

#[test]
fn funded_full_diff_cases_from_the_json_fixture_equal_the_cold_apply_and_the_oracle_under_exact_grants_and_cancel_without_leaks(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/🧭️router.json")).unwrap();
    let base=world(&fixture["base"]);
    for case in fixture["cases"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let diff=router_diff(&case["diff"]);let cold=protocol::apply_diff_cold(&diff,&base);
        match case["expected"].as_object(){
            Some(_)=>{let expected=world(&overlay(&fixture["base"],&case["expected"]));assert_eq!(cold.as_ref().ok(),Some(&expected),"{id}: cold apply differs from the JSON oracle");funded_law(id,&base,&diff,&expected,cold.as_ref().ok());}
            None=>{assert!(cold.is_err(),"{id}: cold apply must refuse");funded_law(id,&base,&diff,&base,None);}
        }
    }
}

#[test]
fn funded_empty_full_diff_takes_one_router_turn_per_phase_and_the_unauthored_owners_are_refused(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/🧭️router.json")).unwrap();
    let base=world(&fixture["base"]);
    let empty=Puzzle3dDiff::default();
    let outcome=run(&base,&empty,None);
    assert_eq!(outcome.admitted,Some(true));assert!(outcome.committed);assert_eq!(outcome.post,base);assert_eq!(outcome.turns,7,"an empty diff takes the owner's six preflight turns (bind diff, bind original, bind post, the router's single route-0 turn, message ledger, admission) and one commit turn, never one per absent field");
    cancels_cleanly("empty",&base,&empty,outcome.turns);
    for foreign in [Puzzle3dDiff{artifact:Some(Box::new(Puzzle3dArtifact::from_snapshot(base.clone()))),..Default::default()},Puzzle3dDiff{schema:Some("schema".to_string()),..Default::default()}]{
        let original=source(base.clone());let diff=source(foreign);let fresh=PostFixture::new(base.clone());
        let apply=<Puzzle3dDiffApply as protocol::RetainedDiffApply<Puzzle3dSnapshot,Puzzle3dDiff>>::new();
        assert!(protocol::RetainedDiffApply::preflight_demand(&apply,diff.borrow(),original.borrow(),fresh.borrow(),BODY,UNITS).is_err(),"artifact and schema are never authored by a mutation");
    }
}

fn projects_by_value<S:semio_framework_value_snapshot_projection::snapshot_projection::SnapshotProjection<Output=S>>(){}
fn is_retained_diff<S,D:protocol::RetainedDiff<S>>(){}

#[test]
fn the_puzzle3d_snapshot_projects_by_value_is_a_retained_clone_and_its_diff_is_a_retained_diff(){
    projects_by_value::<Puzzle3dSnapshot>();is_retained_clone::<Puzzle3dSnapshot>();is_retained_diff::<Puzzle3dSnapshot,Puzzle3dDiff>();
}

#[test]
fn funded_refusals_in_every_router_field_equal_the_cold_code_and_message_leave_the_post_untouched_and_cancel_without_leaks(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/🧭️router.json")).unwrap();
    let base=world(&fixture["base"]);
    let mut fields=std::collections::BTreeSet::new();
    for case in fixture["refusals"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();fields.insert(case["field"].as_str().unwrap().to_string());
        let diff=router_diff(&case["diff"]);let cold=protocol::apply_diff_cold(&diff,&base).expect_err("cold apply must refuse");
        let outcome=run(&base,&diff,None);
        assert_eq!(outcome.admitted,Some(false),"{id}: admission");assert!(!outcome.committed,"{id}: committed");
        assert_eq!(outcome.refusal,Some((cold.code.as_str().to_string(),cold.message.to_string())),"{id}: refusal differs from the cold apply");
        assert_eq!(outcome.post,base,"{id}: a refused diff must not write");
        cancels_cleanly(id,&base,&diff,outcome.turns);
    }
    assert_eq!(fields,["attractions","meta","objects","references","targetVolumes"].iter().map(|field|field.to_string()).collect(),"every refusable router field needs a refusing case");
}
