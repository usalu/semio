from pathlib import Path
import json,subprocess
root=Path.cwd()
decoder=root/'🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧩️command-decode/🎟️original'
fixture=json.loads((decoder/'🧪️tests/📏️paged-parent-retirement.json').read_text())
source=(root/'🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🎟️source-reader/🦀️.rs').read_text()
start=source.index('pub fn release_consumed_source_step(')
end=source.index('\n }',start)+3
method=source[start:end]
prefix='''use std::mem::size_of;
use std::collections::VecDeque;
const COMMAND_PAGE_MAXIMUM_BYTES:usize=4096;
#[derive(Clone,Copy,Default)] struct Grant{copy:usize,release:usize,depth:usize}
#[derive(Default)] struct Demand{copy_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Default)] struct Progress{copied_items:usize,copied_bytes:usize,released_bytes:usize}
enum Step{Progress(Progress),Complete(Progress)}
struct Turn<T>{result:Result<T,()>,work:u64}
fn waiting()->Turn<Step>{Turn{result:Ok(Step::Progress(Progress::default())),work:0}}
fn complete(p:Progress,w:u64)->Turn<Step>{Turn{result:Ok(Step::Complete(p)),work:w}}
fn refused(_: &'static str)->Turn<Step>{Turn{result:Err(()),work:0}}
fn retained_clone_grant_admits(g:Grant,d:Demand)->bool{g.copy>=d.copy_bytes&&g.release>=d.release_bytes&&g.depth>=d.depth}
struct FixedCommandPage(Vec<u8>);
impl FixedCommandPage{fn len(&self)->usize{self.0.len()}}
struct Command{pages:VecDeque<FixedCommandPage>,byte_len:usize}
struct PagedCommandReader{command:Command,offset:usize}
'''
checks=f'''
fn main(){{
 let mut r=PagedCommandReader{{command:Command{{pages:VecDeque::from([FixedCommandPage(vec![0;{fixture["commandPageBytes"]}])]),byte_len:{fixture["commandPageBytes"]}}},offset:{fixture["commandPageBytes"]}}};
 let narrow=Grant{{copy:65536,release:{fixture["deniedRelease"]},depth:3}};
 let wide=Grant{{release:{fixture["admittedRelease"]},..narrow}};
 for _ in 0..3 {{let t=r.release_consumed_source_step(narrow,1);assert!(matches!(t.result,Ok(Step::Progress(_))));assert_eq!(t.work,0);assert_eq!(r.command.pages.len(),1);}}
 let t=r.release_consumed_source_step(wide,1);
 match t.result{{Ok(Step::Complete(p))=>assert_eq!(p.released_bytes,{fixture["commandPageBytes"]}),_=>panic!("expected funded completion")}}
 assert_eq!(r.command.pages.len(),0);assert_eq!(r.command.byte_len,0);assert_eq!(r.offset,0);
}}
'''
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/paged-source-release'
out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=prefix+'impl PagedCommandReader{'+method+'}'+checks,text=True,check=True,timeout=12)
subprocess.run([str(out/'check')],check=True,timeout=12)
print('extracted source-page release: denied then paid, passed (mocked reader and grant)')
