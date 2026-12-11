use std::sync::{Arc,atomic::{AtomicU64,AtomicBool,Ordering}};
use std::time::Duration;
extern crate self as directory;
extern crate self as semio_framework_job;
extern crate self as semio_plugin_host;
extern crate self as semio_plugin_guest_contract;
extern crate self as serde_json;

pub mod os_store { pub mod serialization {
    #[derive(Debug,PartialEq,Eq)]
    pub enum ArtifactOriginalQueryResult { Missing, Available([u8;32]) }
} }
#[derive(Debug)]
enum AuthorityError { Catalog(String), Cancelled, Codec{stage:ArtifactValidationStage,message:String}, ResourceLimit(&'static str) }
#[derive(Debug)]
enum ArtifactValidationStage { Output }
fn catalog(text:&str)->AuthorityError { AuthorityError::Catalog(text.into()) }
fn bounded_message(value:impl std::fmt::Debug)->String { format!("{value:?}") }
#[derive(Clone,Default)]
pub struct GuestCallCancellation(Arc<AtomicBool>);
impl GuestCallCancellation { fn is_cancelled(&self)->bool { self.0.load(Ordering::Acquire) } }
struct GuestCallRelease(GuestCallCancellation);
impl Drop for GuestCallRelease { fn drop(&mut self){ self.0.0.store(true,Ordering::Release); } }
struct AuthorityProgress { stage:AuthorityProgressStage,completed_units:u64,total_units:u64 }
enum AuthorityProgressStage { GuestCodecExecuting }
struct OperationContext<'a> { serial:u64, ticks:&'a AtomicU64 }
impl OperationContext<'_> {
    fn checkpoint(&self)->Result<(),AuthorityError> { Ok(()) }
    fn check_wait(&self)->Result<(),AuthorityError> { Ok(()) }
    fn serial(&self)->u64 { self.serial }
    fn report(&self,p:AuthorityProgress)->Result<(),AuthorityError>{ self.ticks.fetch_max(p.completed_units,Ordering::Relaxed);Ok(()) }
}
struct Budget{fuel:u64}
const GUEST_CODEC_BUDGET:Budget=Budget{fuel:10};
const GUEST_CALL_CANCELLATION_POLL:Duration=Duration::from_millis(50);
const LAYOUT_QUERY_KIND:&str="layout.original-query";
type RuntimeActorId=u64;
type OriginalTurnFailure=String;
struct StepContext<'a>(std::marker::PhantomData<&'a ()>);
pub trait OriginalHostLease:Send {}
fn default_now_us()->Option<u64>{Some(1)}
struct CompiledHandle;
struct GuestRuntimes;
struct GuestRelayQueryRecoveryPermit;
#[derive(Clone,Copy)] struct GuestRelayOperationCaps;
struct GuestRelayOperationRequest;
struct Driver { progress:Option<Arc<AtomicU64>>, _cancelled:Box<dyn Fn()->bool+Send+Sync> }
impl GuestRelayOperationCaps {
    fn issue(self,_:GuestRelayOperationRequest,_:fn()->Option<u64>,cancelled:Box<dyn Fn()->bool+Send+Sync>)->Result<Driver,String>{Ok(Driver{progress:None,_cancelled:cancelled})}
}
impl Driver { fn set_progress_observer(&mut self,progress:Arc<AtomicU64>){self.progress=Some(progress);} }
fn query_request(_:GuestRelayOperationCaps,_:&OperationContext<'_>)->Result<GuestRelayOperationRequest,AuthorityError>{Ok(GuestRelayOperationRequest)}
#[derive(Debug)]
enum PluginHostError {
    Plugin(String),NativeIo(String),WithCleanupFailure{primary:Box<PluginHostError>,cleanup:Box<PluginHostError>}
}
#[derive(Debug)] enum TurnFault { Host(PluginHostError),Trapped(String) }
#[derive(PartialEq,Eq)] enum GuestRelayOperationStatus { Complete, Pending, Failed }
struct ArtifactPair{pack:Vec<u8>,spr:Vec<u8>}
enum OwnedOriginalQueryResult { Absent, Missing, Available{blake3:[u8;32]} }
trait Decoded:Sized {fn decode(bytes:&[u8])->Result<Self,String>;}
impl Decoded for OwnedOriginalQueryResult {
    fn decode(bytes:&[u8])->Result<Self,String>{
        if bytes==b"fixture-address"{Ok(Self::Available{blake3:[0x53;32]})}else{Err("bad output".into())}
    }
}
fn from_slice<T:Decoded>(bytes:&[u8])->Result<T,String>{T::decode(bytes)}
static CLOSED:AtomicBool=AtomicBool::new(false);
static PROVIDER_LEN:AtomicU64=AtomicU64::new(0);
type Acquirer = dyn for<'a> FnMut(&mut StepContext<'a>)->Result<Option<Box<dyn OriginalHostLease>>,OriginalTurnFailure>+Send;
struct GuestRelayOwnedQueryCall { driver:Driver, closed:bool }
impl GuestRelayOwnedQueryCall {
    fn new(driver:Driver,_:RuntimeActorId)->Self{Self{driver,closed:false}}
    async fn run(&mut self,_:&Arc<GuestRuntimes>,_:&CompiledHandle,kind:&'static str,input:GuestRelayBytes<'_>,acquire:&mut Acquirer)->Result<Vec<u8>,PluginHostError>{
        assert_eq!(kind,LAYOUT_QUERY_KIND);
        let mut cx=StepContext(std::marker::PhantomData);
        assert!(acquire(&mut cx).unwrap().is_some());
        tokio::task::yield_now().await;
        assert_eq!(&input.tail(0).unwrap()[..4],b"SQO1");
        let mut offset=0;
        while offset < input.len() { offset+=input.tail(offset).unwrap().len(); }
        assert_eq!(offset,input.len());
        self.driver.progress.as_ref().unwrap().store(1,Ordering::Relaxed);
        tokio::time::sleep(Duration::from_millis(32)).await;
        PROVIDER_LEN.store(offset as u64,Ordering::SeqCst);
        Ok(b"fixture-address".to_vec())
    }
    fn terminal_is_empty(&self)->bool { self.closed }
    async fn retire_refusal(&mut self)->Result<Option<PluginHostError>,PluginHostError>{Ok(None)}
    async fn close(&mut self,_:&Arc<GuestRuntimes>,_:&CompiledHandle)->GuestRelayOperationStatus {
        CLOSED.store(true,Ordering::SeqCst);
        self.closed=true;
        GuestRelayOperationStatus::Complete
    }
}
impl GuestRelayQueryRecoveryPermit {
    fn park(self,_:GuestRelayOwnedQueryCall,_:Arc<GuestRuntimes>,_:Arc<CompiledHandle>){ panic!("successful test was parked"); }
}
struct TestLease;
impl OriginalHostLease for TestLease{}
fn main(){
    let rt=tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    rt.block_on(async{
        for (name,size,serial,valid) in [("small",25,1,true),("64 MiB",64*1024*1024,1,true),("foreign serial",25,2,false)]{
            CLOSED.store(false,Ordering::SeqCst);
            PROVIDER_LEN.store(0,Ordering::SeqCst);
            let acquired=Arc::new(AtomicU64::new(0));
            let observed=Arc::clone(&acquired);
            let ticks=AtomicU64::new(0);
            let context=OperationContext{serial,ticks:&ticks};
            let frame=query_frame(ArtifactPair{pack:vec![0x21;size-1],spr:vec![0x51;1]},"doc","link").unwrap();
            let prepared=PreparedOriginalQuery{runtime:Arc::new(GuestRuntimes),compiled:Arc::new(CompiledHandle),frame,actor:1,serial:1,caps:GuestRelayOperationCaps,permit:GuestRelayQueryRecoveryPermit};
            let result=prepared.run(&context,move |_|{observed.fetch_add(1,Ordering::Relaxed);Ok(Some(Box::new(TestLease)))}).await;
            if valid {
                assert_eq!(result.unwrap(),Some(os_store::serialization::ArtifactOriginalQueryResult::Available([0x53;32])));
                assert_eq!(acquired.load(Ordering::Relaxed),1);
                assert!(CLOSED.load(Ordering::SeqCst));
                assert_eq!(PROVIDER_LEN.load(Ordering::SeqCst),size as u64+27);
                assert!(ticks.load(Ordering::Relaxed)>0);
            }else{
                assert!(matches!(result,Err(AuthorityError::Catalog(_))));
                assert_eq!(acquired.load(Ordering::Relaxed),0);
                assert!(!CLOSED.load(Ordering::SeqCst));
            }
            println!("{name}: actual async dispatch matched ownership, borrow and completion");
        }
    });
}
