//! 🧪️ Projected native fields retain original custody under the finite original caller.
use super::retained_projected_clone::ProjectedFieldCloneWork;
use super::retained_host_scratch_laws::{observed,close,clock};
use super::retained_scratch_driver::{funded_turn,funded_source_turn,replied};
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OperationId,Generation,close_original_effect_step};
use semio_framework_value::RetainedCloneGrant;
use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
use semio_framework_value::retained_clone::{RetainedCloneSource,RetainedOwnedProjectionAdmission};
#[test]
fn projected_native_fields_preserve_original_receipts_and_prefix_custody(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("📁️cases.json")).unwrap();
 let policy:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json")).unwrap();
 let stock:RetainedCloneGrant=serde_json::from_value(policy["grant"].clone()).unwrap();
 for case in cases.as_array().unwrap(){for cut in [None,Some(0),Some(1)]{
  let input=case["input"].as_str().unwrap().to_owned();
  let mut admission=RetainedCloneSource::<String,String>::admission_borrowed(input);
  let mut source=None;let mut calls=0;
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(policy["operation"].as_u64().unwrap()),Generation(policy["generation"].as_u64().unwrap()),stock,clock,policy["deadlineUs"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());
  let mut decoder=OriginalJobDecodeOwner::empty();
  while source.is_none(){calls+=1;assert!(calls<=200);caller.turn_with_decoder(stock,&mut decoder,|cx|observed(cx,|cx|{
   funded_turn(cx,|effect|if admission.phase()=="ready"{admission.take_output(&mut source,effect)}else{admission.advance(effect)})?;Ok(())
  })).unwrap()}
  assert!(admission.terminal_is_empty());let mut source=source.unwrap();let address=source.try_borrow().unwrap().get().as_ptr();
  let mut projection=None;let mut retained=RetainedOwnedProjectionAdmission::<String>::default();
  while projection.is_none(){calls+=1;assert!(calls<=200);caller.turn_with_decoder(stock,&mut decoder,|cx|observed(cx,|cx|{
   let admitted=retained.borrow().is_ok();
   funded_source_turn(cx,|effect|{let result=match replied(effect,|effect,reply|if admitted{retained.take(&mut projection,effect,reply)}else{retained.admit(source.try_borrow()?,effect,reply)}){Ok(Some(step))=>step,Ok(None)=>Ok(RetainedCloneStep::Progress(Default::default())),Err(error)=>Err(error)};RetainedWorkOutcome{result,work:effect.performed_work()}})?;Ok(())
  })).unwrap()}
  assert!(retained.terminal_is_empty());
  let mut work=caller.turn_with_decoder(stock,&mut decoder,|cx|Ok(ProjectedFieldCloneWork::new(projection.take().unwrap(),cx))).unwrap();let mut turns=0;
  while !work.ready(){if cut==Some(turns){break}calls+=1;turns+=1;assert!(calls<=200);caller.turn_with_decoder(stock,&mut decoder,|cx|observed(cx,|cx|work.step(cx))).unwrap();}
  let mut output=None;
  if cut.is_none(){while output.is_none(){calls+=1;assert!(calls<=200);caller.turn_with_decoder(stock,&mut decoder,|cx|observed(cx,|cx|work.take_into(&mut output,cx))).unwrap();}assert_eq!(output.as_deref(),case["expected"].as_str())}
  assert_eq!(source.try_borrow().unwrap().get().as_ptr(),address);
  work.begin_close();while !work.terminal_is_empty(){calls+=1;assert!(calls<=200);caller.turn_with_decoder(stock,&mut decoder,|cx|observed(cx,|cx|cx.with_original_retirement(|cx|{
   for _ in 0..512{if work.terminal_is_empty()||cx.should_yield(){break}let body=cx.retained_grant().maximum_copy_bytes;let d=work.next_close_demands(body)?;let step=close_original_effect_step(cx,d,|effect|work.close_step(body,effect))?;if step.progress()==Default::default(){break}}Ok(())
  }))).unwrap()}
  if let Some(output)=output{close(output,&mut caller,&mut decoder,stock,&mut calls)}
  while !source.terminal_is_empty(){calls+=1;assert!(calls<=200);caller.turn_with_decoder(stock,&mut decoder,|cx|observed(cx,|cx|cx.with_original_retirement(|cx|{
   for _ in 0..512{if source.terminal_is_empty()||cx.should_yield(){break}let body=cx.retained_grant().maximum_copy_bytes;let d=source.next_close_demand(body)?;let step=close_original_effect_step(cx,d,|effect|source.close_step(body,effect))?;if step.progress()==Default::default(){break}}Ok(())
  }))).unwrap()}
  while !decoder.terminal_is_empty(){calls+=1;assert!(calls<=200);caller.turn(stock,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}
  assert_eq!(caller.stock(),stock);assert!(caller.cumulative_receipt().fits(stock));assert!(policy["fuel"].as_u64().unwrap()-caller.fuel_remaining()<32000);caller.retire(stock);
 }}
}
