from pathlib import Path
import json,subprocess,tempfile
root=Path.cwd();base=root/"🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress";fixture=json.loads((base/"🧪️tests/🧫️fixtures/🧩️incremental-page/📏️fixed-retirement.json").read_text())
sources=[("paged",base/"🗃️page-set-and-reader-behavior/🦀️.rs","pub fn release_front_page("),("pages",base/"🗃️page-set-and-reader-behavior/📥️owned-page/🦀️.rs","pub fn close_step("),("envelopes",base/"📨️envelope-and-rejection-behavior/🦀️.rs","pub fn close_step("),("driver",base/"🚚️batch-driver-behavior/🦀️.rs","pub fn close_step(")]
for name,path,signature in sources:
 s=path.read_text();i=s.index(signature);start=s.index('{',i);depth=0
 for end in range(start,len(s)):
  depth+=(s[end]=='{')-(s[end]=='}')
  if depth==0:break
 body=s[i:end+1]
 old='if page_len > maximum_bytes' in body or 'if length > maximum_bytes' in body
 new='if COMMAND_PAGE_MAXIMUM_BYTES > maximum_bytes' in body
 print(name, 'logical-only' if old else 'physical-gated' if new else 'unknown')
 if not (old or new):raise SystemExit('unexpected source frontier')
print('independent fixture:',[(n,n<=fixture['deniedRelease'],fixture['pageBytes']<=fixture['deniedRelease']) for n in fixture['logicalLengths']])

text=sources[0][1].read_text();i=text.index(sources[0][2]);start=text.index('{',i);depth=0
for end in range(start,len(text)):
 depth+=(text[end]=='{')-(text[end]=='}')
 if depth==0:break
method=text[i:end+1]
code=r'''use std::collections::VecDeque;
const COMMAND_PAGE_MAXIMUM_BYTES:usize=4096;
struct FixedCommandPage { bytes:Box<[u8;COMMAND_PAGE_MAXIMUM_BYTES]>, len:usize }
impl FixedCommandPage { fn len(&self)->usize { self.len } }
struct PagedCommand { pages:VecDeque<FixedCommandPage>, byte_len:usize }
impl PagedCommand { METHOD }
fn main(){ for n in [1,123,4096] { let mut c=PagedCommand{pages:VecDeque::from([FixedCommandPage{bytes:Box::new([0;4096]),len:n}]),byte_len:n};let result=c.release_front_page(4095);if result.is_some(){println!("RED: logical length {n} released with physical grant 4095");std::process::exit(1)} assert_eq!(c.byte_len,n);assert_eq!(c.release_front_page(4096),Some((true,n)));assert_eq!(c.byte_len,0); } println!("GREEN: fixed physical grant and logical credit"); }
'''.replace('METHOD',method)
out=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28";out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(dir=out) as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(code);subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2024','-A','dead_code',str(src),'-o',str(exe)],check=True,timeout=12);r=subprocess.run([str(exe)],capture_output=True,text=True,timeout=5);print(r.stdout.strip());print('hunk exit',r.returncode)

methods={}
for name,path,signature in sources:
 text=path.read_text();i=text.index(signature);start=text.index('{',i);depth=0
 for end in range(start,len(text)):
  depth+=(text[end]=='{')-(text[end]=='}')
  if depth==0:break
 methods[name]=text[i:end+1]
code=r'''use std::collections::VecDeque;
const COMMAND_PAGE_MAXIMUM_BYTES:usize=4096;
struct FixedCommandPage { bytes:Box<[u8;4096]>, len:usize }
impl FixedCommandPage { fn len(&self)->usize { self.len } }
fn page(len:usize)->FixedCommandPage { FixedCommandPage{bytes:Box::new([0;4096]),len} }
struct PagedCommand { pages:VecDeque<FixedCommandPage>, byte_len:usize }
impl PagedCommand { PAGED }
struct CommandPageSet { pages:VecDeque<FixedCommandPage>, byte_len:usize }
impl CommandPageSet { PAGES }
struct Command {remaining_pages:u32}
struct CommandEnvelopeSet { commands:VecDeque<Command>, page_storage:VecDeque<FixedCommandPage>, pages:usize, bytes:usize }
impl CommandEnvelopeSet { ENVELOPES }
struct Batch {commands:VecDeque<Command>,pages:VecDeque<FixedCommandPage>,bytes:usize}
impl Batch {fn terminal_is_empty(&self)->bool { self.commands.is_empty() && self.pages.is_empty() && self.bytes==0 }}
struct CommandBatchDriver {batch:Batch,command_index:u32,page_index:u32,admitted_page_count:u32,admitted_kind:u8,waiting:bool}
impl CommandBatchDriver { DRIVER }
fn main(){
 let mut pages=CommandPageSet{pages:VecDeque::from([page(4096),page(3)]),byte_len:4099};
 assert_eq!(pages.close_step(4096),(false,4096)); assert_eq!(pages.byte_len,3); assert_eq!(pages.close_step(4095),(false,0)); assert_eq!(pages.close_step(4096),(true,3)); assert_eq!(pages.byte_len,0);
 let mut env=CommandEnvelopeSet{commands:VecDeque::from([Command{remaining_pages:2}]),page_storage:VecDeque::from([page(4096),page(3)]),pages:2,bytes:4099};
 assert_eq!(env.close_step(4096),(false,4096));assert_eq!(env.close_step(4095),(false,0));assert_eq!(env.close_step(4096),(true,3));assert_eq!((env.bytes,env.pages),(0,0));
 let mut d=CommandBatchDriver{batch:Batch{commands:VecDeque::from([Command{remaining_pages:2}]),pages:VecDeque::from([page(4096),page(3)]),bytes:4099},command_index:0,page_index:0,admitted_page_count:0,admitted_kind:0,waiting:false};
 assert_eq!(d.close_step(4096),(false,4096));assert_eq!(d.close_step(4095),(false,0));assert_eq!(d.close_step(4096),(true,3));assert_eq!(d.close_step(0),(true,0));assert_eq!(d.batch.bytes,0);
 println!("GREEN: extracted page-set, envelope and driver close exact multi-page credit");
}
'''
for name in ['paged','pages','envelopes','driver']:code=code.replace(name.upper(),methods[name])
with tempfile.TemporaryDirectory(dir=out) as d:
 src=Path(d)/'multi.rs';exe=Path(d)/'multi';src.write_text(code);subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2024','-A','dead_code',str(src),'-o',str(exe)],check=True,timeout=12);subprocess.run([str(exe)],check=True,timeout=5)
