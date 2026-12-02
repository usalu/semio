"""🧪 Exercise the phase gate with a deterministic traversal and independent FNV oracle."""
from pathlib import Path
import subprocess,shutil,tempfile
ticket=Path(__file__).parent
stage=ticket/"xlsx-identity-phase14-cut-stage.rs"
prefix=r'''
#![allow(dead_code)]
use std::sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}};
#[derive(Default)] struct RevisionHashStream(u64);
impl RevisionHashStream {
fn advance(&mut self, b:&[u8]) { for x in b { self.0=(self.0^u64::from(*x)).wrapping_mul(0x100000001b3); } }
}
struct XmlNode;
mod future {
use super::*;
#[derive(Default)] pub struct RevisionPollTurn;
pub async fn poll_original_revision_seeded_guarded<S>(
s:S, select:impl for<'a> FnOnce(&'a S)->Option<&'a XmlNode>,path:Arc<[usize]>,mut seed:RevisionHashStream,_:Arc<Mutex<RevisionPollTurn>>,validate:impl Fn(&S)->bool
)->(S,Arc<[usize]>,Result<RevisionHashStream,&'static str>){
if !validate(&s)||select(&s).is_none(){return (s,path,Err("stale"))};seed.advance(b"tree");(s,path,Ok(seed))
}
}
'''
module='#[path = "'+str(stage.resolve())+'"] mod gate;'
main=r'''
use gate::*;
use std::future::Future;
use std::task::{Context,Poll,Waker};
struct Source{key:u8,live:Arc<AtomicBool>,root:XmlNode}
impl CutSource for Source {type Key=u8;fn key(&self)->u8{self.key} fn current(&self)->bool{self.live.load(Ordering::SeqCst)} fn worksheet_root(&self,p:usize)->Option<&XmlNode>{if p==4{Some(&self.root)}else{None}}}
struct Identity{phase:u8,hash:RevisionHashStream}
impl CutIdentity for Identity{fn phase(&self)->u8{self.phase} fn part_and_data(&self)->Option<(usize,usize)>{Some((4,2))} fn take_stream(&mut self)->RevisionHashStream{std::mem::take(&mut self.hash)} fn install_stream_and_continue(&mut self,s:RevisionHashStream){self.hash=s;self.phase=15;}}
impl CutDispatch<Source> for Identity {type Turn<'a>=u8; type Output=(); fn dispatch(&mut self,_:&Source,turn:u8){self.phase=turn;}}
fn main(){
let live=Arc::new(AtomicBool::new(true));let source=Source{key:1,live:live.clone(),root:XmlNode};
let mut seed=RevisionHashStream(0xcbf29ce484222325);seed.advance(b"prefix");
let mut gate=IdentityGate::new(Identity{phase:0,hash:seed},&source).ok().unwrap();
let wrong=Source{key:2,live:live.clone(),root:XmlNode};assert!(gate.advance(&wrong,0).is_err());
gate.advance(&source,13).unwrap();gate.advance(&source,14).unwrap();
let turns=Arc::new(Mutex::new(future::RevisionPollTurn));let path:Arc<[usize]>=Arc::from([2]);
let flight=gate.begin(source,path,turns).ok().unwrap();let mut fut=Box::pin(flight.run());
let mut cx=Context::from_waker(Waker::noop());let result=match fut.as_mut().poll(&mut cx){Poll::Ready(r)=>r,_=>panic!()};
let result=match result.finish(false,|_|true){Err(r)=>r,_=>panic!()};
live.store(false,Ordering::SeqCst);let result=match result.finish(true,|_|true){Err(r)=>r,_=>panic!()};
live.store(true,Ordering::SeqCst);let result=match result.finish(true,|_|false){Err(r)=>r,_=>panic!()};
let (gate,_,_)=result.finish(true,|_|true).ok().unwrap();let mut identity=gate.into_identity().ok().unwrap();assert_eq!(identity.phase,15);
identity.hash.advance(b"shared");println!("{:016x}",identity.hash.0);
let source=Source{key:1,live,root:XmlNode};let mut invalid=IdentityGate::new(Identity{phase:0,hash:RevisionHashStream::default()},&source).ok().unwrap();
assert!(invalid.advance(&source,14).is_err());
}
'''
(ticket/"🗑️generated").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"test.rs"; binary=Path(d)/"test"; source.write_text(prefix+module+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021",str(source),"-o",str(binary)],check=True,timeout=30)
 got=subprocess.check_output([str(binary)],text=True,timeout=10).strip()
 h=0xcbf29ce484222325
 for b in b"prefixtreeshared": h=((h^b)*0x100000001b3)&((1<<64)-1)
 assert got==f"{h:016x}",(got,h)
 print("phase gate / stale / mismatch / shared suffix:",got)

# Compile the same gate against the actual staged pinned traversal and extracted canonical stream.
scope={"__file__":str(ticket/"xlsx-store-revision-source-harness.py")}
setup=(ticket/"xlsx-store-revision-source-harness.py").read_text().split("main=r'''")[0]
exec(compile(setup,str(ticket/"xlsx-store-revision-source-harness.py"),"exec"),scope)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"real.rs";binary=Path(d)/"real"
 source.write_text(scope["header"]+'\n#[path = "'+str(stage.resolve())+'"] mod gate;\n'+scope["address"][scope["start"]:scope["end"]]+'\nfn main() {}\n')
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(binary)],check=True,timeout=30)
 print("gate type-checked with seeded pinned traversal and canonical stream")
