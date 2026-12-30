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
cases=json.loads((Path(__file__).parent/"🧫️native-query-exact.json").read_text())
rows=[]
for i,c in enumerate(cases):
    instance=700+i
    frames=','.join(str(n) for n in c['frames'])
    surfaces=','.join(str(n) for n in c['surfaces'])
    other='effects.push(Effect::Other(1));' if c['extra'] else ''
    payload=','.join(str(x) for x in (json.dumps(c['receipt'],separators=(',',':')).encode() if 'receipt' in c else bytes([8])))
    response_req='RequestId(req.0+1)' if c.get('foreign') else 'req'
    reply=f'effects.push(Effect::Respond{{req:{response_req},result:RequestOutcome::Ok(vec![{payload}])}});' if c['response'] else ''
    cancel=f'native_query_replies::fail_owner(\"p\",{instance});' if c.get('cancelled') else (f'native_query_replies::retire_owner(\"p\",{instance});' if c.get('retired') else '')
    prior=f's.publication_mut({instance}).frames.push(3);' if c.get('prior') else ''
    failure='native-query.owner-retired' if c.get('retired') else 'native-query.owner-desynchronized'
    accepted=str(c['accepted']).lower()
    retire_after=str(bool(c.get('retireAfter'))).lower()
    expected_wait='assert!(matches!(poll(&mut wait),Poll::Ready(Err(\"native-query.owner-retired\"))));' if c.get('retireAfter') else f'assert!(matches!(poll(&mut wait),Poll::Ready(Ok(RequestOutcome::Ok(bytes))) if bytes==vec![{payload}]));'
    rows.append(f"{{ let store=Arc::new(Mutex::new(Store::default())); let observed=Arc::new(Mutex::new(Vec::new())); let plugin=Plugin{{plugin_id:\"p\".into(),store:store.clone(),invalidate:false,retire_after:{retire_after},observed}}; let mut ctx=Ctx{{docs:Docs{{session:Some(Session{{plugin_id:\"p\".into(),instance_id:{instance},app:App{{controller_id:\"c\".into()}}}}),spawned_session:None}},plugins:Plugins{{space_mode:false,plugins:vec![plugin]}},queued:vec![],prefs:Prefs,chrome:()}}; let (req,mut wait)=native_query_replies::reserve(\"p\",{instance}).unwrap(); let mut effects=vec![]; {other} {reply} {cancel} {{let mut s=store.lock().unwrap(); {prior} assert!(s.reserve({instance}));assert!(s.complete({instance},Ok(Outcome{{frames:vec![{frames}],surfaces:vec![{surfaces}],typed_results:vec![],command_ingress:CommandIngressStatus::Idle,effects}})).is_ok());}} assert_eq!(ctx.drain_native_query_publications(),{accepted},\"{c['id']}\"); assert!(ctx.queued.is_empty()); if {accepted} {{{expected_wait}}} else {{assert!(matches!(poll(&mut wait),Poll::Ready(Err(\"{failure}\")))); assert!(store.lock().unwrap().take_background({instance}).is_none());}} native_query_replies::retire_owner(\"p\",{instance}); }}")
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
#[derive(Clone)] struct Plugin { plugin_id: String, store: Arc<Mutex<Store>>, invalidate: bool, retire_after: bool, observed: Arc<Mutex<Vec<u8>>> }
impl Plugin { fn accepts_native_query_typed(&self,n:u32,_:&Outcome) -> bool { if self.invalidate { self.store.lock().unwrap().forget(n); } true } fn observe_native_query_typed(&self,n:u32,pages:&[u8]) { self.observed.lock().unwrap().extend_from_slice(pages); if self.retire_after { native_query_replies::retire_owner(&self.plugin_id,n); } } fn take_native_query_publication(&self, n:u32) -> Option<barrier::PublicationLease<Before,Result<Outcome,String>>> { barrier::PublicationLease::take(self.store.clone(),n,||{}) } }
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
 CASES
 println!("ok");
}
""".replace("REGISTRY",json.dumps(str(registry),ensure_ascii=False)).replace("BARRIER",json.dumps(str(barrier),ensure_ascii=False)).replace(" METHOD",method).replace(" CASES", "\n".join(rows))
generated=Path(__file__).parent/"🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="native-shell-query-",dir=generated) as work:
    src=Path(work)/"main.rs"; exe=Path(work)/("check.exe" if os.name == "nt" else "check"); src.write_text(source)
    rustc=shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
    subprocess.run([rustc,"--edition=2024",src,"-o",exe],check=True)
    observed=subprocess.check_output([exe],text=True).strip()
    assert observed == 'ok', observed
    print('live Shell exact query accepts only committed response fixture')
