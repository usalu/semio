from pathlib import Path
import json
import os
import shutil
import subprocess
from tempfile import TemporaryDirectory
root = Path.cwd()
engine = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
pump = next(engine.rglob("🚰️frame-pumps/🧭️pumps/🦀️.rs")).read_text()
method = pump[pump.index("    fn drain_native_query_publications"):pump.index("    /// 🏁️ Applies what", pump.index("    fn drain_native_query_publications"))]
registry = next(engine.rglob("🔐️native-query-replies.rs"))
barrier = next(engine.rglob("🔒️publication-barrier.rs"))
source = r"""
extern crate self as semio_framework;
extern crate self as semio_renderer_wgpu_program_bridge;
pub mod kernel {
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct RequestId(pub u64);
 #[derive(Debug,PartialEq,Eq)] pub enum RequestOutcome { Ok(Vec<u8>), Err(Vec<u8>) }
 #[derive(Debug,PartialEq,Eq)] pub enum Effect { Respond { req: RequestId, result: RequestOutcome }, Other(u32) }
 #[derive(Debug)] pub enum CommandIngressStatus { Idle, Busy }
}
#[path = REGISTRY] pub mod native_query_replies;
#[path = BARRIER] mod barrier;
use kernel::*;
use std::{future::Future, pin::Pin, sync::{Arc,Mutex}, task::{Context,Poll,Waker}};
#[derive(Default)] struct Before { frames: Vec<u8>, typed_results: Vec<u8>, effects: Vec<Effect>, fault: Option<String>, resync: bool }
struct Outcome { frames: Vec<u8>, surfaces: Vec<u8>, typed_results: Vec<u8>, command_ingress: CommandIngressStatus, effects: Vec<Effect> }
type Store = barrier::PublicationStore<Before,Result<Outcome,String>>;
#[derive(Clone)] struct App { controller_id: String }
#[derive(Clone)] struct Session { plugin_id: String, instance_id: u32, app: App }
struct Docs { session: Option<Session>, spawned_session: Option<Session> }
#[derive(Clone)] struct Plugin { plugin_id: String, store: Arc<Mutex<Store>>, invalidate: bool, observed: Arc<Mutex<Vec<u8>>> }
impl Plugin { fn accepts_native_query_typed(&self,n:u32,_:&Outcome) -> bool { if self.invalidate { self.store.lock().unwrap().forget(n); } true } fn observe_native_query_typed(&self,_:u32,pages:&[u8]) { self.observed.lock().unwrap().extend_from_slice(pages); } fn take_native_query_publication(&self, n:u32) -> Option<barrier::PublicationLease<Before,Result<Outcome,String>>> { barrier::PublicationLease::take(self.store.clone(),n,||{}) } }
struct Plugins { space_mode: bool, plugins: Vec<Plugin> }
struct Prefs; impl Prefs { fn note_dispatch_fault(&mut self,_:&str,_:&mut ()) {} }
struct Ctx { docs: Docs, plugins: Plugins, queued: Vec<u32>, prefs: Prefs, chrome: () }
impl Ctx {
 fn as_window_actions(&mut self) -> &mut Self { self }
 fn queue_operation_host_effects(&mut self,_:&str,effects:Vec<Effect>,_:Option<(String,u32)>,_:Option<u64>) { for effect in effects { if let Effect::Other(n)=effect { self.queued.push(n); } } }
 METHOD
}
fn poll(wait: &mut native_query_replies::NativeQueryWait) -> Poll<Result<RequestOutcome,&'static str>> { Pin::new(wait).poll(&mut Context::from_waker(Waker::noop())) }
fn main() {
 let store=Arc::new(Mutex::new(Store::default()));
 let observed=Arc::new(Mutex::new(Vec::new()));
 let plugin=Plugin {plugin_id:"p".into(),store:store.clone(),invalidate:false,observed:observed.clone()};
 let mut ctx=Ctx {docs:Docs{session:Some(Session{plugin_id:"p".into(),instance_id:7,app:App{controller_id:"c".into()}}),spawned_session:None},plugins:Plugins{space_mode:false,plugins:vec![plugin]},queued:vec![],prefs:Prefs,chrome:()};
 let (req,mut wait)=native_query_replies::reserve("p",7).unwrap();
 { let mut s=store.lock().unwrap(); assert!(s.reserve(7)); assert!(s.complete(7,Ok(Outcome{frames:vec![],surfaces:vec![],typed_results:vec![6],command_ingress:CommandIngressStatus::Idle,effects:vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![8])}]})).is_ok()); }
 assert!(ctx.drain_native_query_publications());
 assert!(matches!(poll(&mut wait),Poll::Ready(Ok(RequestOutcome::Ok(bytes))) if bytes==[8]));
 assert!(ctx.queued.is_empty());
 assert_eq!(*observed.lock().unwrap(),vec![6]);
 let (lost,mut lost_wait)=native_query_replies::reserve("p",7).unwrap();
 { let mut s=store.lock().unwrap(); assert!(s.reserve(7)); assert!(s.complete(7,Ok(Outcome{frames:vec![],surfaces:vec![],typed_results:vec![9],command_ingress:CommandIngressStatus::Idle,effects:vec![Effect::Respond{req:lost,result:RequestOutcome::Ok(vec![9])}]})).is_ok()); }
 ctx.plugins.plugins[0].invalidate=true;
 assert!(!ctx.drain_native_query_publications());
 assert_eq!(*observed.lock().unwrap(),vec![6]);
 assert!(matches!(poll(&mut lost_wait),Poll::Pending));
 drop(lost_wait);
 ctx.plugins.plugins[0].invalidate=false;
 native_query_replies::retire_owner("p",7);
 let (req,mut wait)=native_query_replies::reserve("p",7).unwrap();
 { let mut s=store.lock().unwrap(); assert!(s.reserve(7)); assert!(s.complete(7,Ok(Outcome{frames:vec![3],surfaces:vec![],typed_results:vec![],command_ingress:CommandIngressStatus::Idle,effects:vec![Effect::Respond{req,result:RequestOutcome::Ok(vec![9])}]})).is_ok()); }
 assert!(!ctx.drain_native_query_publications());
 assert!(matches!(poll(&mut wait),Poll::Ready(Err("native-query.owner-desynchronized"))));
 assert!(store.lock().unwrap().take_background(7).is_none());
 let mut held=barrier::PublicationLease::take(store.clone(),7,||{}).unwrap();
 assert_eq!(held.outcome_mut().unwrap().as_ref().unwrap().frames,vec![3]);
 held.suspend();
 println!("{{\"queued\":[],\"reply\":[8],\"unsupported_retained\":true}}");
}
""".replace("REGISTRY",json.dumps(str(registry),ensure_ascii=False)).replace("BARRIER",json.dumps(str(barrier),ensure_ascii=False)).replace(" METHOD",method)
generated=Path(__file__).parent/"🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-shell-query-",dir=generated) as work:
    src=Path(work)/"main.rs"; exe=Path(work)/("check.exe" if os.name == "nt" else "check"); src.write_text(source)
    rustc=shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
    subprocess.run([rustc,"--edition=2024",src,"-o",exe],check=True)
    observed=json.loads(subprocess.check_output([exe],text=True))
    expected=json.loads((Path(__file__).parent/"🧫️native-shell-query.json").read_text())
    assert observed == expected, (observed, expected)
    print("live Shell query method and independent JSON expectation passed")
