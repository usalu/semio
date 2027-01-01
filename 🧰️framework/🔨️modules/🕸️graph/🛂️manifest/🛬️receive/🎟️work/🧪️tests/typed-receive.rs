//! 🧪️ Exact native scalar receiving retains cancellation and close custody.
use super::*;
use semio_framework_value::{DslValue,Number};
#[path="../../../../../🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]mod driver;

#[test]
fn exact_values_receive_and_cancel_with_owned_closure(){
 let cases=[
  (DslValue::String("~semio.property/v1~i:9007199254740993".into()),PropertyValue::Integer("9007199254740993".into())),
  (DslValue::Number(Number::UInt(9007199254740993)),PropertyValue::Integer("9007199254740993".into())),
  (DslValue::Number(Number::Int(i64::MIN)),PropertyValue::Integer(i64::MIN.to_string())),
  (DslValue::String("~semio.property/v1~b:AAH+/w==".into()),PropertyValue::Bytes(vec![0,1,254,255])),
  (DslValue::String("~semio.property/v1~r:asset:/雪\0end".into()),PropertyValue::Ref("asset:/雪\0end".into())),
  (DslValue::String("~semio.property/v1~s:~semio.property/v1~i:2".into()),PropertyValue::String("~semio.property/v1~i:2".into())),
  (DslValue::String("ordinary".into()),PropertyValue::String("ordinary".into())),
  (DslValue::Array(vec![DslValue::String("~semio.property/v1~i:9007199254740993".into()),DslValue::String("~semio.property/v1~b:AAH+/w==".into())]),PropertyValue::Array(vec![PropertyValue::Integer("9007199254740993".into()),PropertyValue::Bytes(vec![0,1,254,255])])),
 ];
 for (value,expected) in cases{let mut cancelled=false;for cut in [None,Some(0),Some(1),Some(10),Some(30),Some(60)]{let original=DslValue::Object(vec![("property".into(),value.clone())]);let mut bank=driver::bank();let(source,_,_)=semio_framework_value::testing::admit_owned_source(original,());let result=driver::lifecycle(<PropertyBag as NativeReceive<DslValue>>::receiver(),source,&mut bank,4096,cut,|output:&PropertyBag|assert_eq!(output.get("property"),Some(&expected)));if cut.is_none(){assert_eq!(result,Ok(true))}else if matches!(result,Ok(false)|Err(_)){cancelled=true;}}assert!(cancelled);}
}

#[test]
fn malformed_typed_wire_refuses_and_closes(){
 for value in ["~semio.property/v1~i:-","~semio.property/v1~b:AB==","~semio.property/v1~s:ordinary"]{let original=DslValue::String(value.into());let mut bank=driver::bank();let(source,_,_)=semio_framework_value::testing::admit_owned_source(original,());let result=driver::lifecycle(<PropertyValue as NativeReceive<DslValue>>::receiver(),source,&mut bank,4096,None,|_:&PropertyValue|panic!("malformed wire must not publish"));assert!(result.is_err());}
}
