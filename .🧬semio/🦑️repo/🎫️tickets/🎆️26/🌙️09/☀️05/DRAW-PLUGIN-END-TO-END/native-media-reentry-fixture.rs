use semio_framework::kernel::{Effect,Event,CommandIngressStatus,OriginalMediaWireAck,OriginalMediaWireControl,OriginalMediaWireLoan,OriginalMediaWirePhase,OriginalMediaWireResult,RequestId,RequestOutcome,ORIGINAL_MEDIA_COMMAND_KIND};
use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
pub use native_original_media::{NativeOriginalMediaEffectOwner,NativeOriginalMediaRequest};
struct ExchangeOutcome{frames:Vec<()>,effects:Vec<Effect>,command_ingress:CommandIngressStatus}
#[derive(Clone)]struct KernelClient{loan:OriginalMediaWireLoan,completed:Arc<AtomicUsize>,cancel_blob:bool}
impl KernelClient{
 async fn exchange_original_media(&self,_instance:u32,event:Event)->Result<ExchangeOutcome,String>{
  let (phase,index,effects,result)=match event{
   Event::OriginalMediaControl(control)=>match control.control{
    OriginalMediaWireControl::Begin{..}=>(OriginalMediaWirePhase::Begin,None,vec![],OriginalMediaWireResult::Accepted),
    OriginalMediaWireControl::Complete=>{let mut page=Vec::new();page.extend_from_slice(b"SPB1");page.extend_from_slice(&0u32.to_be_bytes());page.extend_from_slice(&1u32.to_be_bytes());page.extend_from_slice(&3u64.to_be_bytes());page.extend_from_slice(&3u32.to_be_bytes());page.extend_from_slice(&[0;32]);page.extend_from_slice(b"abc");(OriginalMediaWirePhase::Complete,None,vec![Effect::BlobWrite{req:RequestId(23),media_type:semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},bytes:page}],OriginalMediaWireResult::Pending)},
    OriginalMediaWireControl::Cancel=>{let effects=if self.cancel_blob{vec![Effect::BlobWrite{req:RequestId(24),media_type:semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},bytes:vec![0;56]}]}else{vec![]};(OriginalMediaWirePhase::Cancel,None,effects,OriginalMediaWireResult::Accepted)},
   },
   Event::CommandIngressPage{cursor,..}=>(OriginalMediaWirePhase::Page,Some(cursor.page_index),vec![],OriginalMediaWireResult::Accepted),
   _=>return Err("unexpected original-media event".into()),
  };
  Ok(ExchangeOutcome{frames:vec![],effects,command_ingress:CommandIngressStatus::OriginalMediaAck(OriginalMediaWireAck{loan:self.loan.clone(),owner:31,seq:31,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:3,phase,page_index:index,result})})
 }
 async fn exchange_events(&self,_instance:u32,events:Vec<Event>)->Result<ExchangeOutcome,String>{
  match events.as_slice(){[Event::Completed{req,result:RequestOutcome::Ok(bytes)}] if req.0==23 && String::from_utf8_lossy(bytes).contains(env!("SCOPED_PAGE_ORACLE"))=>{},_=>return Err("wrong completion".into())};self.completed.fetch_add(1,Ordering::SeqCst);
  Ok(ExchangeOutcome{frames:vec![],effects:vec![],command_ingress:CommandIngressStatus::OriginalMediaAck(OriginalMediaWireAck{loan:self.loan.clone(),owner:31,seq:31,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:3,phase:OriginalMediaWirePhase::Complete,page_index:None,result:OriginalMediaWireResult::Accepted})})
 }
}
enum ProgramBridgeBackend{Wasm{client:KernelClient}}
struct ProgramBridgeEntry{backend:ProgramBridgeBackend}
mod semio_renderer_wgpu_kernel_protocol{pub fn next_seq()->Result<u64,String>{Ok(31)}}
mod wasm_program_exchange{pub async fn observe_ephemeral(_:u32,_:&[()]){}}
mod native_blob_worker{pub use crate::folder_handler::handle;}
mod semio_renderer_wgpu_host_base{pub fn renderer_worker_pool()->semio_framework_async::WorkerPool{static POOL:std::sync::OnceLock<semio_framework_async::WorkerPool>=std::sync::OnceLock::new();POOL.get_or_init(||semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1))).clone()}}
