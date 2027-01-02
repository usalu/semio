//! 🧪️ The physical record machine consumes and returns its authenticated pages.
use super::*;
use super::super::natural_paged_utf8::PagedUtf8Step;
use semio_framework_value::{paged::PagedBytes,retirement::controlled::ControlledRetirement};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_plugin::__job::{Generation,OperationId,close_original_source_effect_step};

#[test]
fn real_validated_pages_feed_existing_record_cases_and_return_on_cancellation(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("../🚪️io/native-step-record-cases.json")).unwrap();let mut rows=cases["cases"].as_array().unwrap().clone();rows.push(serde_json::json!({"id":"page-boundary","records":[format!("{}#1=THING('🧱;');", " ".repeat(252))," #2=THING();"]}));rows.push(serde_json::json!({"id":"invalid-byte-offset","records":[format!("{}A(1));", " ".repeat(255))],"error_offset":259}));let stock=OriginalWorkFixture::stock();
 for row in &rows{for cancel in [false,true]{
  let expected:Vec<&str>=row["records"].as_array().unwrap().iter().map(|s|s.as_str().unwrap()).collect();let text=expected.concat();let pages=PagedBytes::try_from_slice(text.as_bytes()).unwrap();let pointer=pages.contiguous_at(0).map(|p|p.as_ptr());
  let mut source=Some(ControlledRetirement::new(pages).unwrap_or_else(|_|panic!("original page owner")));let mut reader=None;let mut validated=None;let mut job=OriginalWorkFixture::hosted(1<<44);
  for _ in 0..64{if validated.is_some(){break}job.turn(stock,|cx|IfcPagedUtf8::admit(&mut source,&mut reader,&mut validated,cx)).unwrap();}
  let mut validated=validated.expect("source admitted");for _ in 0..10000{if job.turn(stock,|cx|validated.advance(256,cx)).unwrap()==PagedUtf8Step::Valid{break}}
  let mut input=Some(validated);let mut output=None;assert!(!job.turn(Default::default(),|cx|IfcPagedRecord::admit(&mut input,&mut output,cx)).unwrap());assert!(input.is_some());
  assert!(job.turn(stock,|cx|input.as_mut().unwrap().rewind_validated(cx)).unwrap());let mut one=stock;one.maximum_items=1;assert!(!job.turn(one,|cx|IfcPagedRecord::admit(&mut input,&mut output,cx)).unwrap());assert!(input.is_some()&&output.is_none());
  for _ in 0..64{if output.is_some(){break}job.turn(stock,|cx|IfcPagedRecord::admit(&mut input,&mut output,cx)).unwrap();}
  let mut owner=output.expect("validated source admitted");let mut foreign=OriginalWorkFixture::with_identity(OperationId(993),Generation(19));assert!(foreign.turn(stock,|cx|owner.advance(cx).map_err(|failure|failure.original)).is_err());foreign.finish();
  assert!(job.turn(Default::default(),|cx|owner.advance(cx).map_err(|failure|failure.original)).unwrap().is_none());let mut ranges=Vec::new();let mut complete=false;let mut error_offset=None;let mut failed=false;
  for _ in 0..10000{let next=job.turn(stock,|cx|owner.advance(cx).map_err(|failure|{error_offset=failure.offset;failure.original}));match next{Ok(Some(step))=>{if let Some(range)=step.range{ranges.push((range.start,range.end));}if step.complete{complete=true;break}},Ok(None)=>{},Err(_)=>{failed=true;break}}if cancel&&owner.cursor.offset()>2{break}}
  if !cancel{if let Some(offset)=row["error_offset"].as_u64(){assert!(failed);assert_eq!(error_offset,Some(offset as usize));}else{assert!(complete);let actual:Vec<&str>=ranges.iter().map(|&(a,b)|&text[a..b]).collect();assert_eq!(actual,expected,"{}",row["id"]);}}else{job.cancel().cancel();assert!(job.turn(stock,|cx|owner.advance(cx).map_err(|failure|failure.original)).unwrap().is_none());}
  if complete{let mut finished=Some(owner);let mut validated=None;assert!(!job.turn(Default::default(),|cx|IfcPagedRecord::finish(&mut finished,&mut validated,cx)).unwrap());assert!(finished.is_some());for _ in 0..64{if validated.is_some(){break}job.turn(stock,|cx|IfcPagedRecord::finish(&mut finished,&mut validated,cx)).unwrap();}let mut validated=validated.expect("same validated page owner");assert!(finished.is_none());for _ in 0..64{if source.is_some(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|validated.return_source(&mut source,cx))).unwrap();}drop(validated);}else{for _ in 0..64{if source.is_some(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|owner.close_step(&mut source,cx))).unwrap();}drop(owner);}
  let mut returned=source.expect("exact pages returned");assert_eq!(returned.original().unwrap().contiguous_at(0).map(|p|p.as_ptr()),pointer);assert_eq!(returned.original().unwrap().iter().collect::<Vec<_>>(),text.as_bytes());
  for _ in 0..10000{if returned.terminal_is_empty(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=returned.next_demand(body)?;close_original_source_effect_step(cx,demand,|effect|returned.step(body,effect))?;Ok(())})).unwrap();}
  assert!(returned.terminal_is_empty());drop(returned);job.finish();
 }}
}
