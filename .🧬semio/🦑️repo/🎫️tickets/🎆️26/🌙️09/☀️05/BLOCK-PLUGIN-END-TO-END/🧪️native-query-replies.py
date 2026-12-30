from pathlib import Path
import os
import json
import shutil
import subprocess
from tempfile import TemporaryDirectory

root = Path.cwd()
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🔐️native-query-replies.rs"
mcp = next((root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp").rglob("🔀️extension-router/🦀️.rs")).read_text()
allocator = mcp[mcp.index("static INBOUND_REQUESTS:"):mcp.index("/// ✅️ Settles")]
program = r'''
extern crate self as semio_framework;
extern crate self as semio_renderer_wgpu_kernel_pool;
pub mod kernel {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct RequestId(pub u64);
 #[derive(Debug,PartialEq,Eq)] pub enum RequestOutcome { Ok(Vec<u8>), Err(Vec<u8>) }
 #[derive(Debug,PartialEq,Eq)] pub enum Effect { Respond { req: RequestId, result: RequestOutcome }, Other(u32) }
}
#[derive(Clone)] pub struct NativeOperationWitness { pub live: bool, pub operation: u64 }
pub struct OperationWitness { pub live: bool, pub operation: u64 }
impl NativeOperationWitness { fn into_custody(self)->OperationWitness { OperationWitness{live:self.live,operation:self.operation} } }
pub struct ProgramBridgeEntry;
impl ProgramBridgeEntry { pub fn owns_native_operation_witness(&self,w:&NativeOperationWitness,instance:u32,operation:u64,generation:u64)->bool { w.live && instance==7 && generation==3 && w.operation==operation } pub fn owns_native_custody_witness(&self,w:&OperationWitness,instance:u32,operation:u64,generation:u64)->bool { w.live && instance==7 && generation==3 && w.operation==operation } }
#[path = SOURCE] mod replies;
use kernel::*;
use std::{future::Future, pin::Pin, task::{Context,Poll,Waker}};
fn poll(wait: &mut replies::NativeQueryWait) -> Poll<Result<RequestOutcome,&'static str>> { Pin::new(wait).poll(&mut Context::from_waker(Waker::noop())) }
MCP_ALLOCATOR
fn main() {
 let first=next_inbound_request().unwrap(); let second=next_inbound_request().unwrap(); assert_eq!(first.0 >> 62,3); assert_eq!(second.0,first.0+1);
 let extension=replies::next_extension_request().unwrap(); assert_eq!(extension.0 >> 62, 0);
 let (req,mut wait)=replies::reserve("owner",7).unwrap(); assert_eq!(req.0 >> 62, 1); assert!(matches!(poll(&mut wait),Poll::Pending));
 let bridge=ProgramBridgeEntry;
 assert!(!replies::bind_operation_scope("owner",7,RequestId(req.0+1),&wait,&bridge,NativeOperationWitness{live:true,operation:42},42,3));
 assert!(!replies::bind_operation_scope("owner",7,req,&wait,&bridge,NativeOperationWitness{live:true,operation:42},43,3));
 assert!(replies::bind_operation_scope("owner",7,req,&wait,&bridge,NativeOperationWitness{live:true,operation:42},42,3));
 assert!(!replies::bind_operation_scope("owner",7,req,&wait,&bridge,NativeOperationWitness{live:true,operation:42},42,3));
 let scoped=vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![3])}];
 assert!(replies::exact_owned_response("owner",7,&scoped,&bridge,42,3));
 assert!(!replies::exact_owned_response("owner",7,&scoped,&bridge,43,3));
 assert!(!replies::exact_response("owner",7,&scoped));
 let mut unscoped=vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![3])}]; replies::route("owner",7,&mut unscoped); assert!(unscoped.is_empty());
 assert!(replies::exact_owned_response("owner",7,&scoped,&bridge,42,3));
 drop(wait); replies::retire_owner("owner",7); let (req,mut wait)=replies::reserve("owner",7).unwrap();
 let mut effects=vec![Effect::Other(1),Effect::Respond{req,result:RequestOutcome::Ok(vec![3])},Effect::Other(2)];
 assert!(!replies::exact_response("owner",7,&effects));
 assert!(!replies::exact_response("wrong",7,&effects));
 assert!(replies::reserve("owner",7).is_err());
 assert!(replies::reserve("wrong",7).is_err());
 let duplicates=vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![])},Effect::Respond{req,result:RequestOutcome::Ok(vec![])}];
 assert!(!replies::exact_response("owner",7,&duplicates));
 let mut wrong=vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![3])}];
 replies::route("wrong",7,&mut wrong); assert!(wrong.is_empty());
 let mut wrong_instance=vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![3])}];
 replies::route("owner",8,&mut wrong_instance); assert!(wrong_instance.is_empty());
 replies::route("owner",7,&mut effects); assert_eq!(effects,vec![Effect::Other(1),Effect::Other(2)]);
 assert!(matches!(poll(&mut wait),Poll::Ready(Ok(RequestOutcome::Ok(bytes))) if bytes == [3]));
 let (req,wait)=replies::reserve("owner",7).unwrap(); drop(wait);
 let mut effects=vec![Effect::Other(5),Effect::Respond{req,result:RequestOutcome::Ok(vec![9])},Effect::Other(6)];
 replies::route("owner",7,&mut effects); assert_eq!(effects,vec![Effect::Other(5),Effect::Other(6)]);
 let (req,mut wait)=replies::reserve("owner",7).unwrap(); replies::fail_owner("owner",7);
 assert!(matches!(poll(&mut wait),Poll::Ready(Err("native-query.owner-desynchronized"))));
 let mut effects=vec![Effect::Other(8),Effect::Respond{req,result:RequestOutcome::Ok(vec![1])}];
 replies::route("owner",7,&mut effects); assert_eq!(effects,vec![Effect::Other(8)]);
 let (_,mut wait)=replies::reserve("owner",7).unwrap(); replies::retire_owner("owner",7);
 assert!(matches!(poll(&mut wait),Poll::Ready(Err("native-query.owner-retired"))));
 let (req,mut wait)=replies::reserve("owner",7).unwrap();
 let mut effects=vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![0;2049])}]; replies::route("owner",7,&mut effects);
 assert!(matches!(poll(&mut wait),Poll::Ready(Err("native-query.reply-extent"))));
 INBOUND_REQUESTS.store((1u64 << 62)-2, std::sync::atomic::Ordering::Relaxed);
 assert_eq!(next_inbound_request().unwrap().0, (3u64 << 62) | ((1u64 << 62)-2));
 assert!(next_inbound_request().is_none());
 println!("native query correlation checks passed");
}
'''.replace("SOURCE", json.dumps(str(source), ensure_ascii=False)).replace("MCP_ALLOCATOR", allocator)
program = program.replace("#[path = '", '#[path = "').replace("'] mod replies;", '"] mod replies;')
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-query-", dir=generated) as work_dir:
    work = Path(work_dir); rs = work / "query.rs"; exe = work / ("query.exe" if os.name == "nt" else "query")
    rs.write_text(program)
    rustc = shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
    subprocess.run([rustc, "--edition=2024", rs, "-o", exe], check=True)
    subprocess.run([exe], check=True)
    subprocess.run([rustc, "--edition=2024", "--test", rs, "-o", exe], check=True)
    subprocess.run([exe], check=True)
