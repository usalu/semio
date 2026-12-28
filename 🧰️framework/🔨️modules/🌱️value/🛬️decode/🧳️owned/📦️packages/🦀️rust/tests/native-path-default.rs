//! 🧪️ Authored finite path defaults use the paid native field frontier.
pub use semio_framework_value_native_owned::*;
pub use semio_framework_value_native_owned::owned::*;
pub use semio_framework_value_native_owned::retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,RetainedCloneSource,retained_clone_grant_admits};
pub use semio_framework_value_retirement::retirement::RetireOwned;
pub use semio_framework_value_derive::{RetireOwned,NativeReceive};
#[path="../../../../../🧪️testing/📥️admission/receiver-driver.rs"]mod driver;

const fn one()->f64{1.0}
const fn vector()->[f64;4]{[1.0;4]}
#[derive(Debug,PartialEq,serde::Deserialize,crate::RetireOwned,crate::NativeReceive)]
#[value(crate="crate",native_owned="crate")]
struct Defaults{
 #[serde(default="one")]#[value(default="one")]factor:f64,
 #[serde(default="vector")]#[value(default="vector")]vector:[f64;4],
}
fn source(value:&serde_json::Value)->DslValue{match value{
 serde_json::Value::Object(fields)=>DslValue::object(fields.iter().map(|(key,value)|(key.clone(),source(value)))),
 serde_json::Value::Array(values)=>DslValue::Array(values.iter().map(source).collect()),
 serde_json::Value::Number(value)=>DslValue::float(value.as_f64().unwrap()),
 _=>panic!("fixture contains an unsupported value"),
}}
#[test]fn authored_defaults_match_serde_for_missing_present_and_overridden_fields(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("native-path-default.json")).unwrap();
 for case in corpus["cases"].as_array().unwrap(){
  let expected:Defaults=serde_json::from_value(case["input"].clone()).unwrap();
  let declared:Defaults=serde_json::from_value(case["expected"].clone()).unwrap();
  assert_eq!(expected,declared);
  for cut in (0..12).map(Some).chain([None]){
   let mut bank=driver::bank();let original=driver::admit(&mut bank,source(&case["input"]));
   let mut receiver=<Defaults as NativeReceive<DslValue>>::receiver();
   let actual=driver::receive_cut(&mut receiver,original.borrow(),&mut bank,512,cut).unwrap();
   if cut.is_none(){let actual=actual.expect("complete receive");assert_eq!(actual,expected);driver::retire(actual,&mut bank);}else{assert!(actual.is_none());}
   driver::close(&mut receiver,&mut bank,512);assert!(receiver.terminal_is_empty());driver::close_source(original,&mut bank);
  }
 }
}
