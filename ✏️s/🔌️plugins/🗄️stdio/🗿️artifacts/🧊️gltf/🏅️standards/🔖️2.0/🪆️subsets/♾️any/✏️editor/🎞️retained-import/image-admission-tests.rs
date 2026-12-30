//! 🧪️ Original image selection and paid format classification laws.
use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn first_file_is_borrowed_and_classified_only_after_admission(){
 let law:serde_json::Value=serde_json::from_str(include_str!("image-admission.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){
  let bytes:Vec<u8>=case["bytes"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();
  let files=vec![(case["name"].as_str().unwrap().to_owned(),bytes),("ignored.png".into(),vec![137,80,78,71,13,10,26,10])];
  let other=files.clone();let mut caller=OriginalWorkFixture::new();let stock=OriginalWorkFixture::stock();let mut owner=ImageAdmission::default();
  let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:ImageAdmission::quote().copied_bytes,maximum_depth:1,..Default::default()};let short=RetainedCloneGrant{maximum_copy_bytes:exact.maximum_copy_bytes-1,..exact};
  caller.work_turn(stock,4096,|cx|cx.with_retained_loan(short,|cx|{assert_eq!(owner.advance(&files,cx)?,ImageStep::Pending);Ok(())})).unwrap();assert!(owner.empty());
  let result=caller.work_turn(stock,4096,|cx|cx.with_retained_loan(exact,|cx|owner.advance(&files,cx))).unwrap();
  assert_eq!(result,case["mime"].as_str().map_or(ImageStep::Unsupported,ImageStep::Ready));
  caller.work_turn(stock,4096,|cx|{let selected=owner.selected(&files,cx).unwrap();assert_eq!(selected.0.as_ptr(),files[0].0.as_ptr());assert_eq!(selected.1.as_ptr(),files[0].1.as_ptr());assert!(owner.selected(&other,cx).is_none());Ok(())}).unwrap();
  let error=caller.work_turn(stock,4096,|cx|owner.advance(&other,cx)).unwrap_err();caller.retire_owned(error,stock);
  caller.cancel().cancel_now();caller.turn(stock,|cx|{assert!(owner.selected(&files,cx).is_none());Ok(())}).unwrap();
  for _ in 0..100{if owner.empty(){break}caller.turn(stock,|cx|{owner.close(cx)?;Ok(())}).unwrap()}assert!(owner.empty());caller.retire_owned(other,stock);caller.retire_owned(files,stock);caller.finish();
 }
}
#[test]
fn empty_pick_is_refused_without_selecting_an_owner(){
 let files=Vec::new();let mut caller=OriginalWorkFixture::new();let stock=OriginalWorkFixture::stock();let mut owner=ImageAdmission::default();
 let result=caller.work_turn(stock,4096,|cx|owner.advance(&files,cx)).unwrap();assert_eq!(result,ImageStep::Missing);
 caller.work_turn(stock,4096,|cx|{assert!(owner.selected(&files,cx).is_none());Ok(())}).unwrap();
 for _ in 0..100{if owner.empty(){break}caller.turn(stock,|cx|{owner.close(cx)?;Ok(())}).unwrap()}assert!(owner.empty());caller.retire_owned(files,stock);caller.finish();
}
