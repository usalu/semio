use semio_framework_composition_admission::{ChildRestoreProjection,ChildRestoreProjectionError};
use semio_framework_schema_composition::{ArtifactCompositionFields,ChildRefFields,ChildRefVisitor,ChildSlotSelection,ChildSlotSpec};
use serde_json::Value;

struct Parent(Vec<Value>);
impl ArtifactCompositionFields for Parent {
 fn child_slots()->&'static[ChildSlotSpec]{&[ChildSlotSpec{name:"members",selection:ChildSlotSelection::ArtifactKind("s.test.member"),many:true}]}
 fn visit_child_refs<'a,V:ChildRefVisitor<'a>>(&'a self,visitor:&mut V)->Result<(),V::Error>{for row in &self.0{visitor.step()?;visitor.child(if row["slot"]=="members"{"members"}else{"other"},ChildRefFields{child_id:row["childId"].as_str().unwrap(),artifact_id:row["artifactId"].as_str().unwrap(),artifact_kind:row["kind"].as_str().unwrap(),standard:row["standard"].as_str().unwrap(),subset:row["subset"].as_str().unwrap()})?;}Ok(())}
}

#[test]
fn original_projection_neutral_corpus_matches_serde_identity_sets(){
 let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){let children=row["children"].as_array().unwrap().clone();let ids:std::collections::BTreeSet<_>=children.iter().map(|child|child["childId"].as_str().unwrap()).collect();let artifacts:std::collections::BTreeSet<_>=children.iter().map(|child|child["artifactId"].as_str().unwrap()).collect();let oracle=ids.len()==children.len()&&artifacts.len()==children.len()&&children.iter().all(|child|child["slot"]=="members"&&child["kind"]=="s.test.member"&&["childId","artifactId","standard","subset"].iter().all(|key|child[*key].as_str().is_some_and(|value|!value.is_empty()&&value.len()<=256)));assert_eq!(oracle,row["accepted"].as_bool().unwrap());let parent=Parent(children);let projection=ChildRestoreProjection::from_snapshot(&parent);assert_eq!(projection.is_ok(),oracle,"{}",row["id"]);if let Ok(projection)=projection{assert_eq!(projection.len(),parent.0.len());let rows=(0..projection.len()).map(|index|projection.get(index).unwrap()).collect::<Vec<_>>();for(slot,fields)in &rows{let expected=semio_framework_artifact_reference_borrow::BorrowedArtifactRef{artifact_id:fields.artifact_id,artifact_kind:fields.artifact_kind,standard:fields.standard,subset:fields.subset};assert!(projection.admits_member(slot,expected));assert!(!projection.admits_member("absent",expected));for other in [semio_framework_artifact_reference_borrow::BorrowedArtifactRef{artifact_id:"absent",..expected},semio_framework_artifact_reference_borrow::BorrowedArtifactRef{artifact_kind:"s.other.member",..expected},semio_framework_artifact_reference_borrow::BorrowedArtifactRef{standard:"absent",..expected},semio_framework_artifact_reference_borrow::BorrowedArtifactRef{subset:"absent",..expected}]{assert!(!projection.admits_member(slot,other));}}assert!(projection.admit_complete(rows.iter().rev().copied()).is_ok());if !rows.is_empty(){assert_eq!(projection.admit_complete(rows.iter().skip(1).copied()),Err(ChildRestoreProjectionError::IncompleteSet));assert_eq!(projection.admit_complete([rows[0],rows[0]]),Err(ChildRestoreProjectionError::DuplicateChild));}}}
}

