//! 🔗️ Original raster custody survives funded PNG and data URI preparation.
use super::{PngEncodeWork,PngUriWork};
use crate::retirement::RasterLease;
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};
use std::mem::ManuallyDrop;

fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn continuing(poll:OriginalRetirementPoll)->OriginalRetirementPoll{match poll{RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work}),pending=>pending}}
/// 📦️ Complete ASCII URI backing remains an independently retired original owner.
#[derive(semio_framework_value::RetireOwned)]
pub struct PngDataUri{bytes:Vec<u8>}
impl PngDataUri{pub fn bytes(&self)->&[u8]{&self.bytes}}

/// 🖼️ The original lease stays inside the PNG worker until both phases have been closed.
pub struct RasterUriWork{png:Option<PngEncodeWork<RasterLease>>,uri:Option<PngUriWork>,pending:ManuallyDrop<Option<Vec<u8>>>,pending_close:RetainedCloneClose,maximum_uri_bytes:usize,closing:bool,failed:bool}
impl RasterUriWork{
 pub fn new(source:RasterLease,maximum_png_bytes:usize,maximum_uri_bytes:usize)->Result<Self,(ValueError,RasterLease)>{let png=PngEncodeWork::new(source,maximum_png_bytes)?;Ok(Self{png:Some(png),uri:None,pending:ManuallyDrop::new(None),pending_close:Default::default(),maximum_uri_bytes,closing:false,failed:false})}
 pub fn source(&self)->&crate::RasterImage{self.png.as_ref().expect("raster URI source remains owned").source()}
 pub fn output_ready(&self)->bool{!self.closing&&!self.failed&&self.uri.as_ref().is_some_and(PngUriWork::output_ready)}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.closing||self.failed{return Err(fault("png.raster-uri-inactive"))}if let Some(uri)=&self.uri{return uri.demands(body)}let png=self.png.as_ref().ok_or_else(||fault("png.raster-uri-source-missing"))?;if png.output_ready(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Vec<u8>>(),depth:1,..Default::default()})}else{png.demands(body)}}
 pub fn advance(&mut self,body:usize,grant:RetainedCloneGrant)->RetainedWorkOutcome{
  if self.closing||self.failed{return RetainedWorkOutcome{result:Err(fault("png.raster-uri-inactive")),work:0}}
  if let Some(uri)=&mut self.uri{return uri.advance(body,grant)}
  let Some(png)=&mut self.png else{return RetainedWorkOutcome{result:Err(fault("png.raster-uri-source-missing")),work:0}};
  if !png.output_ready(){return png.advance(body,grant)}
  let moved=png.take_output(grant);let work=moved.work;match moved.result{
   Ok(None)=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},
   Err(error)=>{self.failed=true;RetainedWorkOutcome{result:Err(error),work}},
   Ok(Some((bytes,progress)))=>match PngUriWork::new(bytes,self.maximum_uri_bytes){Ok(uri)=>{self.uri=Some(uri);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work}},Err((error,bytes))=>{*self.pending=Some(bytes);self.failed=true;RetainedWorkOutcome{result:Err(error.with_retained_progress(progress)),work}}}
  }
 }
 pub fn take_output(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(PngDataUri,RetainedCloneProgress)>>{if !self.output_ready(){return RetainedWorkOutcome{result:Err(fault("png.raster-uri-output-unavailable")),work:0}}let moved=self.uri.as_mut().unwrap().take_output(grant);RetainedWorkOutcome{result:moved.result.map(|output|output.map(|(bytes,progress)|(PngDataUri{bytes},progress))),work:moved.work}}
 pub fn cancel(&mut self){self.closing=true;if let Some(uri)=&mut self.uri{uri.cancel()}if let Some(png)=&mut self.png{png.cancel()}}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(uri)=&self.uri{if !uri.terminal_is_empty(){return uri.close_demands(body)}}if self.pending.is_some()||!self.pending_close.is_empty(){return self.pending_close.next_owner_demands::<Vec<u8>>(self.pending.is_some(),&None,body)}if let Some(png)=&self.png{if !png.terminal_is_empty(){return png.close_demands(body)}}Ok(RetirementDemand::default())}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if !self.closing{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault("png.raster-uri-close-intent-required").into()),work:0})}
  if let Some(uri)=&mut self.uri{if !uri.terminal_is_empty(){return continuing(uri.close_step(body,effect))}self.uri=None;}
  if !self.pending_close.is_empty(){return continuing(self.pending_close.step_granted(body,effect))}
  if self.pending.is_some(){let turn=self.pending_close.begin_granted(&mut self.pending,effect);return continuing(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work}))}
  if let Some(png)=&mut self.png{if !png.terminal_is_empty(){return continuing(png.close_step(body,effect))}self.png=None;}
  RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})
 }
 pub fn terminal_is_empty(&self)->bool{self.png.as_ref().is_none_or(PngEncodeWork::terminal_is_empty)&&self.uri.as_ref().is_none_or(PngUriWork::terminal_is_empty)&&self.pending.is_none()&&self.pending_close.is_empty()}
}
impl Drop for RasterUriWork{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"raster URI roots require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.pending)}}}}
