//! 🧪️ Genuine decoder work admission precedes scalar validation and successful payload publication.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
#[test]
fn borrowed_scalar_original_work_preserves_invalid_and_denied_receipts(){
 let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🧪️tests/scalar.json")).unwrap();
 let g=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 for row in fixture["cases"].as_array().unwrap(){
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(901),Generation(23),g,||Some(1),u64::MAX,1<<20);let mut decoder=caller.receipted_decoder(g);let mut captured=None;
  let fuel=row["fuel"].as_u64().unwrap();
  for _ in 0..64 {
  caller.turn_with_decoder(g,&mut decoder,|cx|{
   let mut result = None;
   let mut outcome = None;
   let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1,maximum_depth:1,..Default::default()};
   if fuel == 0 {
       cx.with_original_work_loan(0,u64::MAX,|cx|{
           assert!(!cx.with_native_receiving(&mut outcome, |_,_|unreachable!())?);
           Ok(())
       })?;
       assert!(outcome.is_none());
       assert_eq!(row["work"],0);
       assert_eq!(row["copy"],0);
       captured=Some(None);
       return Ok(());
   }
   if !cx.with_native_receiving_exact(&mut outcome, (grant,fuel), |native, grant| {
       let mut owner = NativeSnapshotDecodeOwner::new(native, grant);
       let mut output = None;
       let turn = u8::receive_value(&FieldValue::UInt(row["value"].as_u64().unwrap()), &mut output, &mut owner);
       result = Some((turn, owner.progress(), output));
       Ok(())
   })? { return Ok(()); }
   assert!(!outcome.unwrap().is_refused());
   let (turn, progress, output) = result.unwrap();
   let work=row["work"].as_u64().unwrap();assert_eq!(turn.work,u128::from(work),"{row}: {:?} {progress:?}",turn.result);assert_eq!(turn.result.is_ok(),row["valid"].as_bool().unwrap());assert_eq!(output,row["valid"].as_bool().unwrap().then(||row["value"].as_u64().unwrap()as u8));assert_eq!(progress.copied_bytes,row["copy"].as_u64().unwrap()as usize);captured=Some(turn.result.err());Ok(())
  }).unwrap();
  if captured.is_some() { break; }
  }
  let mut errors=semio_framework_value::retirement::controlled::ControlledRetirement::retain(captured.take().unwrap());
  for _ in 0..4096{if errors.terminal_is_empty(){break}caller.turn(g,|cx|cx.with_original_retirement(|cx|{let demand=errors.selected_demand(g.maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|errors.step(g.maximum_copy_bytes,effect))?;Ok(())})).unwrap();}
  assert!(errors.terminal_is_empty());
  caller.close_decoder(&mut decoder,g);
  assert!(decoder.terminal_is_empty());caller.retire(g);
 }
}