#[test]
fn original_projection_keeps_reference_field_and_walk_limits(){
 let child=|index:usize|serde_json::json!({"slot":"members","childId":index.to_string(),"artifactId":index.to_string(),"kind":"s.test.member","standard":"v1","subset":"all"});let mut parent=Parent((0..64).map(child).collect());assert_eq!(ChildRestoreProjection::from_snapshot(&parent).unwrap().len(),64);parent.0.push(child(64));assert!(matches!(ChildRestoreProjection::from_snapshot(&parent),Err(ChildRestoreProjectionError::ReferenceLimit)));parent.0=vec![child(0)];parent.0[0]["childId"]=Value::String("ä".repeat(128));assert!(ChildRestoreProjection::from_snapshot(&parent).is_ok());parent.0[0]["childId"]=Value::String(format!("{}x","ä".repeat(128)));assert!(matches!(ChildRestoreProjection::from_snapshot(&parent),Err(ChildRestoreProjectionError::InvalidReference)));
}

struct SparseParent(usize);
impl ArtifactCompositionFields for SparseParent {
 fn visit_child_refs<'a,V:ChildRefVisitor<'a>>(&'a self,visitor:&mut V)->Result<(),V::Error>{for _ in 0..self.0{visitor.step()?;}Ok(())}
}

#[test]
fn original_projection_charges_empty_walk_steps_before_identity_visits(){
 assert!(ChildRestoreProjection::from_snapshot(&SparseParent(256)).unwrap().is_empty());assert!(matches!(ChildRestoreProjection::from_snapshot(&SparseParent(257)),Err(ChildRestoreProjectionError::TraversalLimit)));
}

#[test]
fn borrowed_projection_cursor_keeps_original_until_recipient_accepts(){
 let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let row=&fixture["cases"].as_array().unwrap().iter().find(|row|row["id"]=="one").unwrap()["children"][0];
 let parent=Parent(vec![row.clone()]);let projection=ChildRestoreProjection::from_snapshot(&parent).unwrap();let mut cursor=projection.cursor();
 let expected=["slot","childId","artifactId","kind","standard","subset"].into_iter().map(|key|row[key].as_str().unwrap().len()).sum::<usize>();
 assert_eq!(cursor.next_copy_bytes(),Some(expected));
 assert_eq!(cursor.advance(expected-1,|_,_|->Result<(),()>{panic!("underfunded recipient called")}),Ok(false));
 assert_eq!(cursor.advance(expected,|_,_|Err("refused")),Err("refused"));
 assert_eq!(cursor.next_copy_bytes(),Some(expected));
 assert_eq!(cursor.advance(expected,|slot,fields|{assert_eq!(slot,"members");assert_eq!(fields.child_id,"a");assert_eq!(fields.artifact_id,"x");assert_eq!(fields.artifact_kind,"s.test.member");assert_eq!(fields.standard,"v1");assert_eq!(fields.subset,"all");Ok::<_,()>(())}),Ok(true));
 assert_eq!(cursor.next_copy_bytes(),None);assert_eq!(cursor.advance(expected,|_,_|->Result<(),()>{panic!("completed recipient called")}),Ok(false));
}

#[test]
fn borrowed_cursor_resumes_only_within_the_original_projection(){
 let parent=Parent(vec![serde_json::json!({"slot":"members","childId":"child","artifactId":"artifact","kind":"s.test.member","standard":"v1","subset":"all"})]);
 let projection=ChildRestoreProjection::from_snapshot(&parent).unwrap();
 assert_eq!(projection.visit_steps(),1);
 assert!(projection.cursor_at(0).unwrap().next_copy_bytes().is_some());
 assert!(projection.cursor_at(1).unwrap().next_copy_bytes().is_none());
 assert!(projection.cursor_at(2).is_none());
}

#[test]
fn metered_projection_denial_preserves_source_and_retry_matches_original() {
 let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let law:Value=serde_json::from_str(include_str!("🎟️meter-law.json")).unwrap();
 let row=fixture["cases"].as_array().unwrap().iter().find(|row|row["id"]=="one").unwrap()["children"][0].clone();
 let parent=Parent(vec![row]);
 for case in law["cases"].as_array().unwrap(){
  let maximum=case["maxCharges"].as_u64().unwrap() as usize;let mut admitted=0;let mut spent=0u64;
  let mut copied=0;
  let projection=ChildRestoreProjection::from_snapshot_metered(&parent,&mut copied,|work|{if admitted==maximum{return false} admitted+=1;spent+=work;true});
  let frame=std::mem::size_of::<ChildRestoreProjection<'_>>();
  let state=if copied==0{"zero"}else if copied<2*frame{"partial"}else{"complete"};
  assert_eq!(state,case["copy"].as_str().unwrap(),"{}",case["id"]);
  assert_eq!(projection.is_ok(),case["accepted"].as_bool().unwrap(),"{}",case["id"]);
  match projection { Ok(projection)=>{let original=ChildRestoreProjection::from_snapshot(&parent).unwrap();assert_eq!(projection.len(),original.len());assert_eq!(projection.get(0),original.get(0));assert_eq!(projection.visit_steps(),original.visit_steps());assert!(spent>0);}, Err(error)=>assert_eq!(error,semio_framework_composition_admission::MeteredChildRestoreError::WorkDenied) }
  assert_eq!(parent.0.len(),1);
 }
}

#[test]
fn scoped_projection_reuses_caller_frame_and_clears_after_denial() {
 let fixture:Value=serde_json::from_str(include_str!("🧺️scoped-law.json")).unwrap();
 let row=serde_json::json!({"slot":"members","childId":"child","artifactId":"artifact","kind":"s.test.member","standard":"v1","subset":"all"});
 let parent=Parent(vec![row]);
 let mut recipient=ChildRestoreProjection::empty_recipient();
 let address=&recipient as *const _;
 for case in fixture["cases"].as_array().unwrap(){
  let maximum=case["maxCharges"].as_u64().unwrap() as usize;let mut admitted=0;let mut copied=0;let mut called=false;
  let result=recipient.with_snapshot_scoped(&parent,&mut copied,|_|{if admitted==maximum{return false} admitted+=1;true},|projection|{called=true;assert_eq!(projection as *const _,address);assert_eq!(projection.get(0).unwrap().1.artifact_id,"artifact");});
  assert_eq!(if result.is_ok(){"ready"}else{"pending"},case["result"].as_str().unwrap(),"{}",case["id"]);
  assert_eq!(called,case["callback"].as_bool().unwrap());
  assert!(recipient.is_empty());assert_eq!(recipient.visit_steps(),0);
  assert_eq!(copied==0,maximum==0);
 }
}

#[test]
fn paged_scoped_projection_preserves_rows_and_releases_cancelled_pages() {
 let law:Value=serde_json::from_str(include_str!("🧺️pages-law.json")).unwrap();
 assert_eq!(semio_framework_composition_admission::CHILD_RESTORE_SCOPED_PAGE_ROWS,law["pageRows"].as_u64().unwrap() as usize);
 let row=serde_json::json!({"slot":"members","childId":"child","artifactId":"artifact","kind":"s.test.member","standard":"v1","subset":"all"});
 let parent=Parent(vec![row]);
 for count in law["cancelAfter"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize){
  let mut frame=semio_framework_composition_admission::PagedChildRestoreProjection::empty();
  let bytes=semio_framework_composition_admission::PagedChildRestoreProjection::page_birth_bytes();
  assert_eq!(if frame.try_admit_page(bytes-1).unwrap().is_none(){"pending"}else{"admitted"},law["underfunded"].as_str().unwrap());
  for _ in 0..count{assert!(frame.try_admit_page(bytes).unwrap().unwrap()>=bytes);}
  if count==law["pageCount"].as_u64().unwrap() as usize {
   let mut cancelled_copied=0;let mut charges=0;let mut cancelled_callback=false;
   let cancelled=frame.with_snapshot_scoped(&parent,&mut cancelled_copied,|_|{charges+=1;charges<=2},|_|{cancelled_callback=true;});
   assert!(matches!(cancelled,Err(semio_framework_composition_admission::MeteredChildRestoreError::WorkDenied)));assert!(!cancelled_callback);assert!(cancelled_copied>0);
   let mut copied=0;let mut called=false;
   let result=frame.with_snapshot_scoped(&parent,&mut copied,|_|true,|source|{called=true;assert_eq!(source.get(0).unwrap().1.artifact_id,"artifact");});
   assert_eq!(if result.is_ok()&&called{"ready"}else{"refused"},law["full"].as_str().unwrap());assert!(copied>0);
  }
  while let Some(bytes)=frame.next_release_bytes(){assert!(frame.release_page(bytes-1).is_none());assert_eq!(frame.release_page(bytes),Some(bytes));}
  assert_eq!(if frame.terminal_is_empty(){"empty"}else{"retained"},law["released"].as_str().unwrap());
 }
}

#[test]
fn paged_and_inline_projection_share_the_neutral_validation_corpus() {
 let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let parent=Parent(case["children"].as_array().unwrap().clone());
  let inline=ChildRestoreProjection::from_snapshot(&parent);
  let mut paged=semio_framework_composition_admission::PagedChildRestoreProjection::empty();
  let grant=semio_framework_composition_admission::PagedChildRestoreProjection::page_birth_bytes();
  while !paged.ready(){assert!(paged.try_admit_page(grant).unwrap().is_some());}
  let mut copied=0;
  let actual=paged.with_snapshot_scoped(&parent,&mut copied,|_|true,|source|{if let Ok(expected)=&inline{assert_eq!(source.len(),expected.len());for index in 0..source.len(){assert_eq!(source.get(index),expected.get(index));}}});
  assert_eq!(actual.is_ok(),case["accepted"].as_bool().unwrap(),"{}",case["id"]);
  assert_eq!(actual.is_ok(),inline.is_ok());
  while let Some(bytes)=paged.next_release_bytes(){assert_eq!(paged.release_page(bytes),Some(bytes));}
  assert!(paged.terminal_is_empty());
 }
}

