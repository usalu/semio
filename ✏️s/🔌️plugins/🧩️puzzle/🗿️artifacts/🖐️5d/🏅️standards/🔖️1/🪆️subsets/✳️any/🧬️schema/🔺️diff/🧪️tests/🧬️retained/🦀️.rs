//! 🧪️ Funded retained Puzzle5d diff laws: every diff record is a retained clone, every row patch and every list delta fragment equals the cold apply and the independent JSON oracle under exact grants, refuses with the cold verdict, and leaks nothing when cancelled before any turn.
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
use semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::diff::*;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::{kind_pair_key_byte,kind_pair_key_len,Puzzle5dCompatSpecificity,Puzzle5dFastener,Puzzle5dGrip,Puzzle5dGrip2d,Puzzle5dGrip3d,Puzzle5dKindCompatibility,Puzzle5dMeta,Puzzle5dPart,Puzzle5dPart2d,Puzzle5dPart3d,Puzzle5dPartAnchor,Puzzle5dScale,Puzzle5dTargetVolume};
use semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::schema::snapshot::{Puzzle5dParts,Puzzle5dSnapshot};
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

fn part_2d_patch(value:&serde_json::Value)->Puzzle5dPart2dPatch{let v=&inflate(value);Puzzle5dPart2dPatch{x:field(v,"x",num),y:field(v,"y",num),shape:nullable(v,"shape",txt),radius:nullable(v,"radius",num),width:nullable(v,"width",num),height:nullable(v,"height",num),text:nullable(v,"text",txt),icon_kind:nullable(v,"iconKind",txt),hidden:nullable(v,"hidden",flag),locked:nullable(v,"locked",flag)}}
fn part_3d_patch(value:&serde_json::Value)->Puzzle5dPart3dPatch{let v=&inflate(value);Puzzle5dPart3dPatch{origin:field(v,"origin",vec3),mesh_url:nullable(v,"meshUrl",txt),orientation:nullable(v,"orientation",vec4),scale:nullable(v,"scale",tag!(Puzzle5dScale)),label:nullable(v,"label",txt)}}
fn grip_2d_patch(value:&serde_json::Value)->Puzzle5dGrip2dPatch{let v=&inflate(value);Puzzle5dGrip2dPatch{angle:field(v,"angle",num),grip_kind:nullable(v,"gripKind",txt),radius:nullable(v,"radius",num)}}
fn grip_3d_patch(value:&serde_json::Value)->Puzzle5dGrip3dPatch{let v=&inflate(value);Puzzle5dGrip3dPatch{position:field(v,"position",vec3),direction:nullable(v,"direction",vec3),radius:nullable(v,"radius",num),label:nullable(v,"label",txt)}}
fn grip_patch(value:&serde_json::Value)->Puzzle5dGripPatch{let v=&inflate(value);Puzzle5dGripPatch{grip_kind:nullable(v,"gripKind",txt),grip_2d:field(v,"grip2d",grip_2d_patch),grip_3d:field(v,"grip3d",grip_3d_patch)}}
fn part_patch(value:&serde_json::Value)->Puzzle5dPartPatch{let v=&inflate(value);Puzzle5dPartPatch{part_kind:nullable(v,"partKind",txt),anchor:field(v,"anchor",tag!(Puzzle5dPartAnchor)),part_2d:field(v,"part2d",part_2d_patch),part_3d:field(v,"part3d",part_3d_patch),grips:field(v,"grips",grips_delta).or_else(||field(v,"gripsRemove",|id|Puzzle5dGripsDelta::removal_by_id(txt(id),0)))}}
fn fastener_patch(value:&serde_json::Value)->Puzzle5dFastenerPatch{let v=&inflate(value);Puzzle5dFastenerPatch{source:field(v,"source",txt),target:field(v,"target",txt),fastener_kind:nullable(v,"fastenerKind",txt),gap:field(v,"gap",num),shift:field(v,"shift",num),rise:field(v,"rise",num),rotation:field(v,"rotation",num),turn:field(v,"turn",num),tilt:field(v,"tilt",num),x:field(v,"x",num),y:field(v,"y",num)}}
fn volume_patch(value:&serde_json::Value)->Puzzle5dTargetVolumePatch{let v=&inflate(value);Puzzle5dTargetVolumePatch{origin:field(v,"origin",vec3),orientation:nullable(v,"orientation",vec4),scale:nullable(v,"scale",tag!(Puzzle5dScale)),hidden:field(v,"hidden",flag),locked:field(v,"locked",flag)}}
fn compatibility_patch(value:&serde_json::Value)->Puzzle5dKindCompatibilityPatch{let v=&inflate(value);Puzzle5dKindCompatibilityPatch{bidirectional:field(v,"bidirectional",flag),important:field(v,"important",flag),specificity:field(v,"specificity",tag!(Puzzle5dCompatSpecificity))}}
fn meta_patch(value:&serde_json::Value)->Puzzle5dMetaPatch{let v=&inflate(value);Puzzle5dMetaPatch{description:field(v,"description",txt)}}

