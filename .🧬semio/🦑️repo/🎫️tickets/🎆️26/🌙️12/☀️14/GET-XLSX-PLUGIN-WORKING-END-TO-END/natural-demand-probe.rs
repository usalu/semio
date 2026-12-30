extern crate self as semio_framework_job;
use std::marker::PhantomData;
#[derive(Debug)] struct Error;
#[derive(Debug)] struct Failure;
impl From<Error> for Failure { fn from(_:Error)->Self{Self} }
#[derive(Debug)] enum NaturalFileDecodeFailure { Original(Failure) }
#[derive(Debug,PartialEq)] enum NaturalFileDecodeStep<T> { Yield, Complete(T) }
struct StepContext<'a> { hard:usize, whole:usize, current:usize, cancelled:bool, _p:PhantomData<&'a ()> }
impl StepContext<'_> { fn is_cancelled(&self)->bool{self.cancelled} fn should_yield(&self)->bool{false} fn admit_supply(&self,d:usize)->Result<(),Error>{if d<=self.hard{Ok(())}else{Err(Error)}} fn admit_work_step(&self,d:usize)->Result<bool,Error>{if d>self.whole{Err(Error)}else{Ok(d<=self.current)}} }
trait NaturalFileDecodeCursor<T> { fn next_work_demand(&self)->Result<Option<usize>,Error>; fn advance(&mut self,cx:&mut StepContext<'_>)->Result<NaturalFileDecodeStep<T>,NaturalFileDecodeFailure>; }
#[path="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/work-demand.rs"] mod work_demand;
struct Decoder{demand:Option<usize>,count:usize}
impl NaturalFileDecodeCursor<u32> for Decoder {fn next_work_demand(&self)->Result<Option<usize>,Error>{Ok(self.demand)} fn advance(&mut self,_:&mut StepContext<'_>)->Result<NaturalFileDecodeStep<u32>,NaturalFileDecodeFailure>{self.count+=1;Ok(NaturalFileDecodeStep::Complete(7))}}
#[test] fn narrow_turn_yields_then_full_turn_runs() {let mut d=Decoder{demand:Some(1024),count:0};let mut cx=StepContext{hard:4096,whole:2048,current:512,cancelled:false,_p:PhantomData}; assert_eq!(work_demand::advance_demanded(&mut d,&mut cx).unwrap(),NaturalFileDecodeStep::Yield);assert_eq!(d.count,0);cx.current=2048;assert_eq!(work_demand::advance_demanded(&mut d,&mut cx).unwrap(),NaturalFileDecodeStep::Complete(7));assert_eq!(d.count,1);}
#[test] fn impossible_provider_and_cancel_never_enter() {let mut d=Decoder{demand:Some(4097),count:0};let mut cx=StepContext{hard:4096,whole:2048,current:2048,cancelled:false,_p:PhantomData};assert!(work_demand::advance_demanded(&mut d,&mut cx).is_err());assert_eq!(d.count,0);d.demand=Some(1024);cx.cancelled=true;assert_eq!(work_demand::advance_demanded(&mut d,&mut cx).unwrap(),NaturalFileDecodeStep::Yield);assert_eq!(d.count,0);}
#[test] fn impossible_untouched_provider_turn_does_not_idle() { let mut d=Decoder{demand:Some(2049),count:0};let mut cx=StepContext{hard:4096,whole:2048,current:512,cancelled:false,_p:PhantomData}; assert!(work_demand::advance_demanded(&mut d,&mut cx).is_err());assert_eq!(d.count,0); }
#[test] fn legacy_cursor_without_demand_still_runs() { let mut d=Decoder{demand:None,count:0};let mut cx=StepContext{hard:0,whole:0,current:0,cancelled:false,_p:PhantomData}; assert_eq!(work_demand::advance_demanded(&mut d,&mut cx).unwrap(),NaturalFileDecodeStep::Complete(7));assert_eq!(d.count,1); }
