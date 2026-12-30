from pathlib import Path
import subprocess, sqlite3, json
root=Path.cwd()
p=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/🫙️blob-port/🦀️.rs'
s=p.read_text()
def extract(start):
 i=s.index(start); b=s.index('{',i); depth=1; j=b+1
 while depth:
  if s[j]=='{':depth+=1
  if s[j]=='}':depth-=1
  j+=1
 return s[i:j]
host='\n'.join(extract(x) for x in ('pub fn blob_write_retained','pub fn blob_load_retained','fn blob_request_retained'))
send=extract('pub fn send(&mut self, host: &Host')
fixture=json.loads((p.parent/'🧪️tests/🧫️fixtures/🔣️.json').read_text())['refusedOwner']
assert sqlite3.connect(':memory:').execute('select hex(?), ?', (bytes(fixture['bytes']),fixture['hash'])).fetchone()==('00017FFF','source-hash')
pre=r'''
use std::{mem::size_of, task::Waker};
#[derive(Clone,Copy)] struct MediaType;
#[derive(Clone,Copy)] struct RequestId(u64);
struct Fault; #[derive(Debug)] struct OriginalTurnFailure;
struct ValueError;
impl ValueError { fn invariant(_: &str)->Self{Self} }
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
struct SharedRequestReceiver;
impl SharedRequestReceiver{fn admission_capacity_bytes()->usize{0}}
enum Effect {BlobWrite {req:RequestId,media_type:MediaType,bytes:Vec<u8>},BlobLoad {req:RequestId,hash:String}}
struct Registry(bool);
impl Registry {fn request_retained(&self,_:Waker,build:impl FnOnce(RequestId)->Effect)->Result<SharedRequestReceiver,Fault>{ if !self.0{return Err(Fault)};let _=build(RequestId(1));Ok(SharedRequestReceiver)}}
enum HostBackend{Poll(Registry)}
struct Host{backend:HostBackend}
impl Host { HOST }
enum BlobOrder<'a>{Write{media_type:MediaType,bytes:&'a mut Option<Vec<u8>>},Load{hash:&'a mut Option<String>}}
#[derive(Default)] struct BlobTransfer{request:Option<RequestId>,receiver:Option<SharedRequestReceiver>}
#[derive(Default,Copy,Clone)] struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
struct StepContext<'a>(&'a ());
impl StepContext<'_>{fn is_cancelled(&self)->bool{false} fn should_yield(&self)->bool{false} fn retained_work_can_enter(&self,_:RetirementDemand)->bool{true}}
fn spend(_: &mut StepContext<'_>,_:RetirementDemand,_:usize,_:usize)->Result<(),OriginalTurnFailure>{Ok(())}
impl BlobTransfer{fn is_idle(&self)->bool{self.receiver.is_none()} SEND }
fn main(){
 let mut transfer=BlobTransfer::default();let mut cx=StepContext(&());let host=Host{backend:HostBackend::Poll(Registry(false))};
 let mut bytes=Some(vec![0,1,127,255]);let ptr=bytes.as_ref().unwrap().as_ptr();
 assert!(transfer.send(&host,BlobOrder::Write{media_type:MediaType,bytes:&mut bytes},&mut cx).is_err());
 assert_eq!(bytes.as_ref().unwrap().as_ptr(),ptr);assert_eq!(bytes.unwrap(),vec![0,1,127,255]);
 let mut hash=Some("source-hash".to_owned());let ptr=hash.as_ref().unwrap().as_ptr();
 assert!(transfer.send(&host,BlobOrder::Load{hash:&mut hash},&mut cx).is_err());
 assert_eq!(hash.as_ref().unwrap().as_ptr(),ptr);assert_eq!(hash.unwrap(),"source-hash");
 let host=Host{backend:HostBackend::Poll(Registry(true))};let mut bytes=Some(vec![9]);
 assert!(transfer.send(&host,BlobOrder::Write{media_type:MediaType,bytes:&mut bytes},&mut cx).unwrap());assert!(bytes.is_none());
}
'''.replace('HOST',host).replace('SEND',send)
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/blob-refusal';out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=pre,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=5)
print('actual Host and send source, mocked registry: refusal identity and admitted transfer pass; SQLite neutral oracle agrees')
