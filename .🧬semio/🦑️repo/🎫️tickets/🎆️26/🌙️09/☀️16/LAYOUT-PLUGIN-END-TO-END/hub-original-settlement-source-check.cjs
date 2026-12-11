const fs = require("node:fs"), path = require("node:path"), os = require("node:os");
const { spawnSync } = require("node:child_process");
const ticket = __dirname, source = fs.readFileSync("🌎️hub/🏗️bootstrap/📌️check-in/🦀️.rs", "utf8");
function block(anchor) {
  const start = source.indexOf(anchor);
  if (start < 0) throw Error(`missing ${anchor}`);
  let depth = 0;
  for (let i = source.indexOf("{", start); i < source.length; i++) {
    if (source[i] === "{") depth++;
    if (source[i] === "}" && --depth === 0) return source.slice(start, i + 1);
  }
  throw Error(`unterminated ${anchor}`);
}
const cases = JSON.parse(fs.readFileSync(path.join(ticket, "hub-original-settlement-cases.json"), "utf8"));
const rows = cases.map(row => `run(${JSON.stringify(row.id)}, ${row.cancelAt ?? 0}, ${row.limit ?? 8}, ${!!row.digestBad}, ${row.staleAt ?? 0}, ${row.cancelRevalidateAt ?? 0}, ${!!row.closeFail}, ${!!row.pageCloseFail}, ${!!row.page}, ${!!row.wrongOp}, ${!!row.missing});`).join("\n");
const dir = path.join(ticket, "🗑️generated"), rust = path.join(dir, "hub-original-settlement.rs"), binary = path.join(dir, process.platform === "win32" ? "hub-original-settlement.exe" : "hub-original-settlement");
const toolchain = path.join(os.homedir(), ".rustup", "toolchains"), pinned = fs.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1], exe = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = fs.readdirSync(toolchain).find(name => name.startsWith(pinned) && fs.existsSync(path.join(toolchain, name, "bin", exe)));
if (!installed) throw Error("Pinned rustc unavailable");
fs.mkdirSync(dir, { recursive: true });
fs.writeFileSync(rust, `
#![allow(dead_code, unused_imports)]
use std::{future::Future, pin::pin, sync::{Arc, Mutex}, task::{Context, Poll, Wake, Waker}};
extern crate self as semio_hub_ledgers;
extern crate self as semio_framework_async;
#[derive(Default)] struct S { events: Vec<&'static str>, count: usize, cancel_at: usize, limit: u64, digest_bad: bool, stale_at: usize, cancel_revalidate_at:usize, checks: usize, close_fail: bool, page_close_fail: bool }
type Shared = Arc<Mutex<S>>;
#[derive(Debug)] enum AuthorityError { Cancelled, Stale, ResourceLimit(&'static str), BlobIntegrity(&'static str), Publication(String), Store(String) }
impl std::fmt::Display for AuthorityError { fn fmt(&self, f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{self:?}") } }
fn original_authority_changed()->AuthorityError { AuthorityError::Stale }
struct Limits { max_operation_bytes:u64 }
struct OperationContext<'a> { state:Shared, limits:Limits, marker:std::marker::PhantomData<&'a ()> }
impl OperationContext<'_> { fn serial(&self)->u64{7} fn limits(&self)->&Limits{&self.limits} fn checkpoint(&self)->Result<(),AuthorityError>{ let mut s=self.state.lock().unwrap();s.count+=1;if s.count==s.cancel_at { Err(AuthorityError::Cancelled) } else { Ok(()) } } }
struct SessionOriginalBinding { operation:u64, state:Shared }
impl SessionOriginalBinding { async fn revalidate(&self,_:&HubState,_:&OperationContext<'_>)->Result<(),AuthorityError>{ let mut s=self.state.lock().unwrap();s.events.push("revalidate");s.checks+=1;if s.checks==s.stale_at {Err(AuthorityError::Stale)} else if s.checks==s.cancel_revalidate_at {Err(AuthorityError::Cancelled)} else {Ok(())} } }
struct SessionOriginalGates;
struct HubState { db:db::Db }
mod directory { pub mod os_store { pub mod serialization { pub enum ArtifactOriginalQueryResult { Available([u8;32]), Missing } } } }
mod db {
 use super::Shared;
 #[derive(Debug)] pub enum DbError { Unavailable(String), Close }
 impl std::fmt::Display for DbError { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{self:?}")} }
 pub struct ContentHash(pub [u8;32]); pub struct Db(pub Shared); pub struct Storage(pub Shared); pub struct Payload(pub Shared);
 impl Db { pub async fn storage(&self)->Storage{Storage(self.0.clone())} } impl Storage { pub async fn payload(&self)->Payload{Payload(self.0.clone())} }
 impl Payload { pub async fn open_payload_source(&self,_:&ContentHash)->Result<storage::DbIoPayloadSource,DbError>{self.0.lock().unwrap().events.push("open");Ok(storage::DbIoPayloadSource(self.0.clone()))} }
 pub mod storage {
  use super::{DbError,Shared}; pub struct DbIoPayloadSource(pub Shared); impl DbIoPayloadSource{pub fn length(&self)->u64{3}}
  pub struct DbIoPages(pub Shared,pub u8); impl DbIoPages {pub fn terminal_is_empty(&self)->bool{self.1==2} pub fn close_step(&mut self)->Result<(),DbError>{let mut s=self.0.lock().unwrap();s.events.push("page-close");if s.page_close_fail{return Err(DbError::Close)}self.1+=1;Ok(())}}
  pub async fn close_db_io_payload_source(source:DbIoPayloadSource)->Result<(),DbError>{let mut waiting=true;std::future::poll_fn(|cx|{let mut s=source.0.lock().unwrap();if waiting{waiting=false;s.events.push("close-wait");cx.waker().wake_by_ref();return std::task::Poll::Pending}s.events.push("close");std::task::Poll::Ready(if s.close_fail{Err(DbError::Close)}else{Ok(())})}).await}
  pub async fn read_db_io_payload_source(source:&mut DbIoPayloadSource,_:u64,_:u32)->Result<DbIoPages,DbError>{source.0.lock().unwrap().events.push("read");Ok(DbIoPages(source.0.clone(),0))}
 }
}
mod pair_blobs { use super::{db,Shared}; pub async fn verify_db_io_payload_source(_:&db::ContentHash,source:&mut db::storage::DbIoPayloadSource,_:u64,mut progress:impl FnMut(u64)->Result<(),db::DbError>)->Result<(),db::DbError>{let bad={let mut s=source.0.lock().unwrap();s.events.push("verify");s.digest_bad};progress(3)?;if bad{Err(db::DbError::Close)}else{Ok(())}} }
async fn yield_once() {let mut waiting=true;std::future::poll_fn(|cx|{if waiting{waiting=false;cx.waker().wake_by_ref();std::task::Poll::Pending}else{std::task::Poll::Ready(())}}).await}
${block("pub(crate) struct SessionOriginalProof")}
${block("pub(crate) struct SessionOriginalSource")}
${block("impl SessionOriginalProof")}
${block("impl SessionOriginalSource")}
struct Noop; impl Wake for Noop { fn wake(self:Arc<Self>) {} }
fn block_on<F:Future>(f:F)->F::Output { let w=Waker::from(Arc::new(Noop));let mut cx=Context::from_waker(&w);let mut f=pin!(f);loop{if let Poll::Ready(v)=f.as_mut().poll(&mut cx){return v}} }
fn verdict<T>(x:Result<Option<T>,AuthorityError>)->&'static str { match x {Ok(Some(_))=>"ready",Ok(None)=>"none",Err(AuthorityError::Cancelled)=>"cancelled",Err(AuthorityError::Stale)=>"stale",Err(AuthorityError::ResourceLimit(_))=>"limit",Err(AuthorityError::BlobIntegrity(_))=>"digest",Err(AuthorityError::Store(_))=>"store",Err(_)=>"other"} }
fn run(id:&str,cancel_at:usize,limit:u64,digest_bad:bool,stale_at:usize,cancel_revalidate_at:usize,close_fail:bool,page_close_fail:bool,page:bool,wrong_op:bool,missing:bool){
 let shared=Arc::new(Mutex::new(S{cancel_at,limit,digest_bad,stale_at,cancel_revalidate_at,close_fail,page_close_fail,..S::default()}));let ctx=OperationContext{state:shared.clone(),limits:Limits{max_operation_bytes:limit},marker:std::marker::PhantomData};let state=HubState{db:db::Db(shared.clone())};let binding=Arc::new(SessionOriginalBinding{operation:if wrong_op{8}else{7},state:shared.clone()});
 let result=if page {let mut src=SessionOriginalSource{binding,source:db::storage::DbIoPayloadSource(shared.clone())};verdict(block_on(src.read_page(&state,0,3,&ctx)).map(Some))} else {let proof=SessionOriginalProof{result:if missing{None}else{Some(directory::os_store::serialization::ArtifactOriginalQueryResult::Available([1;32]))},binding,gates:SessionOriginalGates};verdict(block_on(proof.open_payload(&state,&ctx,|_,_|{})))};
 let events=shared.lock().unwrap().events.join(",");println!("{id}={result}|{events}");
}
fn main(){${rows}}
`);
const compile = spawnSync(path.join(toolchain, installed, "bin", exe), ["--edition=2021", rust, "-o", binary], { encoding: "utf8" });
if (compile.status !== 0) { process.stderr.write(compile.stderr); process.exit(1); }
const run = spawnSync(binary, [], { encoding: "utf8" });
if (run.status !== 0) { process.stderr.write(run.stderr); process.exit(1); }
const observed = new Map(run.stdout.trim().split("\n").map(line => { const i = line.indexOf("="); return [line.slice(0, i), line.slice(i + 1)]; }));
for (const row of cases) { const actual = observed.get(row.id); if (actual !== row.expected) throw Error(`${row.id}: expected ${row.expected}, observed ${actual}`); }
console.log(`Hub original actual-source settlement: ${cases.length} cases passed`);
