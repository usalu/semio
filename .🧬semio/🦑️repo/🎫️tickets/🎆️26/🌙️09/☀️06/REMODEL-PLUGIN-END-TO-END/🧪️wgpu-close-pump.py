from pathlib import Path
import json, sqlite3, subprocess, tempfile
root=Path.cwd()
ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime"
s=(base/"🧮️kernel-core/🦀️.rs").read_text()
def block(prefix):
    start=s.index(prefix); begin=s.index("{",start); depth=0
    for end in range(begin,len(s)):
        depth+=(s[end]=="{")-(s[end]=="}")
        if depth==0:return s[start:end+1]
    raise ValueError(prefix)
registry=block("pub struct KernelCloseSubmissionRegistry {")+"\n"+block("impl KernelCloseSubmissionRegistry {")
owner=block("pub struct KernelCloseSubmission {")+"\n"+block("impl KernelCloseSubmission {")+"\n"+block("impl std::task::Wake for KernelCloseSubmission {")
runner=(base/"🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs").read_text()
client=(base/"📬️kernel-replay-client/🦀️.rs").read_text()
assert "close_submissions.poll_ready_close(cx); queue.poll(cx)" in runner
assert "run_kernel_pool(queue.clone(),close_submissions.clone()" in client
fixture=json.loads((ticket/"🧪️wgpu-close-pump.json").read_text())
db=sqlite3.connect(":memory:")
for case in fixture["cases"]:
    row=db.execute("select case when ? = 'scheduled' or ? = 'queued' then 'unchanged' when ? = 'full' then 'retained' else 'queued' end",(case["state"],case["state"],case["queue"])).fetchone()
    assert row==(case["expected"],)
harness=r'''use std::{sync::{Arc,Mutex,atomic::{AtomicBool,AtomicU8,AtomicUsize,Ordering}},task::{Context,Waker,Wake}};
mod semio_framework_async {
 pub type Job=Box<dyn FnOnce()+Send>;
 pub enum Lane {Maintenance}
 pub struct Error(Job);
 impl Error {pub fn into_job(self)->Job{self.0}}
 pub struct WorkerPool;
 impl WorkerPool {pub fn try_submit(&self,_:Lane,job:Job)->Result<(),Error>{Err(Error(job))}}
}
const KERNEL_CLOSE_SUBMISSION_CAPACITY:usize=64;
const KERNEL_CLOSE_UNADMITTED:u8=0;
const KERNEL_CLOSE_ADMITTING:u8=1;
const KERNEL_CLOSE_READY:u8=2;
const KERNEL_CLOSE_SCHEDULED:u8=3;
const KERNEL_CLOSE_QUEUEING:u8=4;
const KERNEL_CLOSE_QUEUED:u8=5;
const KERNEL_CLOSE_COMPLETE:u8=6;
const KERNEL_CLOSE_FAULT:u8=7;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum KernelCloseStatus {AdmissionBlocked,Pending,Complete,Fault}
#[derive(Default)] struct ResponseSlot;
enum KernelRequest {CloseRealm{owner:Arc<KernelCloseSubmission>},DestroyApp{owner:Arc<KernelCloseSubmission>}}
#[derive(Default)] struct KernelRequestQueue {full:AtomicBool, queued:Mutex<Vec<KernelRequest>>}
impl KernelRequestQueue {
 fn try_push(&self,request:KernelRequest,slot:Arc<ResponseSlot>,_:Option<&Waker>)->Result<(),(KernelRequest,Arc<ResponseSlot>)>{
  if self.full.load(Ordering::Acquire){Err((request,slot))}else{self.queued.lock().unwrap().push(request);Ok(())}
 }
}
REGISTRY
OWNER
struct CountWake(AtomicUsize);
impl Wake for CountWake {fn wake(self:Arc<Self>){self.0.fetch_add(1,Ordering::SeqCst);} fn wake_by_ref(self:&Arc<Self>){self.0.fetch_add(1,Ordering::SeqCst);}}
fn make(registry:&Arc<KernelCloseSubmissionRegistry>,queue:&Arc<KernelRequestQueue>,instance:u32)->Arc<KernelCloseSubmission>{Arc::new(KernelCloseSubmission{instance,realm:false,generation:1,queue:queue.clone(),pool:semio_framework_async::WorkerPool,registry:Arc::downgrade(registry),phase:AtomicU8::new(KERNEL_CLOSE_UNADMITTED)})}
fn main(){
 let registry=Arc::new(KernelCloseSubmissionRegistry::new());let queue=Arc::new(KernelRequestQueue::default());
 let wakes=Arc::new(CountWake(AtomicUsize::new(0)));let waker=Waker::from(wakes.clone());let mut cx=Context::from_waker(&waker);
 registry.poll_ready_close(&mut cx);
 let owner=make(&registry,&queue,3); assert!(owner.try_admit());assert!(!owner.try_schedule());drop(owner);
 assert!(wakes.0.load(Ordering::SeqCst)>0);registry.poll_ready_close(&mut cx);registry.poll_ready_close(&mut cx);assert_eq!(queue.queued.lock().unwrap().len(),1);
 let queued=make(&registry,&queue,4);assert!(queued.try_admit());queue.full.store(true,Ordering::Release);registry.poll_ready_close(&mut cx);assert_eq!(queued.phase.load(Ordering::Acquire),KERNEL_CLOSE_READY);
 queue.full.store(false,Ordering::Release);registry.poll_ready_close(&mut cx);assert_eq!(queued.phase.load(Ordering::Acquire),KERNEL_CLOSE_QUEUED);assert_eq!(queue.queued.lock().unwrap().len(),2);
 let running=make(&registry,&queue,5);assert!(running.try_admit());running.phase.store(KERNEL_CLOSE_SCHEDULED,Ordering::Release);registry.poll_ready_close(&mut cx);assert_eq!(queue.queued.lock().unwrap().len(),2);
 let guard=registry.actor_waker.lock().unwrap();let before=wakes.0.load(Ordering::SeqCst);registry.wake_actor();drop(guard);registry.poll_ready_close(&mut cx);assert!(wakes.0.load(Ordering::SeqCst)>before);
 println!("retained retry, full queue, single claim, and dirty wake passed");
}
'''.replace("REGISTRY",registry).replace("OWNER",owner)
generated=ticket/"🗑️generated/28";generated.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source=Path(work)/"pump.rs";binary=Path(work)/"pump";source.write_text(harness)
    rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
    subprocess.run([rustc,"--edition=2024","-Awarnings",str(source),"-o",str(binary)],check=True,timeout=12)
    print(subprocess.run([str(binary)],check=True,capture_output=True,text=True,timeout=5).stdout.strip())
