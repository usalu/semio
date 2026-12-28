//! 🧪️ Funded scene and node receiving agrees with the independent serde record oracle.
use super::{GltfNode,GltfScene};
use super::super::GltfJson;
use semio_framework_value::{DslValue,NativeReceive,NativeReceiver};
#[path="../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]mod driver;

#[test]fn native_scenes_and_nodes_match_serde_and_preserve_explicit_null(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("native.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  for cut in (0..10).map(Some).chain([None]){
   let mut bank=driver::bank();let source=driver::admit(&mut bank,DslValue::from(&row["input"]));
   match row["kind"].as_str().unwrap(){
    "scene"=>{let mut receiver=<GltfScene as NativeReceive<DslValue>>::receiver();let result=driver::receive_cut(&mut receiver,source.borrow(),&mut bank,4096,cut).unwrap();if cut.is_none(){let actual=result.unwrap();let mut oracle:GltfScene=serde_json::from_value(row["input"].clone()).unwrap();if row["input"].get("extras")==Some(&serde_json::Value::Null){oracle.extras=Some(GltfJson::Null)}assert_eq!(actual,oracle);driver::retire(actual,&mut bank)}else{assert!(result.is_none())}driver::close(&mut receiver,&mut bank,4096);assert!(receiver.terminal_is_empty());},
    "node"=>{let mut receiver=<GltfNode as NativeReceive<DslValue>>::receiver();let result=driver::receive_cut(&mut receiver,source.borrow(),&mut bank,4096,cut).unwrap();if cut.is_none(){let actual=result.unwrap();let mut oracle:GltfNode=serde_json::from_value(row["input"].clone()).unwrap();if row["input"].get("extras")==Some(&serde_json::Value::Null){oracle.extras=Some(GltfJson::Null)}assert_eq!(actual,oracle);driver::retire(actual,&mut bank)}else{assert!(result.is_none())}driver::close(&mut receiver,&mut bank,4096);assert!(receiver.terminal_is_empty());},
    _=>panic!("fixture kind"),
   }
   driver::close_source(source,&mut bank);
  }
 }
}

fn attribute_object(entries:&serde_json::Value)->DslValue{
 DslValue::Object(entries.as_array().unwrap().iter().map(|entry|(entry[0].as_str().unwrap().to_owned(),DslValue::Number(semio_framework_value::Number::UInt(entry[1].as_u64().unwrap())))).collect())
}
#[test]fn ordered_attributes_and_morph_targets_match_serde_and_close_failed_members(){
 use super::GltfPrimitive;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("native-attributes.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let oracle:GltfPrimitive=serde_json::from_str(row["wire"].as_str().unwrap()).unwrap();
  let source=DslValue::Object(vec![("attributes".into(),attribute_object(&row["attributes"])),("targets".into(),DslValue::Array(row["targets"].as_array().unwrap().iter().map(attribute_object).collect()))]);
  for cut in (0..12).map(Some).chain([None]){
   let mut bank=driver::bank();let original=driver::admit(&mut bank,source.clone());let mut receiver=<GltfPrimitive as NativeReceive<DslValue>>::receiver();
   let result=driver::receive_cut(&mut receiver,original.borrow(),&mut bank,4096,cut).unwrap();
   if cut.is_none(){let actual=result.unwrap();assert_eq!(actual,oracle);driver::retire(actual,&mut bank)}else{assert!(result.is_none())}
   driver::close(&mut receiver,&mut bank,4096);assert!(receiver.terminal_is_empty());driver::close_source(original,&mut bank);
  }
 }
 for wire in fixture["invalid"].as_array().unwrap(){
  let wire=wire.as_str().unwrap();assert!(serde_json::from_str::<GltfPrimitive>(wire).is_err());let json:serde_json::Value=serde_json::from_str(wire).unwrap();
  let mut bank=driver::bank();let original=driver::admit(&mut bank,DslValue::from(&json));let mut receiver=<GltfPrimitive as NativeReceive<DslValue>>::receiver();
  assert!(driver::receive_cut(&mut receiver,original.borrow(),&mut bank,4096,None).is_err());driver::close(&mut receiver,&mut bank,4096);assert!(receiver.terminal_is_empty());driver::close_source(original,&mut bank);
 }
}
