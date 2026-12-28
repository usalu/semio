use super::*;
#[test]
fn grammar_selected_utf8_probe_counts_actual_work_before_error(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../📐️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let bytes:Vec<u8>=row["bytes"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect();let pointer=bytes.as_ptr();
  let mut parser=JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);let mut accept=|_|true;let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new_retained(&mut accept);
  let grant=RetainedCloneGrant{maximum_items:row["items"].as_u64().unwrap()as usize,maximum_depth:1,..Default::default()};let mut effects=semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));let mut result=None;effects.run(grant,1<<20,|effect|{result=Some(parser.step_source(bytes.as_slice(),1,&mut control,effect,false));semio_framework_value::RetainedWorkPoll::<(),ValueError>::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(effects.take_admitted(),Some(false));let result=result.unwrap();
  assert_eq!(parser.last_turn_work(),row["work"].as_u64().unwrap());assert_eq!(matches!(result,Err(JsonError::InvalidUtf8)),row["invalidUtf8"].as_bool().unwrap());assert_eq!(bytes.as_ptr(),pointer);assert_eq!(parser.normal_step_progress().copied_bytes,fixture["copyBytes"].as_u64().unwrap()as usize);assert_eq!(parser.normal_step_progress().retained_capacity_bytes,0);assert_eq!(parser.normal_step_progress().released_bytes,0);
  let independent=serde_json::from_slice::<serde_json::Value>(&bytes);assert_eq!(independent.is_err(),row["bytes"][0]==255);
  assert!(parser.frames.is_empty());assert!(parser.pending.is_none());assert!(parser.lexeme.is_none());assert!(parser.result.is_none());
 }
}

struct QuotedSource<'a> { bytes: &'a [u8], reads: std::cell::Cell<usize>, quotes: std::cell::Cell<usize>, lookup: u64 }
impl JsonReadSource for QuotedSource<'_> {
 fn byte_len(&self)->usize { self.bytes.len() }
 fn byte_at(&self, index: usize)->Option<u8> { self.reads.set(self.reads.get() + 1); self.bytes.get(index).copied() }
 fn byte_work_demand(&self, _index: usize)->Result<u64, ValueError> { self.quotes.set(self.quotes.get() + 1); Ok(self.lookup) }
}

#[test]
#[ignore = "generic JSON grammar does not yet admit source lookup work"]
fn generic_source_demand_quotation_does_not_read_unfunded_bytes() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️read-work.json")).unwrap();
 let lookahead = fixture["lookahead"].as_str().unwrap();
 assert!(serde_json::from_str::<serde_json::Value>(lookahead).is_ok());
 let source = QuotedSource { bytes: lookahead.as_bytes(), reads: std::cell::Cell::new(0), quotes: std::cell::Cell::new(0), lookup: fixture["lookupWork"].as_u64().unwrap() };
 let mut parser = JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);
 parser.validated_position = source.byte_len();
 parser.normal_step_demands(&source).unwrap();
 assert_eq!(source.reads.get(), 0, "demand quotation must not fetch source bytes");
}

#[test]
#[ignore = "generic JSON grammar does not yet admit source lookup work"]
fn generic_source_tiny_work_grant_does_not_read_unfunded_bytes() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️read-work.json")).unwrap();
 let text = format!("\"{}\"", fixture["stringByte"].as_str().unwrap().repeat(fixture["repeat"].as_u64().unwrap() as usize));
 assert!(serde_json::from_str::<serde_json::Value>(&text).is_ok());
 let source = QuotedSource { bytes: text.as_bytes(), reads: std::cell::Cell::new(0), quotes: std::cell::Cell::new(0), lookup: fixture["lookupWork"].as_u64().unwrap() };
 let mut parser = JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);
 let mut accept = |_| true; let mut control = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new_retained(&mut accept);
 let grant = RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() };
 let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
 let mut result = None;
 effects.run(grant, fixture["workGrant"].as_u64().unwrap(), |effect| {
  result = Some(parser.step_source(&source, 1, &mut control, effect, false));
  semio_framework_value::RetainedWorkPoll::<(), ValueError>::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
 });
 assert_ne!(effects.take_admitted(), Some(false)); result.unwrap().unwrap();
 assert_eq!(source.reads.get(), 0, "a smaller grant than a single lookup must not touch the source");
}

#[path = "../👁️lookahead/🦀️.rs"]
mod paid_lookahead;
