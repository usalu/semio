from pathlib import Path
import json,subprocess
root=Path.cwd()
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🗜️codec/🧩️wire-combinators-and-writers'
s=(base/'🦀️.rs').read_text();f=json.loads((base/'🧪️field-preflight.json').read_text())
js='const {Writer}=require("protobufjs/minimal");const a=JSON.parse(process.argv[1]);console.log(JSON.stringify(a.map(x=>Writer.create().uint64(x).finish().length)))'
lengths=[v['length'] for v in f['cases']]
prefix=json.loads(subprocess.run(['node','-e',js,json.dumps(lengths)],capture_output=True,text=True,check=True,timeout=10).stdout)
for row,n in zip(f['cases'],prefix):
 assert (row['written']+n+row['length']<=f['maximum'])==row['fits'],row
print('protobufjs varint and independent arithmetic:',len(prefix),'vectors passed',flush=True)
start=s.index('pub(in super::super) fn bytes(');end=s.index('\n    }',start)+6
method=s[start:end].replace('pub(in super::super) ','')
h=s.find('fn command_field_fits(')
helper='' if h<0 else s[h:s.index('\n}',h)+2]
pre='''use std::sync::atomic::{AtomicUsize,Ordering};
const COMMAND_PAGE_MAXIMUM_BYTES:usize=4096;
const COMMAND_MAXIMUM_PAGES:usize=2048;
mod semio_framework_value{pub trait ByteReadSource{fn byte_len(&self)->usize;fn read_bytes(&self,offset:usize,out:&mut[u8])->usize;}}
mod semio_framework_diagnostic{
 #[derive(Debug)]pub struct Fault{pub code:FaultCode}
 #[derive(Debug)]pub struct FaultCode(pub &'static str);
 impl FaultCode{pub fn new(code:&'static str)->Self{Self(code)}}
 pub enum FaultOrigin{Framework}
 impl Fault{pub fn new(_:FaultOrigin,code:FaultCode,_:&'static str)->Self{Self{code}}}
}
struct Source{reads:AtomicUsize}
impl semio_framework_value::ByteReadSource for Source{
 fn byte_len(&self)->usize{8388608}
 fn read_bytes(&self,_:usize,out:&mut[u8])->usize{self.reads.fetch_add(1,Ordering::Relaxed);out.fill(1);out.len()}
}
struct CommandPageWriter{bytes:usize}
impl CommandPageWriter{
 fn write(&mut self,bytes:&[u8])->Result<(),semio_framework_diagnostic::Fault>{
  self.bytes+=bytes.len();if self.bytes>8388608{return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new("plugin.command-page-count"),"command page authority is saturated"))}Ok(())
 }
 fn varint(&mut self,mut n:u64)->Result<(),semio_framework_diagnostic::Fault>{
  loop{let b=(n&127)as u8;n>>=7;self.write(&[b])?;if n==0{return Ok(())}}
 }
'''
endrs='''}
fn main(){
 let source=Source{reads:AtomicUsize::new(0)};let mut writer=CommandPageWriter{bytes:0};
 let fault=writer.bytes(&source).unwrap_err();assert_eq!(fault.code.0,"plugin.command-page-count");
 assert_eq!(source.reads.load(Ordering::Relaxed),0,"an impossible field must not read its source");
 assert_eq!(writer.bytes,0);
}
'''
if helper:
 cases=''.join('assert_eq!(command_field_fits('+str(row['written'])+','+str(row['length'])+'),'+str(row['fits']).lower()+');' for row in f['cases'])
 endrs=endrs.replace(' let source=Source', ' '+cases+' let source=Source')
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/field-preflight';out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=pre+method+endrs+helper,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=12)
print('extracted command field writer refused without source reads')
