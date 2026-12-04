//! 🧪️ Fallible native mapping preserves its finite Source and retires every owner after success or refusal.
use super::*;
use semio_framework_value_native_owned::{DslValue,native_decoding::{NativeDecodeControl,NativeReceiver}};
use semio_framework_value_testing_admission::{EffectBank,Wallet};
#[path="../../../../🧪️testing/📥️admission/receiver-driver.rs"]
mod driver;
const BODY:usize=4096;
#[derive(semio_framework_value_derive::RetireOwned)]
#[value(crate="semio_framework_value_native_owned")]
struct Checked(usize);
impl NativeReceiveTryMap<String> for Checked{
 fn try_from_native(value:&String,control:&mut NativeDecodeControl<'_>)->Result<Self,ValueError>{control.checkpoint()?;if value.contains('X'){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"refused"))}Ok(Self(value.len()))}
}
fn run(text:String){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🔄️map/🧪️tests/🎟️work/📐️.json")).unwrap();
 let mut bank=EffectBank::new(Wallet::from_profile(&fixture));
 let source=driver::admit(&mut bank,DslValue::String(text.clone()));
 let mut receiver=NativeTryMappedReceiver::<DslValue,String,Checked>::new();
 let received=driver::receive_cut(&mut receiver,source.borrow(),&mut bank,BODY,None);
 if text.contains('X'){assert!(received.is_err());assert!(!receiver.output_ready());}
 else{let output=received.unwrap().expect("valid mapping publishes its output");assert_eq!(output.0,text.len());driver::retire(output,&mut bank);}
 driver::close(&mut receiver,&mut bank,BODY);
 assert!(receiver.terminal_is_empty());drop(receiver);
 driver::close_source(source,&mut bank);
}
#[test]fn nested_receive_quote_includes_the_forwarded_depth(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🔄️map/🧪️tests/🎟️work/📐️.json")).unwrap();
 let mut bank=EffectBank::new(Wallet::from_profile(&fixture));
 let source=driver::admit(&mut bank,DslValue::String("quoted".into()));
 let receiver=NativeTryMappedReceiver::<DslValue,String,Checked>::new();
 let input=source.borrow();
 let child=receiver.inner.demands(input,BODY,u64::MAX).unwrap();
 let parent=receiver.demands(input,BODY,u64::MAX).unwrap();
 assert_eq!(parent,RetirementDemand{depth:child.depth+1,..child});
 assert!(receiver.terminal_is_empty());drop(receiver);
 driver::close_source(source,&mut bank);
}
#[test]fn fallible_mapping_admits_valid_text(){run("λ🙂".repeat(2049))}
#[test]fn fallible_mapping_refuses_marked_text_with_funded_cleanup(){run("λ🙂X".repeat(3))}
