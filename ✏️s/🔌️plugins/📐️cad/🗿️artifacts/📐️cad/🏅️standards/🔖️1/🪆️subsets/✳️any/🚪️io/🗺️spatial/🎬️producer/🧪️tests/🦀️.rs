//! 🧪️ The spatial archive producer preserves cold-format output and returns cancelled prefixes.
use super::*;
use semio_framework::{MediaType};
use semio_framework_artifact_reference::{ArtifactDialect,ArtifactRef,Dialect,StandardId,SubsetId};
use semio_os_kernel::OwnerRef;
use semio_framework_job::{Generation,OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{retirement::{controlled::ControlledRetirement,RetireOwned},RetainedCloneGrant,RetainedCloneStep,RetainedWorkOutcome};
fn clock()->Option<u64>{Some(1)}
/// ♻️ One retirement step of the produced archive under the original caller; `true` once nothing is left.
fn retire<T:RetireOwned>(value:&mut Option<T>,owner:&mut Option<ControlledRetirement<T>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 let paid=|bytes|RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()});
 if let Some(current)=owner.as_mut(){
  if !current.terminal_is_empty(){let demand=current.next_demand(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|current.step(effect.grant().maximum_copy_bytes,effect))?;return Ok(false)}
  let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<ControlledRetirement<T>>>(),depth:1,..Default::default()};
  semio_framework_job::close_original_retained_step(cx,demand,|_|{*owner=None;RetainedWorkOutcome{result:Ok(paid(demand.copy_bytes)),work:1}})?;return Ok(false);
 }
 if value.is_some(){
  let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<T>>()+std::mem::size_of::<Option<ControlledRetirement<T>>>(),depth:1,..Default::default()};
  semio_framework_job::close_original_retained_step(cx,demand,|_|{*owner=value.take().map(ControlledRetirement::retain);RetainedWorkOutcome{result:Ok(paid(demand.copy_bytes)),work:1}})?;return Ok(false);
 }
 Ok(true)
}
#[test]
fn producer_preserves_exact_archive_and_cancelled_prefixes(){
 let json=include_bytes!("../../🧪️tests/🧫️fixtures/🔣️.json");
 let third_party:serde_json::Value=serde_json::from_slice(json).unwrap();
 let value=semio_framework_pack_json::from_json_str(std::str::from_utf8(json).unwrap(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 let parsed=super::super::decode_modelspace(&value).unwrap();
 let parent=ArtifactRef{artifact_id:"cad-live".into(),dialect:ArtifactDialect{artifact_kind:"s.cad.cad".into(),standard:"1".into(),subset:"*".into()}};
 let live_owner=OwnerRef{parent:ArtifactRef{artifact_id:"container".into(),dialect:ArtifactDialect{artifact_kind:"container.kind".into(),standard:"1".into(),subset:"*".into()}},slot:"children".into(),child_id:"cad-live".into()};
 let media=Media{media_type:MediaType{class:MediaClass::ThreeD,form:MediaForm::Value},payload:MediaPayload::Intrinsic{schema:"spatial.modelspace".into(),value:DslValue::Bytes(json.to_vec())}};
 let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:134_217_728,maximum_release_bytes:134_217_728,maximum_depth:64};
 for owner in [None,Some(&live_owner)]{
  let expected=super::super::modelspace_archive(&parsed,&parent,owner).unwrap();
  let target=OriginalMediaArchiveTarget{document_id:&parent.artifact_id,dialect:Dialect{artifact_kind:"s.cad.cad",standard:StandardId("1"),subset:SubsetId("*")},owner,witness:(1,9)};
 for cutoff in [Some(0),Some(1),Some(20),Some(100),None]{
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(1),grant,clock,100_000_000,10_000_000);caller.retain_dispatch().unwrap();let mut producer=None;
  let denied=RetainedCloneGrant{maximum_items:0,..grant};assert!(!caller.turn(grant,|cx|cx.with_retained_loan(denied,|cx|SpatialArchiveProducer::admit(target,&media,&mut producer,cx))).unwrap());assert!(producer.is_none());
  for at in 0..100_000{if caller.turn(grant,|cx|SpatialArchiveProducer::admit(target,&media,&mut producer,cx)).unwrap(){break}assert!(at<99_999)}
  let mut archive=None;let mut completed=false;
  if cutoff.is_none(){let foreign=Media{media_type:media.media_type,payload:MediaPayload::Intrinsic{schema:"spatial.modelspace".into(),value:DslValue::Bytes(json.to_vec())}};assert!(caller.turn(grant,|cx|producer.as_mut().unwrap().advance(target,&foreign,&mut archive,cx)).is_err());let stale=OriginalMediaArchiveTarget{witness:(1,10),..target};assert!(caller.turn(grant,|cx|producer.as_mut().unwrap().advance(stale,&media,&mut archive,cx)).is_err());assert!(archive.is_none())}
  for at in 0..1_000_000{if cutoff==Some(at){break}if caller.turn(grant,|cx|producer.as_mut().unwrap().advance(target,&media,&mut archive,cx)).unwrap(){completed=true;break}assert!(at<999_999)}
  if cutoff.is_none(){assert!(completed);let actual=archive.as_ref().unwrap();assert_eq!(actual.parent_pack,expected.parent_pack);assert_eq!(actual.parent_spr,expected.parent_spr);assert_eq!(actual.members.len(),expected.members.len());assert_eq!(actual.members[0].reference.artifact_id,third_party["models"][0]["childId"].as_str().unwrap());assert_eq!(actual.members[1].reference.artifact_id,third_party["breps"][0]["childId"].as_str().unwrap());for(actual,expected)in actual.members.iter().zip(&expected.members){assert_eq!(actual.ordinal,expected.ordinal);assert_eq!(actual.envelope_pack,expected.envelope_pack);assert_eq!(actual.reference.artifact_id,expected.reference.artifact_id);assert_eq!(actual.owner.child_id,expected.owner.child_id)}}
  caller.cancel().cancel_now();
  for at in 0..1_000_000{let d=producer.as_ref().unwrap().close_demands(grant.maximum_copy_bytes).unwrap();let quoted=RetainedCloneGrant{maximum_items:10,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};if caller.turn(quoted,|cx|cx.with_original_retirement(|cx|producer.as_mut().unwrap().close_step(cx))).unwrap(){break}assert!(at<999_999,"quoted producer close must progress")}
  let demand=producer.as_ref().unwrap().release_demand();
  caller.turn(grant,|cx|cx.with_original_retirement(|cx|semio_framework_job::close_original_retained_step(cx,demand,|_|{producer.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..Default::default()})),work:1}}))).unwrap();
  let mut retirement=None;for at in 0..1_000_000{if archive.is_none()&&retirement.is_none(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|retire(&mut archive,&mut retirement,cx))).unwrap();assert!(at<999_999)}
  assert!(archive.is_none()&&retirement.is_none());caller.retire(grant);
 }
 }
}

