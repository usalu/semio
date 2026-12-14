const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const { spawnSync } = require("node:child_process");
const [catalog, authority, fixture] = process.argv.slice(2);
const source = fs.readFileSync(catalog, "utf8");
const context = fs.readFileSync(authority, "utf8");
const exact = (input, a, end) => {
  const offset = input.indexOf(a);
  const close = input.indexOf(end, offset);
  if (offset < 0 || close < 0) throw Error(a);
  return input.slice(offset, close);
};
const helper = exact(source, "async fn await_guest_bound", "\n\n");
const residency = fs.readFileSync(path.join(path.dirname(catalog), "🧊️guest-residency", "🦀️.rs"), "utf8");
const acquire = exact(residency, "    pub async fn acquire<F", "    /// 📏️ Charges");
const methods = exact(context, "    pub fn check_wait", "    pub fn report(");
const cases = JSON.parse(fs.readFileSync(fixture, "utf8"));
const lock = fs.readFileSync("Cargo.lock", "utf8");
const version = name => lock.match(new RegExp('^name = "' + name + '"\\nversion = "([^"]+)"', "m"))[1];
const registryRoot = ".cache/b/r/m/cargo/home/registry/src";
const vendor = name => {
  const dir = name + "-" + version(name);
  const registry = fs.readdirSync(registryRoot).find(entry => fs.existsSync(path.join(registryRoot, entry, dir, "src", "lib.rs")));
  if (!registry) throw Error("missing pinned source " + dir);
  return path.join(registryRoot, registry, dir, "src", "lib.rs");
};
const channel = fs.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1];
const toolchains = path.join(os.homedir(), ".rustup", "toolchains");
const rustcName = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = fs.readdirSync(toolchains).find(entry => entry.startsWith(channel) && fs.existsSync(path.join(toolchains, entry, "bin", rustcName)));
if (!installed) throw Error("missing pinned Rust compiler");
const rustc = path.join(toolchains, installed, "bin", rustcName);
const directory = path.join(path.dirname(fixture), "🗑️generated", "catalog-await");
fs.mkdirSync(directory, { recursive: true });
const out = name => path.join(directory, name);
const pin = out("libpin_project_lite.rlib");
const tokio = out("libtokio.rlib");
const built = out(process.platform === "win32" ? "check.exe" : "check");
const run = (binary, args) => {
  const r = spawnSync(binary, args, { stdio: "inherit" });
  if (r.status !== 0) throw Error("checking " + binary + ": " + (r.status ?? r.error));
};
const feature = name => ["--cfg", 'feature="' + name + '"'];
try {
  run(rustc, ["--crate-name", "pin_project_lite", "--crate-type=rlib", "--edition=2018", vendor("pin-project-lite"), "-o", pin]);
  run(rustc, ["--crate-name", "tokio", "--crate-type=rlib", "--edition=2021", "--cap-lints=allow", ...["rt","time","sync"].flatMap(feature), "--extern", "pin_project_lite=" + pin, vendor("tokio"), "-o", tokio]);
  const rows = cases.map(row => "(" + [JSON.stringify(row.name),JSON.stringify(row.bound),row.limit,JSON.stringify(row.event),row.next,JSON.stringify(row.expected)].join(",") + ")").join(",\n");
  fs.writeFileSync(out("check.rs"), [
    'use std::sync::{Arc,atomic::{AtomicU64, AtomicBool, Ordering}};',
    'use std::time::Duration;',
    'const GUEST_CALL_CANCELLATION_POLL: Duration = Duration::from_millis(50);',
    '#[derive(Debug,PartialEq,Eq)] enum AuthorityError { Cancelled, DeadlineExceeded, Stalled }',
    'enum OperationBoundV1 { Deadline(u64), NoProgress{span_ms:u64,last_checkpoint_ms:AtomicU64} }',
    'struct Control { tick:AtomicU64,cancel:AtomicBool }',
    'impl Control { fn now_ms(&self)->u64{self.tick.load(Ordering::SeqCst)} fn is_cancelled(&self)->bool{self.cancel.load(Ordering::SeqCst)} }',
    "struct OperationContext<'a>{ control:&'a Control,bound:OperationBoundV1,serial:u64 }",
    "impl OperationContext<'_>{" + methods + "}",
    helper,
    "impl OperationContext<'_> { fn serial(&self) -> u64 { self.serial } fn retain(&self,_:Arc<dyn std::any::Any+Send+Sync>) {} }",
    "impl<T: Footprint+Send+Sync+'static> GuestResidencyV1<T>{" + acquire + "}",
    ...["struct Slot<T>{value:tokio::sync::Mutex<GuestResidentValueV1<T>>,footprint_bytes:AtomicU64}","enum GuestResidentValueV1<T>{Resident(Arc<T>),Held(std::sync::Weak<T>),Absent}","trait Footprint{fn footprint_bytes(&self)->u64;}","impl Footprint for u64{fn footprint_bytes(&self)->u64{8}}","#[derive(Default)] struct Ledger{hits:AtomicU64,admitted:AtomicU64,compile_micros:AtomicU64,compiles:AtomicU64,bypassed:AtomicU64}","impl Ledger {fn touch<T>(&self,_:&Slot<T>,_:u64)->(u32,bool){(0,true)} fn admit<T>(&self,_:&Slot<T>,_:u32)->bool{true}}","struct GuestResidencyV1<T>{slot:Slot<T>,ledger:Ledger}","async fn held_compile_slot(){","let residency=Arc::new(GuestResidencyV1{slot:Slot{value:tokio::sync::Mutex::new(GuestResidentValueV1::Absent),footprint_bytes:AtomicU64::new(0)},ledger:Ledger::default()});","let (start,started)=tokio::sync::oneshot::channel(); let (release,released)=tokio::sync::oneshot::channel();","let source=Arc::clone(&residency);","let first=tokio::spawn(async move{let c=Control{tick:AtomicU64::new(0),cancel:AtomicBool::new(false)};let context=OperationContext{control:&c,bound:OperationBoundV1::Deadline(100),serial:1};source.acquire(&context,||async{start.send(()).unwrap();released.await.unwrap();Ok(42u64)}).await.unwrap()});","started.await.unwrap();","let waiter=Arc::new(Control{tick:AtomicU64::new(0),cancel:AtomicBool::new(false)});","let signal=Arc::clone(&waiter); tokio::spawn(async move{tokio::time::sleep(Duration::from_millis(5)).await;signal.cancel.store(true,Ordering::SeqCst);});","let context=OperationContext{control:&waiter,bound:OperationBoundV1::Deadline(100),serial:2};","assert_eq!(residency.acquire(&context,||async{panic!(\"waiting caller compiled\")}).await,Err(AuthorityError::Cancelled));","release.send(()).unwrap(); let compiled=first.await.unwrap();","let control=Control{tick:AtomicU64::new(0),cancel:AtomicBool::new(false)};","let context=OperationContext{control:&control,bound:OperationBoundV1::Deadline(100),serial:3};","let cached=residency.acquire(&context,||async{panic!(\"cached caller recompiled\")}).await.unwrap();","assert_eq!(*compiled,42);assert!(Arc::ptr_eq(&compiled,&cached));assert_eq!(residency.ledger.compiles.load(Ordering::SeqCst),1);","println!(\"production acquire preserved one compiler and released the cancelled waiter\");","}"],
    'fn main(){ let rt=tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap(); rt.block_on(async {',
    'for (name,shape,limit,event,next,expected) in [' + rows + '] {',
    'let control=Arc::new(Control{tick:AtomicU64::new(0),cancel:AtomicBool::new(false)});',
    'let bound=if shape=="stall"{OperationBoundV1::NoProgress{span_ms:limit,last_checkpoint_ms:AtomicU64::new(0)}}else{OperationBoundV1::Deadline(limit)};',
    'let context=OperationContext{control:&control,bound,serial:0};',
    'let m=tokio::sync::Mutex::new(41); let held=if matches!(event,"clock"|"cancel"){Some(m.lock().await)}else{None};',
    'let result=match event {',
    '"ready" => await_guest_bound(&context,async {41}).await,',
    '"finish-expired" => await_guest_bound(&context,async { control.tick.store(next,Ordering::SeqCst); 41 }).await,',
    '"release" => { let (send,recv)=tokio::sync::oneshot::channel(); tokio::spawn(async move{tokio::time::sleep(Duration::from_millis(125)).await;send.send(41).unwrap();});await_guest_bound(&context,async {recv.await.unwrap()}).await },',
    '"clock"|"cancel" => { let clock=Arc::clone(&control);tokio::spawn(async move {tokio::time::sleep(Duration::from_millis(5)).await;clock.tick.store(next,Ordering::SeqCst);clock.cancel.store(event=="cancel",Ordering::SeqCst);});await_guest_bound(&context,async{*m.lock().await}).await },',
    '_=>panic!("{name}"), };',
    'let actual=match result {Ok(41)=>"ready",Err(AuthorityError::Cancelled)=>"cancelled",Err(AuthorityError::DeadlineExceeded)=>"deadline",Err(AuthorityError::Stalled)=>"stalled",Ok(other)=>panic!("{other}")};',
    'assert_eq!(actual,expected,"{name}"); drop(held); assert_eq!(*m.lock().await,41);',
    'println!("{name} {actual}"); } held_compile_slot().await; }); }',
  ].join("\n"));
  run(rustc, ["--edition=2024", "-L", "dependency=" + directory, "--extern", "tokio=" + tokio, out("check.rs"), "-o", built]);
  run(built, []);
} finally {
  fs.rmSync(directory, { recursive: true, force: true });
}
