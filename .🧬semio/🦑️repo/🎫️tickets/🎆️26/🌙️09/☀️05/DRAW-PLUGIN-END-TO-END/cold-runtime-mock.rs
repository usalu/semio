extern crate self as semio_plugin_reactor_app;
pub trait PluginApp {}
extern crate self as semio_plugin_runtime_ops;
extern crate self as semio_plugin_reactor_lifecycle;
pub mod instance_lifetime {
 #[derive(Clone,Copy,PartialEq,Eq)] pub struct NativeCloseKey(pub semio_framework::kernel::ActorInstanceLifetime);
 impl NativeCloseKey { pub fn lifetime(self)->semio_framework::kernel::ActorInstanceLifetime {self.0} }
}
pub mod life_instance_registry {
 pub struct PluginRuntime<PA> { pub attachment:std::cell::RefCell<crate::attachment::ColdArchiveAttachment>, pub activation:crate::requests::ActivationLease, pub fault:std::cell::RefCell<Option<Vec<u8>>>, pub ack_failures:std::cell::Cell<usize>, pub marker:std::marker::PhantomData<PA> }
}
pub mod protocol {
 #[derive(Clone,Copy)] pub enum DocumentArchiveLoadState { Pending,Running,Ready,Fault,Cancelled }
 pub struct Status { pub state:DocumentArchiveLoadState,pub completed:u64,pub total:u64,pub fault:Vec<u8> }
}
pub mod ops_document {
 pub struct OriginalDocumentArchiveAdmission;impl OriginalDocumentArchiveAdmission {pub fn empty()->Self{Self}}
 pub fn plugin_attach_cold_archive<PA:crate::PluginApp>(runtime:&crate::life_instance_registry::PluginRuntime<PA>,lifetime:semio_framework::kernel::ActorInstanceLifetime,live:Option<semio_framework::kernel::ActorInstanceLifetime>,operation:u64,witness:&mut Option<crate::cold_authority::ColdPairLoadingLease>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{runtime.attachment.borrow_mut().attach(witness,operation,lifetime,live,&runtime.activation,&runtime.activation,cx)}
 pub async fn plugin_begin_document_archive_load<PA:crate::PluginApp>(_:&crate::life_instance_registry::PluginRuntime<PA>,_:u32,_:u64,_:&mut semio_os_kernel::DocumentArchivePack,_:&mut OriginalDocumentArchiveAdmission,_:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
 pub fn plugin_cancel_document_archive_load_now<PA:crate::PluginApp>(_:&crate::life_instance_registry::PluginRuntime<PA>,_:u32,_:u64)->Result<(),semio_framework_diagnostic::Fault>{Ok(())}
 pub fn plugin_poll_document_archive_load_now<PA:crate::PluginApp>(runtime:&crate::life_instance_registry::PluginRuntime<PA>,_:u32,_:u64,_:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,_:&mut semio_framework_job::StepContext<'_>,_:bool)->Result<crate::protocol::Status,semio_framework_diagnostic::Fault>{let state=if runtime.fault.borrow().is_some(){crate::protocol::DocumentArchiveLoadState::Fault}else{crate::protocol::DocumentArchiveLoadState::Ready};Ok(crate::protocol::Status{state,completed:1,total:1,fault:Vec::new()})}
 pub fn plugin_cold_unbound_terminal_empty<PA:crate::PluginApp>(runtime:&crate::life_instance_registry::PluginRuntime<PA>,_:u32,_:u64,_:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{Ok(Some(runtime.fault.borrow().as_ref().is_none_or(|fault|fault.capacity()==0)))}
 pub fn plugin_take_cold_archive_fault<PA:crate::PluginApp>(runtime:&crate::life_instance_registry::PluginRuntime<PA>,_:u32,_:u64,out:&mut Option<Vec<u8>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if !cx.with_original_retirement(|cx|runtime.attachment.borrow_mut().close(&runtime.activation,cx))?{return Ok(false)} let progress=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<Vec<u8>>>(),..Default::default()};if cx.should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_retained(progress)?;cx.consume_fuel(1);*out=Some(runtime.fault.borrow_mut().take().unwrap_or_default());Ok(true)}
 pub fn plugin_acknowledge_document_archive_load_now<PA:crate::PluginApp>(runtime:&crate::life_instance_registry::PluginRuntime<PA>,_:u32,_:u64)->Result<(),semio_framework_diagnostic::Fault>{let left=runtime.ack_failures.get();if left>0{runtime.ack_failures.set(left-1);return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Plugin,"cold.mock.ack","retry"))}Ok(())}
}
pub mod cold_pair {pub use crate::registry::ColdPairDocumentLoad;}
pub mod driver_mocks {
 use super::*;
 pub fn guest_memory()->bool{false}
 thread_local! {pub static COLD_PAIR_DOCUMENT_LOAD:std::cell::RefCell<Option<cold_pair::ColdPairDocumentLoad>>=const{std::cell::RefCell::new(None)};pub static COLD_PAIR_INGRESS:std::cell::RefCell<crate::registry::ColdDocumentPairIngressRegistry<1>>=std::cell::RefCell::new(crate::registry::ColdDocumentPairIngressRegistry::new());pub static LIVE:std::cell::Cell<bool>=const{std::cell::Cell::new(true)};}
 pub fn native_close_key<PA:PluginApp>(_:&life_instance_registry::PluginRuntime<PA>,instance:u32)->Result<instance_lifetime::NativeCloseKey,()>{if !LIVE.with(|live|live.get()){return Err(())}Ok(instance_lifetime::NativeCloseKey(semio_framework::kernel::ActorInstanceLifetime{activation_generation:41,instance_id:instance,guest_lifetime:13}))}
 pub async fn refuse_cold_pair_document_load<PA:PluginApp>(_:&life_instance_registry::PluginRuntime<PA>,_:u32,_:cold_pair::ColdPairDocumentLoad,_:&'static str,_:&'static str)->semio_framework::kernel::ColdPairIngressStatus{semio_framework::kernel::ColdPairIngressStatus::Idle}
 pub fn admission_fault(_:&semio_framework_job::OriginalTurnFailure)->semio_framework_diagnostic::Fault{semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Plugin,"test","test")}
}