mod owned_pages_tests {
use super::*;
#[test]
fn owned_paged_source_keeps_exact_rows_across_denial_and_paid_page_close() {
 let law:Value=serde_json::from_str(include_str!("🧺️owned-pages.json")).unwrap();
 let parent=Parent(law["rows"].as_array().unwrap().clone());
 let count=law["pageCount"].as_u64().unwrap() as usize;
 for cancelled in law["cancelAfter"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize) {
  let mut frame=semio_framework_composition_admission::OwnedPagedChildRestoreProjection::empty();
  let bytes=semio_framework_composition_admission::OwnedPagedChildRestoreProjection::page_birth_bytes();
  assert!(frame.try_admit_page(bytes-1).unwrap().is_none());
  for _ in 0..cancelled { assert!(frame.try_admit_page(bytes).unwrap().unwrap()>=bytes); }
  if cancelled==count {
   let mut copied=0;let mut charges=0;
   let denied=frame.select_snapshot(&parent,law["selectedIndex"].as_u64().unwrap() as usize,&mut copied,|_|{charges+=1;charges<=2});
   assert_eq!(if denied.is_err(){"pending"}else{"ready"},law["denied"].as_str().unwrap());
   assert!(frame.source_is_empty());
   let mut copied=0;
   let (length,row)=frame.select_snapshot(&parent,law["selectedIndex"].as_u64().unwrap() as usize,&mut copied,|_|true).unwrap();
   assert_eq!(length,parent.0.len());let (slot,fields)=row.unwrap();assert_eq!(slot,"members");
   assert_eq!(fields.child_id,law["expectedChild"].as_str().unwrap());assert_eq!(fields.artifact_id,law["expectedArtifact"].as_str().unwrap());
   let selected_source=parent.0[law["selectedIndex"].as_u64().unwrap() as usize]["childId"].as_str().unwrap();
   assert_eq!(std::ptr::eq(fields.child_id.as_ptr(),selected_source.as_ptr()),law["selectedBorrow"].as_bool().unwrap());
   assert_eq!(if fields.child_id!=fields.artifact_id{"ready"}else{"bad"},law["retry"].as_str().unwrap());assert!(frame.source_is_empty());
   let (_,continued)=frame.select_snapshot(&parent,0,&mut copied,|_|true).unwrap();assert_eq!(continued.unwrap().1.child_id,law["continuationChild"].as_str().unwrap());assert!(frame.source_is_empty());
   let (length,row)=frame.select_snapshot(&parent,parent.0.len(),&mut copied,|_|true).unwrap();
   assert_eq!(length,parent.0.len());assert_eq!(if row.is_none(){"end"}else{"row"},law["end"].as_str().unwrap());
  }
  while let Some(bytes)=frame.next_release_bytes(){assert!(frame.release_page(bytes-1).is_none());assert_eq!(frame.release_page(bytes),Some(bytes));}
  assert_eq!(if frame.terminal_is_empty(){"empty"}else{"retained"},law["released"].as_str().unwrap());
 }
}

#[test]
fn owned_paged_source_matches_existing_neutral_projection_corpus() {
 let law:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){
  let parent=Parent(case["children"].as_array().unwrap().clone());let expected=ChildRestoreProjection::from_snapshot(&parent);
  let mut frame=semio_framework_composition_admission::OwnedPagedChildRestoreProjection::empty();let bytes=semio_framework_composition_admission::OwnedPagedChildRestoreProjection::page_birth_bytes();
  while !frame.ready(){assert!(frame.try_admit_page(bytes).unwrap().is_some());}
  let mut copied=0;let actual=frame.select_snapshot(&parent,0,&mut copied,|_|true);
  assert_eq!(actual.is_ok(),case["accepted"].as_bool().unwrap(),"{}",case["id"]);assert_eq!(actual.is_ok(),expected.is_ok());
  if let (Ok((length,row)),Ok(expected))=(actual,expected){assert_eq!(length,expected.len());assert_eq!(row,expected.get(0));}
  assert!(frame.source_is_empty());while let Some(bytes)=frame.next_release_bytes(){assert_eq!(frame.release_page(bytes),Some(bytes));}assert!(frame.terminal_is_empty());
 }
}

