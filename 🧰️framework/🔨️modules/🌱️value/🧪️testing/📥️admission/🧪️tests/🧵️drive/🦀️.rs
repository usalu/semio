//! 🧵️ Lent construction loans stay installed while a scoped future is driven across its awaits.
use semio_framework_value_testing_admission::{drive,lend_pair,Authorities,NativeDecodeControl};
use semio_framework_value_native_encoding::native_encoding::NativeEncodeControl;
use std::{future::Future,pin::Pin,task::{Context,Poll}};

struct YieldOnce(bool);
impl Future for YieldOnce{type Output=();fn poll(mut self:Pin<&mut Self>,cx:&mut Context<'_>)->Poll<()>{if self.0{Poll::Ready(())}else{self.0=true;cx.waker().wake_by_ref();Poll::Pending}}}

#[test]
fn the_construction_loan_is_installed_before_and_after_every_await_of_the_driven_future(){
 let mut callback=|_|true;let mut control=NativeDecodeControl::new(1024,&mut callback);
 assert!(control.construction_submitted().is_err(),"an unlent control has no original recipient");
 let seen=Authorities::new().lend(&mut control,Default::default(),|control|Ok(drive(async{let before=control.construction_submitted().is_ok();YieldOnce(false).await;let after=control.construction_submitted().is_ok();(before,after)}))).unwrap();
 assert_eq!(seen,(true,true));
 assert!(control.construction_submitted().is_err(),"the loan ends with the lend scope");
}

#[test]
fn drive_returns_the_output_of_a_future_that_wakes_itself_repeatedly(){
 let output=drive(async{for _ in 0..5{YieldOnce(false).await}7});
 assert_eq!(output,7);
}

#[test]
fn both_directions_of_one_run_share_one_lifetime_and_keep_their_loans_across_awaits(){
 let mut decode_callback=|_|true;let mut encode_callback=|_|true;
 let mut decode=NativeDecodeControl::new(1024,&mut decode_callback);let mut encode=NativeEncodeControl::new(1024,&mut encode_callback);
 assert!(decode.construction_submitted().is_err()&&encode.construction_submitted().is_err());
 let seen=lend_pair(&mut decode,&mut encode,Default::default(),|decode,encode|Ok(drive(async{YieldOnce(false).await;(decode.construction_submitted().is_ok(),encode.construction_submitted().is_ok())}))).unwrap();
 assert_eq!(seen,(true,true));
 assert!(decode.construction_submitted().is_err()&&encode.construction_submitted().is_err());
}