macro_rules! delta_of{($name:ident,$delta:ident,$removal:ident,$insertion:ident,$relocation:ident,$modification:ident,$row:ty,$key:expr,$patch:expr)=>{
fn $name(value:&serde_json::Value)->$delta{
    let list=|name:&str|value.get(name).and_then(|items|items.as_array()).cloned().unwrap_or_default();
    let at=|item:&serde_json::Value,name:&str|item[name].as_u64().unwrap() as usize;
    $delta{
        removed:list("removed").iter().map(|item|$removal{id:($key)(&item["id"]),index:at(item,"index")}).collect(),
        moved:list("moved").iter().map(|item|$relocation{id:($key)(&item["id"]),from:at(item,"from"),to:at(item,"to")}).collect(),
        inserted:list("inserted").iter().map(|item|$insertion{index:at(item,"index"),row:row!($row,&item["row"])}).collect(),
        modified:list("modified").iter().map(|item|$modification{id:($key)(&item["id"]),patch:($patch)(&item["patch"])}).collect(),
    }
}}}
fn pair(value:&serde_json::Value)->Puzzle5dKindCompatibilityKey{let items=value.as_array().unwrap();Puzzle5dKindCompatibilityKey{source:txt(&items[0]),target:txt(&items[1])}}
delta_of!(grips_delta,Puzzle5dGripsDelta,Puzzle5dGripRemoval,Puzzle5dGripInsertion,Puzzle5dGripRelocation,Puzzle5dGripModification,Puzzle5dGrip,txt,grip_patch);
delta_of!(parts_delta,Puzzle5dPartsDelta,Puzzle5dPartRemoval,Puzzle5dPartInsertion,Puzzle5dPartRelocation,Puzzle5dPartModification,Puzzle5dPart,txt,part_patch);
delta_of!(fasteners_delta,Puzzle5dFastenersDelta,Puzzle5dFastenerRemoval,Puzzle5dFastenerInsertion,Puzzle5dFastenerRelocation,Puzzle5dFastenerModification,Puzzle5dFastener,txt,fastener_patch);
delta_of!(volumes_delta,Puzzle5dTargetVolumesDelta,Puzzle5dTargetVolumeRemoval,Puzzle5dTargetVolumeInsertion,Puzzle5dTargetVolumeRelocation,Puzzle5dTargetVolumeModification,Puzzle5dTargetVolume,txt,volume_patch);
delta_of!(compatibility_delta,Puzzle5dKindCompatibilityDelta,Puzzle5dKindCompatibilityRemoval,Puzzle5dKindCompatibilityInsertion,Puzzle5dKindCompatibilityRelocation,Puzzle5dKindCompatibilityModification,Puzzle5dKindCompatibility,pair,compatibility_patch);
fn child<S>()->protocol::os_store::artifact_child::ArtifactChild<S>{
    protocol::os_store::artifact_child::ArtifactChild::new("kit".to_string(),semio_framework_artifact_reference::ArtifactRef{artifact_id:"kit".to_string(),dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.stdio.semio".to_string(),standard:"1.1".to_string(),subset:"*".to_string()}})
}
fn diff_of(value:&serde_json::Value)->Puzzle5dDiff{
    let mut diff=Puzzle5dDiff{schema:field(value,"schema",txt),domain:field(value,"domain",txt),label:nullable(value,"label",txt),meta:field(value,"meta",meta_patch),kind_compatibility:field(value,"kindCompatibility",compatibility_delta),parts:field(value,"parts",parts_delta),fasteners:field(value,"fasteners",fasteners_delta),target_volumes:field(value,"targetVolumes",volumes_delta),..Default::default()};
    diff.kind_catalogs=nullable(value,"kindCatalogs",|_|child());
    diff.kind_catalogs_extra=nullable(value,"kindCatalogsExtra",|_|Default::default());
    if let Some(Some(extra))=&mut diff.kind_catalogs_extra{extra.parts.push(Default::default());}
    diff
}
macro_rules! rows{($ty:ty,$value:expr,$key:literal)=>{$value.get($key).and_then(|items|items.as_array()).map(|items|items.iter().map(|item|row!($ty,item)).collect::<Vec<$ty>>()).unwrap_or_default()}}
fn snapshot_of(value:&serde_json::Value)->Puzzle5dSnapshot{
    let mut shot=snapshot();
    shot.domain=field(value,"domain",txt).unwrap_or_default();shot.label=field(value,"label",txt);
    if let Some(meta)=value.get("meta"){shot.meta=row!(Puzzle5dMeta,meta);}
    shot.kind_compatibility=rows!(Puzzle5dKindCompatibility,value,"kindCompatibility");shot.parts=parts(&rows!(Puzzle5dPart,value,"parts"));shot.fasteners=rows!(Puzzle5dFastener,value,"fasteners");shot.target_volumes=rows!(Puzzle5dTargetVolume,value,"targetVolumes");
    if value.get("kindCatalogs").is_some(){shot.kind_catalogs=Some(child());}
    if value.get("kindCatalogsExtra").is_some(){shot.kind_catalogs_extra=Some(Default::default());if let Some(extra)=&mut shot.kind_catalogs_extra{extra.parts.push(Default::default());}}
    shot
}

fn cold<T>(diff:&Puzzle5dDiff,base:Puzzle5dSnapshot,read:impl Fn(&Puzzle5dSnapshot)->T)->T{read(&protocol::apply_diff_cold(diff,&base).unwrap())}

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
fn snapshot()->Puzzle5dSnapshot{Puzzle5dSnapshot::default()}
fn parts(rows:&[Puzzle5dPart])->Puzzle5dParts{Puzzle5dParts::from(rows.to_vec())}
fn host()->Puzzle5dPart{row!(Puzzle5dPart,&serde_json::json!({"id":"host"}))}
fn in_part(diff:Puzzle5dPartPatch)->Puzzle5dDiff{Puzzle5dDiff{parts:Some(Puzzle5dPartsDelta::modification("host".to_string(),diff)),..Default::default()}}

macro_rules! row_law{($name:ident,$key:literal,$row:ty,$patch:ident,$cold:expr)=>{
#[test]
fn $name(){
    for case in corpus()[$key].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();let base=row!($row,&case["base"]);let patch=$patch(&case["patch"]);let expected=row!($row,&case["expected"]);
        let cold=admitted(case).then(||($cold)(&base,&patch));
        funded_law(id,&base,&patch,&expected,cold.as_ref());
    }
}}}
row_law!(funded_part_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"parts",Puzzle5dPart,part_patch,
    |base:&Puzzle5dPart,patch:&Puzzle5dPartPatch|{let mut shot=snapshot();shot.parts=parts(&[base.clone()]);cold(&Puzzle5dDiff{parts:Some(Puzzle5dPartsDelta::modification(base.id.clone(),patch.clone())),..Default::default()},shot,|post|post.parts.get(0).unwrap().clone())});
row_law!(funded_grip_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"grips",Puzzle5dGrip,grip_patch,
    |base:&Puzzle5dGrip,patch:&Puzzle5dGripPatch|{let mut shot=snapshot();let mut owner=host();owner.grips.push(base.clone());shot.parts=parts(&[owner]);cold(&in_part(Puzzle5dPartPatch{grips:Some(Puzzle5dGripsDelta::modification(base.id.clone(),patch.clone())),..Default::default()}),shot,|post|post.parts.get(0).unwrap().grips[0].clone())});
row_law!(funded_part_2d_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"part2d",Puzzle5dPart2d,part_2d_patch,
    |base:&Puzzle5dPart2d,patch:&Puzzle5dPart2dPatch|{let mut shot=snapshot();let mut owner=host();owner.part_2d=base.clone();shot.parts=parts(&[owner]);cold(&in_part(Puzzle5dPartPatch{part_2d:Some(patch.clone()),..Default::default()}),shot,|post|post.parts.get(0).unwrap().part_2d.clone())});
row_law!(funded_part_3d_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"part3d",Puzzle5dPart3d,part_3d_patch,
    |base:&Puzzle5dPart3d,patch:&Puzzle5dPart3dPatch|{let mut shot=snapshot();let mut owner=host();owner.part_3d=base.clone();shot.parts=parts(&[owner]);cold(&in_part(Puzzle5dPartPatch{part_3d:Some(patch.clone()),..Default::default()}),shot,|post|post.parts.get(0).unwrap().part_3d.clone())});
row_law!(funded_grip_2d_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"grip2d",Puzzle5dGrip2d,grip_2d_patch,
    |base:&Puzzle5dGrip2d,patch:&Puzzle5dGrip2dPatch|{let mut shot=snapshot();let mut owner=host();owner.grips.push(row!(Puzzle5dGrip,&serde_json::json!({"id":"g"})));owner.grips[0].grip_2d=base.clone();shot.parts=parts(&[owner]);cold(&in_part(Puzzle5dPartPatch{grips:Some(Puzzle5dGripsDelta::modification("g".to_string(),Puzzle5dGripPatch{grip_2d:Some(patch.clone()),..Default::default()})),..Default::default()}),shot,|post|post.parts.get(0).unwrap().grips[0].grip_2d.clone())});
row_law!(funded_grip_3d_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"grip3d",Puzzle5dGrip3d,grip_3d_patch,
    |base:&Puzzle5dGrip3d,patch:&Puzzle5dGrip3dPatch|{let mut shot=snapshot();let mut owner=host();owner.grips.push(row!(Puzzle5dGrip,&serde_json::json!({"id":"g"})));owner.grips[0].grip_3d=base.clone();shot.parts=parts(&[owner]);cold(&in_part(Puzzle5dPartPatch{grips:Some(Puzzle5dGripsDelta::modification("g".to_string(),Puzzle5dGripPatch{grip_3d:Some(patch.clone()),..Default::default()})),..Default::default()}),shot,|post|post.parts.get(0).unwrap().grips[0].grip_3d.clone())});
row_law!(funded_fastener_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"fasteners",Puzzle5dFastener,fastener_patch,
    |base:&Puzzle5dFastener,patch:&Puzzle5dFastenerPatch|{let mut shot=snapshot();shot.fasteners.push(base.clone());cold(&Puzzle5dDiff{fasteners:Some(Puzzle5dFastenersDelta::modification(base.id.clone(),patch.clone())),..Default::default()},shot,|post|post.fasteners[0].clone())});
row_law!(funded_target_volume_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"targetVolumes",Puzzle5dTargetVolume,volume_patch,
    |base:&Puzzle5dTargetVolume,patch:&Puzzle5dTargetVolumePatch|{let mut shot=snapshot();shot.target_volumes.push(base.clone());cold(&Puzzle5dDiff{target_volumes:Some(Puzzle5dTargetVolumesDelta::modification(base.id.clone(),patch.clone())),..Default::default()},shot,|post|post.target_volumes[0].clone())});
row_law!(funded_kind_compatibility_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"kindCompatibility",Puzzle5dKindCompatibility,compatibility_patch,
    |base:&Puzzle5dKindCompatibility,patch:&Puzzle5dKindCompatibilityPatch|{let mut shot=snapshot();shot.kind_compatibility.push(base.clone());cold(&Puzzle5dDiff{kind_compatibility:Some(Puzzle5dKindCompatibilityDelta::modification(Puzzle5dKindCompatibilityKey{source:base.source.clone(),target:base.target.clone()},patch.clone())),..Default::default()},shot,|post|post.kind_compatibility[0].clone())});
row_law!(funded_meta_patch_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks,"meta",Puzzle5dMeta,meta_patch,
    |base:&Puzzle5dMeta,patch:&Puzzle5dMetaPatch|{let mut shot=snapshot();shot.meta=base.clone();cold(&Puzzle5dDiff{meta:Some(patch.clone()),..Default::default()},shot,|post|post.meta.clone())});

#[test]
fn staged_bytes_grow_with_the_authored_text_and_never_with_the_untouched_row(){
    let paid=|untouched:usize,authored:usize|{let base=row!(Puzzle5dPart3d,&serde_json::json!({"meshUrl":"u".repeat(untouched)}));let patch=Puzzle5dPart3dPatch{origin:Some([1.0,2.0,3.0]),label:Some(Some("l".repeat(authored))),..Default::default()};let outcome=run(&base,&patch,None);assert_eq!(outcome.admitted,Some(true));outcome.capacity};
    assert_eq!(paid(8,8),paid(6000,8),"an untouched row field must not be staged");
    assert!(paid(8,6000)>paid(8,8),"the staged bytes must grow with the authored text");
}

trait Kind{
    type Row:RetireOwned+Sync+Clone+PartialEq+Debug+'static;
    type Store:RetireOwned+Sync+Clone+PartialEq+Debug+'static;
    type Delta:RetainedDiffFragment<Self::Store>+RetireOwned+Sync+Clone+Debug+'static;
    const NESTED:bool;
    fn row(id:&str)->Self::Row;
    fn id(row:&Self::Row)->String;
    fn marked(row:&Self::Row)->bool;
    fn delta(removed:&[(String,usize)],moved:&[(String,usize,usize)],inserted:&[(usize,String)],modified:&[String])->Self::Delta;
    fn store(rows:&[Self::Row])->Self::Store;
    fn items(store:&Self::Store)->Vec<Self::Row>;
    fn embed(rows:&[Self::Row],delta:&Self::Delta)->(Puzzle5dSnapshot,Puzzle5dDiff);
    fn rows(post:&Puzzle5dSnapshot)->Vec<Self::Row>;
}
fn cold_list<K:Kind>(base:&[K::Row],delta:&K::Delta)->Result<Vec<K::Row>,(String,String)>{
    let(shot,diff)=K::embed(base,delta);
    protocol::apply_diff_cold(&diff,&shot).map(|post|K::rows(&post)).map_err(|error|(error.code.as_str().to_string(),error.message.clone()))
}
macro_rules! kind{($kind:ident,$row:ty,$store:ty,$delta:ident,$removal:ident,$insertion:ident,$relocation:ident,$modification:ident,$nested:expr,$build:expr,$id:expr,$key:expr,$mark:expr,$marked:expr,$store_of:expr,$items:expr,$embed:expr,$rows:expr)=>{
    struct $kind;
    impl Kind for $kind{
        type Row=$row;type Store=$store;type Delta=$delta;const NESTED:bool=$nested;
        fn row(id:&str)->$row{($build)(id)}
        fn id(row:&$row)->String{($id)(row)}
        fn marked(row:&$row)->bool{($marked)(row)}
        fn delta(removed:&[(String,usize)],moved:&[(String,usize,usize)],inserted:&[(usize,String)],modified:&[String])->$delta{
            $delta{removed:removed.iter().map(|(id,index)|$removal{id:($key)(id),index:*index}).collect(),moved:moved.iter().map(|(id,from,to)|$relocation{id:($key)(id),from:*from,to:*to}).collect(),inserted:inserted.iter().map(|(index,id)|$insertion{index:*index,row:($build)(id)}).collect(),modified:modified.iter().map(|id|$modification{id:($key)(id),patch:($mark)()}).collect()}
        }
        fn store(rows:&[$row])->$store{($store_of)(rows)}
        fn items(store:&$store)->Vec<$row>{($items)(store)}
        fn embed(rows:&[$row],delta:&$delta)->(Puzzle5dSnapshot,Puzzle5dDiff){($embed)(rows,delta)}
        fn rows(post:&Puzzle5dSnapshot)->Vec<$row>{($rows)(post)}
    }
}}
fn string(id:&str)->String{id.to_string()}
fn same<T:Clone>(rows:&[T])->Vec<T>{rows.to_vec()}
kind!(Parts,Puzzle5dPart,Puzzle5dParts,Puzzle5dPartsDelta,Puzzle5dPartRemoval,Puzzle5dPartInsertion,Puzzle5dPartRelocation,Puzzle5dPartModification,false,
    |id:&str|row!(Puzzle5dPart,&serde_json::json!({"id":id})),|row:&Puzzle5dPart|row.id.clone(),string,||Puzzle5dPartPatch{anchor:Some(Puzzle5dPartAnchor::Derived),..Default::default()},|row:&Puzzle5dPart|row.anchor==Puzzle5dPartAnchor::Derived,
    parts,|store:&Puzzle5dParts|store.iter().cloned().collect::<Vec<_>>(),
    |rows:&[Puzzle5dPart],delta:&Puzzle5dPartsDelta|{let mut shot=snapshot();shot.parts=parts(rows);(shot,Puzzle5dDiff{parts:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle5dSnapshot|post.parts.iter().cloned().collect::<Vec<_>>());
kind!(Grips,Puzzle5dGrip,Vec<Puzzle5dGrip>,Puzzle5dGripsDelta,Puzzle5dGripRemoval,Puzzle5dGripInsertion,Puzzle5dGripRelocation,Puzzle5dGripModification,true,
    |id:&str|row!(Puzzle5dGrip,&serde_json::json!({"id":id})),|row:&Puzzle5dGrip|row.id.clone(),string,||Puzzle5dGripPatch{grip_kind:Some(Some("k".to_string())),..Default::default()},|row:&Puzzle5dGrip|row.grip_kind.as_deref()==Some("k"),
    same,same,
    |rows:&[Puzzle5dGrip],delta:&Puzzle5dGripsDelta|{let mut shot=snapshot();let mut owner=host();owner.grips=rows.to_vec();shot.parts=parts(&[owner]);(shot,in_part(Puzzle5dPartPatch{grips:Some(delta.clone()),..Default::default()}))},
    |post:&Puzzle5dSnapshot|post.parts.get(0).unwrap().grips.clone());
kind!(Fasteners,Puzzle5dFastener,Vec<Puzzle5dFastener>,Puzzle5dFastenersDelta,Puzzle5dFastenerRemoval,Puzzle5dFastenerInsertion,Puzzle5dFastenerRelocation,Puzzle5dFastenerModification,false,
    |id:&str|row!(Puzzle5dFastener,&serde_json::json!({"id":id,"source":"a","target":"b"})),|row:&Puzzle5dFastener|row.id.clone(),string,||Puzzle5dFastenerPatch{gap:Some(9.0),..Default::default()},|row:&Puzzle5dFastener|row.gap==9.0,
    same,same,
    |rows:&[Puzzle5dFastener],delta:&Puzzle5dFastenersDelta|{let mut shot=snapshot();shot.fasteners=rows.to_vec();(shot,Puzzle5dDiff{fasteners:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle5dSnapshot|post.fasteners.clone());
kind!(TargetVolumes,Puzzle5dTargetVolume,Vec<Puzzle5dTargetVolume>,Puzzle5dTargetVolumesDelta,Puzzle5dTargetVolumeRemoval,Puzzle5dTargetVolumeInsertion,Puzzle5dTargetVolumeRelocation,Puzzle5dTargetVolumeModification,false,
    |id:&str|row!(Puzzle5dTargetVolume,&serde_json::json!({"id":id})),|row:&Puzzle5dTargetVolume|row.id.clone(),string,||Puzzle5dTargetVolumePatch{hidden:Some(true),..Default::default()},|row:&Puzzle5dTargetVolume|row.hidden,
    same,same,
    |rows:&[Puzzle5dTargetVolume],delta:&Puzzle5dTargetVolumesDelta|{let mut shot=snapshot();shot.target_volumes=rows.to_vec();(shot,Puzzle5dDiff{target_volumes:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle5dSnapshot|post.target_volumes.clone());
fn pair_key(id:&str)->Puzzle5dKindCompatibilityKey{Puzzle5dKindCompatibilityKey{source:id.to_string(),target:id.to_string()}}
kind!(KindCompatibility,Puzzle5dKindCompatibility,Vec<Puzzle5dKindCompatibility>,Puzzle5dKindCompatibilityDelta,Puzzle5dKindCompatibilityRemoval,Puzzle5dKindCompatibilityInsertion,Puzzle5dKindCompatibilityRelocation,Puzzle5dKindCompatibilityModification,false,
    |id:&str|row!(Puzzle5dKindCompatibility,&serde_json::json!({"source":id,"target":id})),|row:&Puzzle5dKindCompatibility|row.source.clone(),pair_key,||Puzzle5dKindCompatibilityPatch{important:Some(true),..Default::default()},|row:&Puzzle5dKindCompatibility|row.important,
    same,same,
    |rows:&[Puzzle5dKindCompatibility],delta:&Puzzle5dKindCompatibilityDelta|{let mut shot=snapshot();shot.kind_compatibility=rows.to_vec();(shot,Puzzle5dDiff{kind_compatibility:Some(delta.clone()),..Default::default()})},
    |post:&Puzzle5dSnapshot|post.kind_compatibility.clone());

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
        let rows:Vec<K::Row>=base_ids.iter().map(|id|K::row(id)).collect();
        let base=K::store(&rows);
        let delta=K::delta(&removed,&moved,&inserted,&modified);
        let cold=cold_list::<K>(&rows,&delta);
        assert_eq!(cold.is_ok(),expected.is_some(),"{id}: cold admission differs from the JSON oracle");
        let outcome=run(&base,&delta,None);
        assert_eq!(outcome.admitted,Some(expected.is_some()),"{id}: funded admission differs from the JSON oracle");
        match(&cold,&expected){
            (Ok(cold),Some(expected))=>{
                assert!(outcome.committed,"{id}: committed");
                let post=K::items(&outcome.post);
                assert_eq!(&post,cold,"{id}: funded post differs from the cold apply");
                assert_eq!(&post.iter().map(K::id).collect::<Vec<_>>(),expected,"{id}: funded post differs from the JSON oracle");
                for row in &post{assert_eq!(K::marked(row),modified.contains(&K::id(row)),"{id}: modification of {}",K::id(row));}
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
#[test] fn funded_parts_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<Parts>()}
#[test] fn funded_grips_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<Grips>()}
#[test] fn funded_fasteners_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<Fasteners>()}
#[test] fn funded_target_volumes_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<TargetVolumes>()}
#[test] fn funded_kind_compatibility_list_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){list_law::<KindCompatibility>()}

fn ride_along<K:Kind>(label:&str,delta:K::Delta,nested:impl Fn(&K::Row)->bool)where K::Row:Debug{
    let rows:Vec<K::Row>=["a","b","c"].iter().map(|id|K::row(id)).collect();let base=K::store(&rows);
    let cold=cold_list::<K>(&rows,&delta).unwrap();
    assert!(cold.iter().any(&nested),"{label}: cold applies the nested patch");
    let outcome=run(&base,&delta,None);
    assert_eq!(outcome.admitted,Some(true),"{label}: the nested patch must be admitted");
    assert!(outcome.committed,"{label}: the nested patch must commit");
    assert_eq!(K::items(&outcome.post),cold,"{label}: the funded nested patch differs from the cold apply");
    cancels_cleanly(label,&base,&delta,outcome.turns);
}
#[test]
fn the_parts_list_applies_every_nested_patch_like_the_cold_apply_and_cancels_without_leaks(){
    let modify=|id:&str,patch:Puzzle5dPartPatch|Puzzle5dPartModification{id:id.to_string(),patch};
    let hidden=||Puzzle5dPartPatch{anchor:Some(Puzzle5dPartAnchor::Derived),..Default::default()};
    for(label,nested)in [
        ("part2d",Puzzle5dPartPatch{part_2d:Some(Puzzle5dPart2dPatch{x:Some(7.0),..Default::default()}),..Default::default()}),
        ("part3d",Puzzle5dPartPatch{part_3d:Some(Puzzle5dPart3dPatch{label:Some(Some("l".to_string())),..Default::default()}),..Default::default()}),
        ("grips",Puzzle5dPartPatch{grips:Some(Puzzle5dGripsDelta::insertion(0,Grips::row("g"))),..Default::default()}),
    ]{
        let delta=Puzzle5dPartsDelta{modified:vec![modify("a",hidden()),modify("c",nested)],..Default::default()};
        ride_along::<Parts>(label,delta,|row|row.part_2d.x==7.0||row.part_3d.label.is_some()||!row.grips.is_empty());
    }
}
#[test]
fn the_grips_list_applies_every_nested_patch_like_the_cold_apply_and_cancels_without_leaks(){
    let modify=|id:&str,patch:Puzzle5dGripPatch|Puzzle5dGripModification{id:id.to_string(),patch};
    for(label,nested)in [
        ("grip2d",Puzzle5dGripPatch{grip_2d:Some(Puzzle5dGrip2dPatch{angle:Some(7.0),..Default::default()}),..Default::default()}),
        ("grip3d",Puzzle5dGripPatch{grip_3d:Some(Puzzle5dGrip3dPatch{radius:Some(Some(7.0)),..Default::default()}),..Default::default()}),
    ]{
        let delta=Puzzle5dGripsDelta{modified:vec![modify("a",Puzzle5dGripPatch{grip_kind:Some(Some("k".to_string())),..Default::default()}),modify("c",nested)],..Default::default()};
        ride_along::<Grips>(label,delta,|row|row.grip_2d.angle==7.0||row.grip_3d.radius==Some(7.0));
    }
}

#[test]
fn kind_pair_key_bytes_agree_between_the_row_and_its_key_and_separate_ambiguous_splits(){
    let bytes=|len:usize,at:&dyn Fn(usize)->u8|(0..len).map(at).collect::<Vec<u8>>();
    for(source,target)in [("a","b"),("ab","c"),("a","bc"),("","abc"),("abc",""),("","")]{
        let row=row!(Puzzle5dKindCompatibility,&serde_json::json!({"source":source,"target":target}));let key=Puzzle5dKindCompatibilityKey{source:source.to_string(),target:target.to_string()};
        assert_eq!(bytes(row.key_len(),&|at|row.key_byte(at)),bytes(key.key_len(),&|at|key.key_byte(at)));
        assert_eq!(row.key_len(),kind_pair_key_len(source,target));
        assert_eq!(bytes(row.key_len(),&|at|row.key_byte(at)),bytes(kind_pair_key_len(source,target),&|at|kind_pair_key_byte(source,target,at)));
    }
    let key=|source:&str,target:&str|{let key=Puzzle5dKindCompatibilityKey{source:source.to_string(),target:target.to_string()};bytes(key.key_len(),&|at|key.key_byte(at))};
    assert_ne!(key("ab","c"),key("a","bc"));
}

fn is_retained_clone<T:RetainedClone+RetireOwned>(){}

#[test]
fn every_puzzle5d_diff_record_is_a_retained_clone_and_an_owned_retirement(){
    is_retained_clone::<Puzzle5dKindCompatibilityKey>();
    is_retained_clone::<Puzzle5dPart2dPatch>();is_retained_clone::<Puzzle5dPart3dPatch>();is_retained_clone::<Puzzle5dGrip2dPatch>();is_retained_clone::<Puzzle5dGrip3dPatch>();is_retained_clone::<Puzzle5dGripPatch>();is_retained_clone::<Puzzle5dPartPatch>();is_retained_clone::<Puzzle5dFastenerPatch>();is_retained_clone::<Puzzle5dTargetVolumePatch>();is_retained_clone::<Puzzle5dKindCompatibilityPatch>();is_retained_clone::<Puzzle5dMetaPatch>();
    is_retained_clone::<Puzzle5dGripsDelta>();is_retained_clone::<Puzzle5dPartsDelta>();is_retained_clone::<Puzzle5dFastenersDelta>();is_retained_clone::<Puzzle5dTargetVolumesDelta>();is_retained_clone::<Puzzle5dKindCompatibilityDelta>();
    is_retained_clone::<Puzzle5dGripRemoval>();is_retained_clone::<Puzzle5dGripInsertion>();is_retained_clone::<Puzzle5dGripRelocation>();is_retained_clone::<Puzzle5dGripModification>();
    is_retained_clone::<Puzzle5dPartRemoval>();is_retained_clone::<Puzzle5dPartInsertion>();is_retained_clone::<Puzzle5dPartRelocation>();is_retained_clone::<Puzzle5dPartModification>();
    is_retained_clone::<Puzzle5dFastenerRemoval>();is_retained_clone::<Puzzle5dFastenerInsertion>();is_retained_clone::<Puzzle5dFastenerRelocation>();is_retained_clone::<Puzzle5dFastenerModification>();
    is_retained_clone::<Puzzle5dTargetVolumeRemoval>();is_retained_clone::<Puzzle5dTargetVolumeInsertion>();is_retained_clone::<Puzzle5dTargetVolumeRelocation>();is_retained_clone::<Puzzle5dTargetVolumeModification>();
    is_retained_clone::<Puzzle5dKindCompatibilityRemoval>();is_retained_clone::<Puzzle5dKindCompatibilityInsertion>();is_retained_clone::<Puzzle5dKindCompatibilityRelocation>();is_retained_clone::<Puzzle5dKindCompatibilityModification>();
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


#[test]
fn every_populated_puzzle5d_diff_record_clones_under_exact_grants_and_retires_within_the_turn_bound(){
    let law=corpus();
    let grips=Puzzle5dGripsDelta{inserted:vec![Puzzle5dGripInsertion{index:0,row:Grips::row("g")}],removed:vec![Puzzle5dGripRemoval{id:"gone".to_string(),index:1}],moved:vec![Puzzle5dGripRelocation{id:"moved".to_string(),from:0,to:2}],modified:vec![Puzzle5dGripModification{id:"g".to_string(),patch:grip_patch(&law["grips"][0]["patch"])}]};
    let parts=Puzzle5dPartsDelta{inserted:vec![Puzzle5dPartInsertion{index:0,row:row!(Puzzle5dPart,&law["parts"][0]["expected"])}],modified:vec![Puzzle5dPartModification{id:"p".to_string(),patch:Puzzle5dPartPatch{grips:Some(grips.clone()),part_2d:Some(part_2d_patch(&law["part2d"][0]["patch"])),part_3d:Some(part_3d_patch(&law["part3d"][0]["patch"])),..part_patch(&law["parts"][0]["patch"])}}],..Default::default()};
    let fasteners=Puzzle5dFastenersDelta{inserted:vec![Puzzle5dFastenerInsertion{index:0,row:row!(Puzzle5dFastener,&law["fasteners"][0]["expected"])}],modified:vec![Puzzle5dFastenerModification{id:"f".to_string(),patch:fastener_patch(&law["fasteners"][0]["patch"])}],..Default::default()};
    let volumes=Puzzle5dTargetVolumesDelta{modified:vec![Puzzle5dTargetVolumeModification{id:"w".to_string(),patch:volume_patch(&law["targetVolumes"][0]["patch"])}],..Default::default()};
    let compatibility=Puzzle5dKindCompatibilityDelta{modified:vec![Puzzle5dKindCompatibilityModification{id:pair_key("a"),patch:compatibility_patch(&law["kindCompatibility"][0]["patch"])}],removed:vec![Puzzle5dKindCompatibilityRemoval{id:pair_key("b"),index:0}],..Default::default()};
    clone_round_trip(pair_key("a"));
    clone_round_trip(grips);clone_round_trip(parts);clone_round_trip(fasteners);clone_round_trip(volumes);clone_round_trip(compatibility);
    clone_round_trip(meta_patch(&law["meta"][0]["patch"]));
}

fn router_law(id:&str,base:&Puzzle5dSnapshot,diff:&Puzzle5dDiff,expected:Option<&Puzzle5dSnapshot>){
    let cold=protocol::apply_diff_cold(diff,base);
    let outcome=run(base,diff,None);
    assert_eq!(outcome.admitted,Some(expected.is_some()),"{id}: admission differs from the JSON oracle");
    match expected{
        Some(expected)=>{
            assert_eq!(cold.as_ref().ok(),Some(expected),"{id}: cold apply differs from the JSON oracle");
            assert!(outcome.committed,"{id}: committed");
            assert_eq!(&outcome.post,expected,"{id}: funded post differs from the JSON oracle");
        }
        None=>{
            assert!(cold.is_err(),"{id}: the cold apply must refuse too");
            assert_eq!(&outcome.post,base,"{id}: a refused diff must not write");
            assert!(!outcome.committed,"{id}: a refused diff must not commit");
        }
    }
    cancels_cleanly(id,base,diff,outcome.turns);
}
#[test]
fn the_full_diff_equals_the_cold_apply_and_the_json_oracle_under_exact_grants_and_cancels_without_leaks(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/🧭️router.json")).unwrap();
    for case in law["cases"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();
        let base=snapshot_of(&case["base"]);let diff=diff_of(&case["diff"]);
        let expected=(!case["refused"].as_bool().unwrap_or(false)).then(||snapshot_of(&case["expected"]));
        router_law(id,&base,&diff,expected.as_ref());
    }
}
fn refused_foreign_field(foreign:Puzzle5dDiff){
    let base=snapshot_of(&serde_json::json!({"domain":"d","parts":[{"id":"p"}]}));
    let original=source(base.clone());let diff=source(foreign);let post=PostFixture::new(base.clone());
    let mut owner=new_owner::<Puzzle5dSnapshot,Puzzle5dDiff>();
    let mut accept=|_:NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<28,&mut accept);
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
fn the_full_diff_refuses_the_schema_and_artifact_owners_through_the_owner_and_closes_empty(){
    refused_foreign_field(Puzzle5dDiff{schema:Some("other".to_string()),domain:Some("e".to_string()),..Default::default()});
    refused_foreign_field(Puzzle5dDiff{artifact:Some(Default::default()),..Default::default()});
}

fn is_snapshot_projection<T:semio_framework_value_snapshot_projection::snapshot_projection::SnapshotProjection>(){}
#[test]
fn the_snapshot_and_its_meta_are_snapshot_projections_and_retained_clones(){
    is_snapshot_projection::<Puzzle5dSnapshot>();is_snapshot_projection::<Puzzle5dMeta>();
    is_retained_clone::<Puzzle5dSnapshot>();is_retained_clone::<Puzzle5dDiff>();
}

#[test]
fn funded_refusals_in_every_router_field_and_nested_list_equal_the_cold_code_and_message_leave_the_post_untouched_and_cancel_without_leaks(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧫️fixtures/🧭️router.json")).unwrap();
    let mut fields=std::collections::BTreeSet::new();
    for case in law["refusals"].as_array().unwrap(){
        let id=case["id"].as_str().unwrap();fields.insert(case["field"].as_str().unwrap().to_string());
        let base=snapshot_of(&case["base"]);let diff=diff_of(&case["diff"]);
        let cold=protocol::apply_diff_cold(&diff,&base).expect_err("cold apply must refuse");
        let outcome=run(&base,&diff,None);
        assert_eq!(outcome.admitted,Some(false),"{id}: admission");assert!(!outcome.committed,"{id}: committed");
        assert_eq!(outcome.refusal,Some((cold.code.as_str().to_string(),cold.message.to_string())),"{id}: refusal differs from the cold apply");
        assert_eq!(outcome.post,base,"{id}: a refused diff must not write");
        cancels_cleanly(id,&base,&diff,outcome.turns);
    }
    assert_eq!(fields,["fasteners","kindCompatibility","parts","targetVolumes"].iter().map(|field|field.to_string()).collect(),"every refusable router field needs a refusing case");
}
