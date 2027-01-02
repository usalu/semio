//! 🧪️ The first FILE_DESCRIPTION decisions retain their actual original page owner.
use super::*;
use super::super::natural_paged_lexer::IfcPagedLexer;
use super::super::natural_paged_opening::IfcPagedOpening;
use super::super::natural_paged_utf8::{IfcPagedUtf8,PagedUtf8Step};
use semio_framework_value::{paged::PagedBytes,retirement::controlled::ControlledRetirement};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_plugin::__job::{Generation,OperationId,close_original_source_effect_step};

#[test]
fn accepted_opening_drives_original_description_name_and_outer_token(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🚪️io/native-step-file-description-cases.json")).unwrap();let stock=OriginalWorkFixture::stock();
 for row in fixture["cases"].as_array().unwrap(){for cancel in [false,true]{
  let intro=fixture["intro"].as_str().unwrap();let record=row["record"].as_str().unwrap();let text=format!("{}{}{}{}"," ".repeat(255),intro,record,fixture["tail"].as_str().unwrap());let pages=PagedBytes::try_from_slice(text.as_bytes()).unwrap();let pointer=pages.contiguous_at(0).map(|p|p.as_ptr());let mut source=Some(ControlledRetirement::new(pages).unwrap_or_else(|_|panic!("original page owner")));let mut reader=None;let mut validated=None;let mut job=OriginalWorkFixture::hosted(1<<44);
  for _ in 0..64{if validated.is_some(){break}job.turn(stock,|cx|IfcPagedUtf8::admit(&mut source,&mut reader,&mut validated,cx)).unwrap();}let mut validated=validated.unwrap();for _ in 0..10000{if job.turn(stock,|cx|validated.advance(256,cx)).unwrap()==PagedUtf8Step::Valid{break}}
  let mut input=Some(validated);let mut lexer=None;for _ in 0..64{if lexer.is_some(){break}job.turn(stock,|cx|IfcPagedLexer::admit(&mut input,&mut lexer,cx)).unwrap();}let mut opening=None;for _ in 0..64{if opening.is_some(){break}job.turn(stock,|cx|IfcPagedOpening::admit(&mut lexer,&mut opening,cx)).unwrap();}let mut opening=opening.unwrap();for _ in 0..20000{if opening.ready(){break}job.turn(stock,|cx|opening.advance(cx).map_err(|error|error.original)).unwrap();}assert!(opening.ready());
  let mut opening=Some(opening);let mut header=None;for _ in 0..64{if header.is_some(){break}job.turn(stock,|cx|IfcPagedOpening::finish(&mut opening,&mut header,cx)).unwrap();}let mut description=None;let mut one=stock;one.maximum_items=1;assert!(!job.turn(one,|cx|IfcPagedDescription::admit(&mut header,&mut description,cx)).unwrap());assert!(header.is_some()&&description.is_none());for _ in 0..64{if description.is_some(){break}job.turn(stock,|cx|IfcPagedDescription::admit(&mut header,&mut description,cx)).unwrap();}let mut owner=description.unwrap();
  let mut foreign=OriginalWorkFixture::with_identity(OperationId(996),Generation(19));assert!(foreign.turn(stock,|cx|owner.advance(cx).map_err(|error|error.original)).is_err());foreign.finish();let mut offset=None;let mut failed=false;
  for _ in 0..20000{if owner.ready(){break}let result=job.turn(stock,|cx|owner.advance(cx).map_err(|error|{offset=error.offset;error.original}));if result.is_err(){failed=true;break}if cancel&&owner.header.lexer().offset()>255+intro.len()+3{break}}
  if cancel{job.cancel().cancel();}else if row["id"]=="wrong-record-name"{assert!(failed);assert_eq!(offset,Some(255+intro.len()+record.find("FILE_NAME").unwrap()));}else{assert!(owner.ready());let origin=255+intro.len()+record.find("FILE_DESCRIPTION").unwrap();let outer=origin+"FILE_DESCRIPTION".len();assert_eq!(job.turn(stock,|cx|owner.frontier(cx)).unwrap(),Some((origin,outer,outer+1)));}
  for _ in 0..64{if source.is_some(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|owner.close_step(&mut source,cx))).unwrap();}let mut returned=source.unwrap();assert_eq!(returned.original().unwrap().contiguous_at(0).map(|p|p.as_ptr()),pointer);assert_eq!(returned.original().unwrap().iter().collect::<Vec<_>>(),text.as_bytes());drop(owner);
  for _ in 0..10000{if returned.terminal_is_empty(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=returned.next_demand(body)?;close_original_source_effect_step(cx,demand,|effect|returned.step(body,effect))?;Ok(())})).unwrap();}assert!(returned.terminal_is_empty());drop(returned);job.finish();
 }}
}
