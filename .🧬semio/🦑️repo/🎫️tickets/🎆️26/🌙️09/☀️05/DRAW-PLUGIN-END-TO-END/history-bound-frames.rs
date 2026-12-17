/// 🔐️ Holds one immutable SPR source through verification, frame traversal and close.
pub struct BoundHistoryFrames<'a>{source:&'a[u8],frames:RetainedHistorySourceFrames}
impl<'a>BoundHistoryFrames<'a>{
 /// 🌱️ Binds one exact original byte range before committed-span verification.
 pub fn admit(source:&'a[u8],range:(usize,usize),limits:HistoryReadLimits,control:&NativeDecodeControl<'_>,grant:RetainedCloneGrant)->Result<Option<Self>,ValueError>{Ok(RetainedHistorySourceFrames::admit(source,range,limits,control,grant)?.map(|frames|Self{source,frames}))}
 pub fn demands(&self,control:&dyn NativeDecodeCloseControl,body:usize)->Result<RetirementDemand,ValueError>{self.frames.demands(self.source,control,body)}
 pub fn step(&mut self,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant)->Result<RetainedHistorySourceFramesStep,ValueError>{self.frames.step(self.source,control,grant)}
 pub fn take_frame_into(&mut self,control:&NativeDecodeControl<'_>,destination:&mut Option<RetainedHistorySourceFrame>,grant:RetainedCloneGrant)->Result<bool,ValueError>{self.frames.take_frame_into(self.source,control,destination,grant)}
 pub fn take_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.frames.take_receipt()}
 pub fn frame_is_receivable(&self)->bool{self.frames.frame_is_receivable()}
 pub fn is_ready(&self)->bool{self.frames.is_ready()}
 pub fn verified(&self)->bool{self.frames.verified()}
 pub fn cancel(&mut self){self.frames.cancel()}
 pub fn close_step(&mut self,control:&dyn NativeDecodeCloseControl,grant:RetainedCloneGrant)->Result<RetainedHistorySourceFramesStep,ValueError>{self.frames.close_step(self.source,control,grant)}
 pub fn terminal_is_empty(&self)->bool{self.frames.terminal_is_empty()}
}
