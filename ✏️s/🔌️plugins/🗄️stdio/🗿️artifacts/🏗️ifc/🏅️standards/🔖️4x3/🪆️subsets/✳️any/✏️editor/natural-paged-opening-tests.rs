//! 🧪️ Existing STEP exchange opening vectors consume the actual validated page owner.
use super::*;
use super::super::natural_paged_utf8::{IfcPagedUtf8,PagedUtf8Step};
use semio_framework_value::{paged::PagedBytes,retirement::controlled::ControlledRetirement};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_plugin::__job::{Generation,OperationId,close_original_source_effect_step};

#[test]
fn original_paged_tokens_follow_existing_opening_grammar_and_return_exact_owner(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("../🚪️io/native-step-exchange-start-cases.json")).unwrap();let stock=OriginalWorkFixture::stock();
 for row in cases.as_array().unwrap(){for cancel in [false,true]{
  let text=format!("{}{}", " ".repeat(255),row["source"].as_str().unwrap());let pages=PagedBytes::try_from_slice(text.as_bytes()).unwrap();let pointer=pages.contiguous_at(0).map(|p|p.as_ptr());let mut source=Some(ControlledRetirement::new(pages).unwrap_or_else(|_|panic!("original page owner")));let mut reader=None;let mut validated=None;let mut job=OriginalWorkFixture::hosted(1<<44);
  for _ in 0..64{if validated.is_some(){break}job.turn(stock,|cx|IfcPagedUtf8::admit(&mut source,&mut reader,&mut validated,cx)).unwrap();}let mut validated=validated.unwrap();for _ in 0..10000{if job.turn(stock,|cx|validated.advance(256,cx)).unwrap()==PagedUtf8Step::Valid{break}}
  let mut input=Some(validated);let mut lexer=None;for _ in 0..64{if lexer.is_some(){break}job.turn(stock,|cx|IfcPagedLexer::admit(&mut input,&mut lexer,cx)).unwrap();}let mut opening=None;let mut one=stock;one.maximum_items=1;assert!(!job.turn(one,|cx|IfcPagedOpening::admit(&mut lexer,&mut opening,cx)).unwrap());assert!(lexer.is_some()&&opening.is_none());for _ in 0..64{if opening.is_some(){break}job.turn(stock,|cx|IfcPagedOpening::admit(&mut lexer,&mut opening,cx)).unwrap();}let mut owner=opening.unwrap();
  let mut foreign=OriginalWorkFixture::with_identity(OperationId(995),Generation(19));assert!(foreign.turn(stock,|cx|owner.advance(cx).map_err(|error|error.original)).is_err());foreign.finish();let mut offset=None;let mut failed=false;
  for _ in 0..20000{if owner.ready(){break}let result=job.turn(stock,|cx|owner.advance(cx).map_err(|error|{offset=error.offset;error.original}));if result.is_err(){failed=true;break}if cancel&&owner.lexer.offset()>257{break}}
  if cancel{job.cancel().cancel();}else if let Some(after)=row["after"].as_u64(){assert!(owner.ready());assert_eq!(owner.offset(),255+after as usize);}else{assert!(failed);assert_eq!(offset,Some(255+row["error"].as_u64().unwrap() as usize));}
  if owner.ready()&&!cancel{let mut holder=Some(owner);let mut returned_lexer=None;assert!(!job.turn(Default::default(),|cx|IfcPagedOpening::finish(&mut holder,&mut returned_lexer,cx)).unwrap());assert!(holder.is_some());for _ in 0..64{if returned_lexer.is_some(){break}job.turn(stock,|cx|IfcPagedOpening::finish(&mut holder,&mut returned_lexer,cx)).unwrap();}let mut returned_lexer=returned_lexer.unwrap();assert_eq!(returned_lexer.opening_end,255+row["after"].as_u64().unwrap() as usize);assert_eq!(returned_lexer.lexer.offset(),returned_lexer.opening_end);for _ in 0..64{if source.is_some(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|returned_lexer.lexer.close_step(&mut source,cx))).unwrap();}drop(returned_lexer);}else{for _ in 0..64{if source.is_some(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|owner.close_step(&mut source,cx))).unwrap();}drop(owner);}
  let mut returned=source.unwrap();assert_eq!(returned.original().unwrap().contiguous_at(0).map(|p|p.as_ptr()),pointer);assert_eq!(returned.original().unwrap().iter().collect::<Vec<_>>(),text.as_bytes());for _ in 0..10000{if returned.terminal_is_empty(){break}job.turn(stock,|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=returned.next_demand(body)?;close_original_source_effect_step(cx,demand,|effect|returned.step(body,effect))?;Ok(())})).unwrap();}assert!(returned.terminal_is_empty());drop(returned);job.finish();
 }}
}