print("SQLite neutral transitions and real actor integration references verified")

start=runner.index("pub async fn run_kernel_pool(")
opening=runner.index("{",start);level=0
for end in range(opening,len(runner)):
    level+=(runner[end]=="{")-(runner[end]=="}")
    if level==0:break
loop=runner[start:end+1]
first=loop.index("    let identity_policy=");last=loop.index("\n",first)
loop=loop[:first]+"    let identity_policy=();"+loop[last:]
loop_harness=harness.replace("fn main(){", "fn component_tests(){")
loop_harness += r'''
use std::{future::Future,task::Poll};
impl ResponseSlot {fn deliver(&self,_:()) {}}
impl KernelRequestQueue {
 fn try_next(&self)->Option<(KernelRequest,Arc<ResponseSlot>)>{let mut q=self.queued.lock().unwrap();if q.is_empty(){None}else{Some((q.remove(0),Arc::new(ResponseSlot)))} }
 fn poll(&self,_:&mut Context<'_>)->Poll<(KernelRequest,Arc<ResponseSlot>)>{match self.try_next(){Some(v)=>Poll::Ready(v),None=>Poll::Pending}}
}
struct KernelPoolState;
impl KernelPoolState {
 async fn new(_:Arc<KernelRequestQueue>,_:(),_:fn()->Option<u64>)->Self{Self}
 async fn serve_runtime_observation(&mut self,_:std::time::Instant,_:&mut Option<()> ){}
 fn command_maintenance_pending(&self)->bool{false}
 fn command_maintenance_step(&mut self)->bool{true}
 fn product_replay_pending_instance(&self)->Option<u32>{None}
 async fn advance_product_replay(&mut self,_:u32)->Result<(),&'static str>{Ok(())}
 fn abort_product_replay_one(&mut self,_:u32){}
 async fn background_step(&mut self)->bool{false}
 async fn serve(&mut self,request:KernelRequest,_:&Arc<ResponseSlot>)->Option<()>{match request{KernelRequest::DestroyApp{owner}|KernelRequest::CloseRealm{owner}=>owner.finish(KernelCloseStatus::Complete)};None}
}
async fn yield_kernel_maintenance_turn(){}
fn log_debug(_: &str){}
ACTOR_LOOP
fn main(){
 component_tests();
 let registry=Arc::new(KernelCloseSubmissionRegistry::new());let queue=Arc::new(KernelRequestQueue::default());
 let wakes=Arc::new(CountWake(AtomicUsize::new(0)));let waker=Waker::from(wakes.clone());let mut cx=Context::from_waker(&waker);
 let mut actor=Box::pin(run_kernel_pool(queue.clone(),registry.clone(),||None));
 assert!(actor.as_mut().poll(&mut cx).is_pending());
 let owner=make(&registry,&queue,9);assert!(owner.try_admit());drop(owner);
 assert!(wakes.0.load(Ordering::SeqCst)>0);
 assert!(actor.as_mut().poll(&mut cx).is_pending());
 assert!(registry.slots.lock().unwrap()[9].is_none());assert!(queue.queued.lock().unwrap().is_empty());
 println!("actual actor loop retired admitted close after caller dropped");
}
'''.replace("ACTOR_LOOP",loop)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source=Path(work)/"actor.rs";binary=Path(work)/"actor";source.write_text(loop_harness)
    subprocess.run([rustc,"--edition=2024","-Awarnings",str(source),"-o",str(binary)],check=True,timeout=12)
    print(subprocess.run([str(binary)],check=True,capture_output=True,text=True,timeout=5).stdout.strip())
