//! 🧪️ Combined tape preview and field classification candidate law.
use super::*;
use crate::clipboard_field_candidate::FieldKind;
use crate::clipboard_field_driver_candidate::{DriverStep, FieldDriver};
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

#[test]
fn denied_destination_retries_original_preview_and_publishes_fields_once() {
 let law: serde_json::Value = serde_json::from_str(include_str!("clipboard-field-driver-law.json")).unwrap();
 let mut bytes = PagedList::<u8, 32>::new();
 let mut fields = PagedList::<usize, 8>::new();
 let mut rows = PagedList::<usize, 8>::new();
 for row in law["rows"].as_array().unwrap() {
  for field in row.as_array().unwrap() {
   bytes.extend(field.as_str().unwrap().as_bytes().iter().copied());
   fields.push(bytes.len());
  }
  rows.push(fields.len());
 }
 let maximum_chunk = law["maximumChunkBytes"].as_u64().unwrap() as usize;
 let grant = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 8192, maximum_capacity_bytes: 8192, maximum_release_bytes: 8192, maximum_depth: 64 };
 let mut wallet = AuthoringWallet::new(grant, 1 << 20); let mut cursor = ClipboardTapeCursor::default(); let mut driver = FieldDriver::new(1, law["locale"] == "de");
 let denied = RetainedCloneGrant { maximum_items: law["deniedItems"].as_u64().unwrap() as usize, ..grant };
 wallet.run(denied, 1024, |effect| {
  let ClipboardTapeStep::Preview(preview) = cursor.preview(&bytes, &fields, &rows, maximum_chunk, effect).result.unwrap() else { panic!("row preview") };
  assert!(matches!(preview.event(), ClipboardTapeEvent::Row { row: 0, columns: 2 }));
  let (step, progress) = driver.preview(preview, effect).result.unwrap(); assert_eq!(step, DriverStep::Pending); assert!(progress.fits(denied));
 }).unwrap().unwrap();
 let mut output = Vec::new(); let mut complete = false;
 for _ in 0..100 {
  if driver.field_due() {
   let work = driver.finish_work_demand().unwrap();
   let turn = wallet.run(grant, work, |effect| driver.finish(effect)).unwrap().unwrap().output;
   let (step, progress) = turn.result.unwrap(); assert_eq!(step, DriverStep::FieldReady); assert!(progress.fits(grant));
   let turn = wallet.run(grant, 1, |effect| driver.take(effect)).unwrap().unwrap().output;
   let (field, progress) = turn.result.unwrap().unwrap(); assert!(progress.fits(grant)); output.push(field); continue;
  }
  let state = wallet.run(grant, 4096, |effect| {
   let turn = cursor.preview(&bytes, &fields, &rows, maximum_chunk, effect);
   match turn.result.unwrap() {
    ClipboardTapeStep::Pending => false, ClipboardTapeStep::Complete => true,
    ClipboardTapeStep::Preview(preview) => { let (step, progress) = driver.preview(preview, effect).result.unwrap(); assert_eq!(step, DriverStep::Advanced); assert!(progress.fits(grant)); false },
   }
  }).unwrap().unwrap().output;
  if state { complete = true; break; }
 }
 assert!(complete);
 let expected = law["expected"].as_array().unwrap();
 assert_eq!(output.len(), expected.len());
 for (actual, case) in output.iter().zip(expected) {
  let index = |name| case[name].as_u64().unwrap() as usize;
  let kind = match case["kind"].as_str().unwrap() {
   "formula" => FieldKind::Formula { start: index("start"), end: index("end") },
   "number" => FieldKind::Number(case["number"].as_f64().unwrap()),
   _ => panic!("unknown classified field"),
  };
  assert_eq!((actual.row, actual.column, actual.kind), (index("row"), index("column"), kind));
 }
}

#[test]
fn long_decimal_crosses_tape_pages_without_losing_retry_or_exact_value() {
 let text = format!("1{}e-800", "0".repeat(800));
 let bytes = PagedList::<u8, 2048>::from(text.as_bytes().to_vec());
 let fields = PagedList::<usize, 8>::from(vec![text.len()]); let rows = PagedList::<usize, 8>::from(vec![1]);
 let grant = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 16384, maximum_capacity_bytes: 16384, maximum_release_bytes: 16384, maximum_depth: 64 };
 let mut wallet = AuthoringWallet::new(grant, 1 << 20); let mut cursor = ClipboardTapeCursor::default(); let mut driver = FieldDriver::new(73, false);
 let mut output = None; let mut complete = false;
 for _ in 0..5000 {
  if driver.field_due() {
   let work = driver.finish_work_demand().unwrap();
   let denied = wallet.run(grant, 1, |effect| driver.finish(effect)).unwrap().unwrap().output;
   assert_eq!(denied.result.unwrap().0, DriverStep::Pending); assert_eq!(denied.work, 0);
   let turn = wallet.run(grant, work, |effect| driver.finish(effect)).unwrap().unwrap().output; assert_eq!(turn.result.unwrap().0, DriverStep::FieldReady);
   output = Some(wallet.run(grant, 1, |effect| driver.take(effect)).unwrap().unwrap().output.result.unwrap().unwrap().0); continue;
  }
  let done = wallet.run(grant, 4096, |effect| match cursor.preview(&bytes, &fields, &rows, 7, effect).result.unwrap() {
   ClipboardTapeStep::Pending => false, ClipboardTapeStep::Complete => true,
   ClipboardTapeStep::Preview(preview) => { let (step, progress) = driver.preview(preview, effect).result.unwrap(); assert_eq!(step, DriverStep::Advanced); assert!(progress.fits(grant)); false },
  }).unwrap().unwrap().output;
  if done { complete = true; break; }
 }
 assert!(complete); let result = output.unwrap(); assert_eq!(result.kind, FieldKind::Number(text.parse::<f64>().unwrap()));
}
