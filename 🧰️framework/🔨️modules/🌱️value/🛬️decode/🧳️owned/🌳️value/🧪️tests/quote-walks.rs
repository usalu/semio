//! 🧮️ One funded receiving turn quotes a nested chain a bounded number of times: quoting stays linear in depth.
pub use semio_framework_value_native_owned::*;
pub use semio_framework_value_native_owned::retirement::RetireOwned;
pub use semio_framework_value_derive::{RetireOwned,NativeReceive};
use semio_framework_value_native_owned::owned::tree::{NativeReceiveSlot,NativeValueSource,take_slot_quotes};
use semio_framework_value_native_owned::native_decoding::{NativeReceivingFailure,OriginalReceivingPrimary};
#[allow(dead_code)]#[path="../../../../🧪️testing/📥️admission/receiver-driver.rs"]mod driver;
const BODY:usize=4096;
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level1{name:String}
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level2{inner:Level1}
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level3{inner:Level2}
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level4{inner:Level3}
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level5{inner:Level4}
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level6{inner:Level5}
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level7{inner:Level6}
#[derive(RetireOwned,NativeReceive,serde::Serialize)]#[value(crate="crate")]struct Level8{inner:Level7}
fn dsl(value:&serde_json::Value)->DslValue{match value{serde_json::Value::String(text)=>DslValue::String(text.clone()),serde_json::Value::Object(fields)=>DslValue::Object(fields.iter().map(|(key,value)|(key.clone(),dsl(value))).collect()),other=>panic!("unsupported fixture value {other}")}}
/// 🛬️ Receives one case with every turn first denied on each demanded axis, and returns its funded turns and computed slot quotes.
fn walk<T>(value:&serde_json::Value)->(u64,u64) where T:NativeReceive<DslValue>+serde::Serialize+RetireOwned{
 let mut bank=driver::bank();let source=driver::admit(&mut bank,dsl(value));let mut receiver=T::receiver();let mut trace=driver::Trace::default();take_slot_quotes();
 let output:T=driver::receive_traced(&mut receiver,source.borrow(),&mut bank,BODY,None,None,&mut trace).unwrap().expect("receiver publishes");
 let quotes=take_slot_quotes();assert_eq!(&serde_json::to_value(&output).unwrap(),value);
 driver::retire(output,&mut bank);driver::close(&mut receiver,&mut bank,BODY);assert!(receiver.terminal_is_empty());drop(receiver);driver::close_source(source,&mut bank);
 (trace.shapes.len()as u64,quotes)
}
#[test]fn quotes_per_funded_turn_grow_linearly_with_depth(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️quote-walks.json")).unwrap();
 let(each,base)=(law["quotesPerTurnPerLevel"].as_u64().unwrap(),law["quotesPerTurnBase"].as_u64().unwrap());let mut over=Vec::new();
 for case in law["cases"].as_array().unwrap(){
  let levels=case["levels"].as_u64().unwrap();let value=&case["value"];
  let(turns,quotes)=match levels{2=>walk::<Level2>(value),4=>walk::<Level4>(value),8=>walk::<Level8>(value),_=>panic!("unsupported depth")};
  println!("[quote-walks] levels={levels} turns={turns} quotes={quotes}");
  if quotes>(each*levels+base)*turns{over.push((levels,turns,quotes))}
 }
 assert!(over.is_empty(),"quoting grows faster than depth (levels, turns, quotes): {over:?}");
}
#[test]fn report_receiving_value_sizes(){
 for(name,bytes)in[("ValueError",std::mem::size_of::<ValueError>()),("OriginalReceivingPrimary",std::mem::size_of::<OriginalReceivingPrimary>()),("NativeReceivingFailure",std::mem::size_of::<NativeReceivingFailure>()),("NativeReceiveSlot<String>",std::mem::size_of::<NativeReceiveSlot<dyn NativeValueSource,String>>())]{println!("[sizes] {name}={bytes}")}
}
