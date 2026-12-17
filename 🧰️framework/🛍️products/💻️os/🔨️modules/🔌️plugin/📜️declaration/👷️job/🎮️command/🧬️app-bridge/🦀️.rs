//! 🌉️ The app-owned declared action adapter for the generic command producer.

pub use semio_plugin_original_job_ownership::original_op_binary_command::{admit_op_binary_producer,OriginalActionCommandBridge,OriginalCommandBirth,RUNTIME_COMMAND_WIRE_MAXIMUM};
use semio_plugin_original_job_ownership::original_action_command::ArtifactOriginalCommandProducerFactory;
use semio_framework::{Fault,FaultCode,FaultOrigin};
use semio_framework_value::DslValue;
use std::{future::Future,task::Poll};

fn command_from_declared_action<A:crate::ArtifactApp>(action:&str,args:&mut Option<DslValue>,fault:&mut Option<Fault>)->Result<A::Command,Fault>{
 let mut future=std::pin::pin!(A::command_from_action(action,args,fault));
 match future.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())){Poll::Ready(result)=>result,Poll::Pending=>Err(Fault::new(FaultOrigin::Framework,FaultCode::new("action.command-suspended"),"a declared action-to-command bridge must complete without suspending"))}
}
/// 🧬️ The framework default producer of an app: its declared `command_from_action` bridge feeding the generic OpBinary wire encoder.
pub fn declared_action_command_bridge<A:crate::ArtifactApp>()->Option<&'static dyn ArtifactOriginalCommandProducerFactory<A::Command>>{Some(&OriginalActionCommandBridge::<A::Command>(command_from_declared_action::<A>,|_|RUNTIME_COMMAND_WIRE_MAXIMUM))}
