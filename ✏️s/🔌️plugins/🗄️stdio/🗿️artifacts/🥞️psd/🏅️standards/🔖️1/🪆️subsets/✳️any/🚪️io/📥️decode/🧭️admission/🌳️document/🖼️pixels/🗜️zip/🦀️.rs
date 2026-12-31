//! 🗜️ Retained zlib state for one PSD RGB8 layer plane.
use semio_s_artifact_stdio_psd::{PsdError,PsdSourceSpan};
use semio_s_artifact_stdio_psd_compression::PsdRetainedInflater;
use semio_framework_deflate::{checksum::adler32_update,InflateRun,InflateRunBudget,Inflater,RetainedInflateCloseStep,RetainedInflateFundedError,RETAINED_INFLATE_WINDOW_BYTES};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand};
use std::mem::size_of;

/// 🧵️ One independently funded inflater, checksum and optional predictor.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct ZipPlane { inflater:PsdRetainedInflater,start:usize,end:usize,read:usize,pending:Option<u8>,width:usize,expected:usize,written:usize,adler:u32,expected_adler:u32,prediction:bool,previous:u8,done:bool }
impl ZipPlane {
    pub(super) fn new(span:PsdSourceSpan,width:usize,height:usize,prediction:bool,source:&[u8])->Result<Self,PsdError> {
        if width==0||height==0 { return Err(PsdError::Malformed("empty ZIP channel")) }let bytes=&source[span.start..span.end];if bytes.len()<8 { return Err(PsdError::Truncated("ZIP layer channel")) }
        let cmf=bytes[2];let flags=bytes[3];if cmf&15!=8||cmf>>4>7||((u16::from(cmf)<<8)|u16::from(flags))%31!=0||flags&32!=0 { return Err(PsdError::Malformed("zlib header")) }
        let expected=width.checked_mul(height).ok_or(PsdError::Malformed("ZIP layer extent"))?;let inflater=Inflater::try_new_retained(expected,RETAINED_INFLATE_WINDOW_BYTES).map_err(|_|PsdError::Limit { what:"inflate history",requested:expected as u64,limit:RETAINED_INFLATE_WINDOW_BYTES as u64 })?;
        Ok(Self { inflater:PsdRetainedInflater(inflater),start:span.start+4,end:span.end-4,read:0,pending:None,width,expected,written:0,adler:1,expected_adler:u32::from_be_bytes(bytes[bytes.len()-4..].try_into().unwrap()),prediction,previous:0,done:false })
    }
    pub(super) fn funding_demand(&self)->Option<(RetirementDemand,u64)> { self.inflater.0.retained_history_funding_demand() }
    pub(super) fn reserve(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,RetainedInflateFundedError> { self.inflater.0.reserve_retained_history_funded(effect) }
    pub(super) fn copy_demand(&self)->usize { self.inflater.0.next_advance_copy_byte_demand()+size_of::<usize>()*4+2 }
    pub(super) fn needs_drain(&self)->bool { self.written==self.expected && !self.done }
    pub(super) fn step(&mut self,source:&[u8],actions:usize,copy_bytes:usize,work:u64,keep_going:&mut dyn FnMut()->bool)->(InflateRun,Result<Option<u8>,PsdError>) {
        let mut output=[0_u8;1];let probing=self.written==self.expected;let budget=InflateRunBudget { actions:actions.min(256),copy_bytes,copy_overhead:size_of::<usize>()*4+2,work:work/2,read_work:0 };let (run,result)=self.inflater.0.advance_run(&mut self.pending,&source[self.start+self.read..self.end],true,&mut output,budget,keep_going);self.read+=run.read;
        if result.is_err() || (probing&&run.written!=0) { return (run,Err(PsdError::Malformed("zlib layer stream"))) }
        let value=if run.written==0 { None }else { let raw=output[0];self.adler=adler32_update(self.adler,&output);let value=if self.prediction&&self.written%self.width!=0 {raw.wrapping_add(self.previous)}else{raw};self.previous=value;self.written+=1;Some(value) };
        if run.done { if self.read!=self.end-self.start||self.pending.is_some()||self.inflater.0.terminal_unused_bytes()!=Some(0)||self.written!=self.expected||self.adler!=self.expected_adler { return (run,Err(PsdError::Malformed("zlib layer stream"))) }self.done=true; }
        (run,Ok(value))
    }
    pub(super) fn terminal_empty(&self)->bool { self.inflater.0.retained_terminal_is_empty() }
    pub(super) fn close_demand(&self)->RetirementDemand { self.inflater.0.retained_retirement_demands() }
    pub(super) fn close_step(&mut self,items:usize,bytes:usize)->RetainedInflateCloseStep { self.inflater.0.close_retained_step(items,bytes) }
    pub(super) fn close_work(&self)->u64 { self.inflater.0.last_retained_close_work() }
}