#[test]
fn owned_paged_source_recovers_owned_identity_after_interrupted_visit() {
 struct Interrupted;
 impl ArtifactCompositionFields for Interrupted {
  fn child_slots()->&'static[ChildSlotSpec]{Parent::child_slots()}
  fn visit_child_refs<'a,V:ChildRefVisitor<'a>>(&'a self,visitor:&mut V)->Result<(),V::Error>{visitor.step()?;visitor.child("members",ChildRefFields{child_id:"child-one",artifact_id:"artifact-one",artifact_kind:"s.test.member",standard:"v1",subset:"all"})?;panic!("interrupt after retained owned identity")}
 }
 let law:Value=serde_json::from_str(include_str!("🧺️owned-pages.json")).unwrap();let parent=Parent(law["rows"].as_array().unwrap().clone());
 let mut frame=semio_framework_composition_admission::OwnedPagedChildRestoreProjection::empty();let bytes=semio_framework_composition_admission::OwnedPagedChildRestoreProjection::page_birth_bytes();while !frame.ready(){assert!(frame.try_admit_page(bytes).unwrap().is_some());}
 let mut copied=0;let interrupted=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||frame.select_snapshot(&Interrupted,0,&mut copied,|_|true)));
 assert!(interrupted.is_err());assert!(copied>0);let demand=frame.next_discard_copy_bytes().unwrap();
 assert!(frame.discard_one_page(demand-1).is_none());assert_eq!(if !frame.source_is_empty(){"cleanup"}else{"empty"},law["interrupted"].as_str().unwrap());
 while let Some(demand)=frame.next_discard_copy_bytes(){assert_eq!(frame.discard_one_page(demand),Some(demand));}
 let (_,row)=frame.select_snapshot(&parent,0,&mut copied,|_|true).unwrap();assert_eq!(if row.is_some(){"ready"}else{"empty"},law["afterCleanup"].as_str().unwrap());
 while let Some(bytes)=frame.next_release_bytes(){assert_eq!(frame.release_page(bytes),Some(bytes));}assert!(frame.terminal_is_empty());
}

}