/// 📊️ LAW: the archive route of the editor's own JSON export of the house finishes within the copy counters; on a refusal the copied
/// bytes per consuming call site are printed, largest first.
#[test]
fn the_house_export_archives_and_names_its_copy_sites(){
 let json=include_bytes!("../../../../🧪️tests/🧫️fixtures/🏠️house-modelspace/🔣️.json");
 let parent=ArtifactRef{artifact_id:"cad-live".into(),dialect:ArtifactDialect{artifact_kind:"s.cad.cad".into(),standard:"1".into(),subset:"*".into()}};
 let target=OriginalMediaArchiveTarget{document_id:&parent.artifact_id,dialect:Dialect{artifact_kind:"s.cad.cad",standard:StandardId("1"),subset:SubsetId("*")},owner:None,witness:(1,9)};
 let media=Media{media_type:MediaType{class:MediaClass::ThreeD,form:MediaForm::Value},payload:MediaPayload::Intrinsic{schema:"spatial.modelspace".into(),value:DslValue::Bytes(json.to_vec())}};
 let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:134_217_728,maximum_release_bytes:134_217_728,maximum_depth:64};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(942),Generation(1),grant,clock,100_000_000,10_000_000);caller.retain_dispatch().unwrap();
 let mut producer=None;
 for at in 0..100_000{if caller.turn(grant,|cx|SpatialArchiveProducer::admit(target,&media,&mut producer,cx)).unwrap(){break}assert!(at<99_999)}
 let mut archive=None;
 let mut outcome=Err("the producer did not finish in a million turns".to_string());
 for _ in 0..1_000_000{match caller.turn(grant,|cx|producer.as_mut().unwrap().advance(target,&media,&mut archive,cx)){Ok(true)=>{outcome=Ok(());break}Ok(false)=>{}Err(failure)=>{outcome=Err(format!("{failure:?}"));break}}}
 assert_eq!(outcome,Ok(()));
 std::mem::forget(producer);std::mem::forget(archive);std::mem::forget(caller);
}
