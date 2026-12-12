use super::*;
use semio_framework_value::{DslValue,retirement::RetireOwned};
use semio_framework_value_native_owned::native_decoding::NativeReceiver;
#[path="../../../../🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]
mod driver;

fn receive<T:NativeReceive<dyn NativeValueSource>+RetireOwned>(row:&serde_json::Value,observe:impl Fn(&T)->serde_json::Value){
 let mut bank=driver::bank();
 let source=driver::admit(&mut bank,DslValue::from(&row["input"]));
 let mut receiver=T::receiver();
 let original=source.borrow().project(0,|value|value.as_source());
 let result=driver::receive_cut(&mut receiver,original,&mut bank,4096,None);
 let accepted=row["accepted"].as_bool().unwrap();
 assert_eq!(result.is_ok(),accepted,"{}",row["name"]);
 if accepted{let output=result.unwrap().expect("accepted identity must publish");assert_eq!(observe(&output),row["expected"]);driver::retire(output,&mut bank)}
 driver::close::<dyn NativeValueSource,T,_>(&mut receiver,&mut bank,4096);
 assert!(receiver.terminal_is_empty());
 assert_eq!(serde_json::Value::from(source.borrow().get()),row["input"]);
 drop(receiver);
 driver::close_source(source,&mut bank);
}
#[test]fn schema_and_payload_hash_receive_actual_erased_original_sources(){let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for row in fixture["cases"].as_array().unwrap(){if row["kind"]=="schema"{receive::<SchemaId>(row,|value|serde_json::json!(value.0))}else{receive::<PayloadHash>(row,|value|serde_json::json!(value.0))}}}
#[test]fn schema_identity_adopts_the_completed_native_text_owner(){let text=String::from("schema:original");let pointer=text.as_ptr();let owner=<SchemaId as NativeReceiveMap<String>>::from_native(text);assert_eq!(owner.0.as_ptr(),pointer);driver::retire(owner,&mut driver::bank());}
