from pathlib import Path
import json,subprocess,tempfile
root=Path.cwd()
p=root/"🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📨️envelope-and-rejection-behavior/🦀️.rs"
f=root/"🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🧪️tests/🧫️fixtures/🧩️incremental-page/📥️rejected-registry.json"
law=json.loads(f.read_text());text=p.read_text();start=text.index("impl<const CAPACITY: usize> RejectedCommandBuildRegistry<CAPACITY> {");opening=text.index("{",start);depth=0
for end in range(opening,len(text)):
 depth+=(text[end]=="{")-(text[end]=="}")
 if depth==0:break
impl=text[start:end+1]
code=r'''#[derive(Debug)] struct RejectedCommandBuild { bytes: usize }
impl RejectedCommandBuild { fn close_step(&mut self, maximum:usize)->(bool,usize) { if self.bytes>maximum{return(false,0)} let n=self.bytes;self.bytes=0;(true,n) } fn terminal_is_empty(&self)->bool { self.bytes==0 } }
struct RejectedCommandBuildRegistry<const CAPACITY:usize> { slots:[Option<RejectedCommandBuild>;CAPACITY],close_index:usize,occupied:usize }
mod semio_framework_diagnostic { #[derive(Debug)] pub struct Fault; pub enum FaultOrigin {Framework} pub struct FaultCode; impl FaultCode { pub fn new(_: &str)->Self{Self} } impl Fault { pub fn new(_:FaultOrigin,_:FaultCode,_:&str)->Self{Self} } }
IMPL
fn main(){ let mut registry=RejectedCommandBuildRegistry::<1>::new(); registry.try_insert(FIRST,RejectedCommandBuild{bytes:FIRST_BYTES}).unwrap();let (_,held)=registry.try_insert(SECOND,RejectedCommandBuild{bytes:NEXT_BYTES}).unwrap_err(); assert_eq!(held.bytes,NEXT_BYTES);assert_eq!(registry.close_step(DENIED),(false,1,0));assert!(!registry.can_insert(SECOND));assert_eq!(registry.close_step(GRANTED),(true,1,FIRST_BYTES));registry.try_insert(SECOND,held).unwrap();assert_eq!(registry.close_step(GRANTED),(true,1,NEXT_BYTES));assert!(registry.terminal_is_empty());println!("actual registry collision, denial, retry and close passed");}
'''.replace('IMPL',impl)
for k,v in [('FIRST_BYTES',law['firstBytes']),('NEXT_BYTES',law['nextBytes']),('DENIED',law['deniedBytes']),('GRANTED',law['admittedBytes']),('FIRST',law['firstKey']),('SECOND',law['collisionKey'])]:code=code.replace(k,str(v))
out=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28";out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(dir=out) as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(code);subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2024',str(src),'-o',str(exe)],check=True,timeout=12);subprocess.run([str(exe)],check=True,timeout=5)
