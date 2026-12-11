const fs=require("fs"),p=require("path"),cp=require("child_process"),assert=require("assert");
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/";
const dir=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated";
fs.mkdirSync(dir,{recursive:true});let s=fs.readFileSync(base+"window-view.rs","utf8"),v=JSON.parse(fs.readFileSync(base+"metadata.json","utf8"));assert.notStrictEqual(v.view.windowId,"energy-window");let a=s.indexOf(" fn compare("),b=s.indexOf(" fn close_old(",a);assert(a>=0&&b>a);
let h=String.raw`
#![allow(dead_code)]
use std::{sync::Arc,mem::{size_of,ManuallyDrop}};
type OriginalTurnFailure=String;
struct StepContext<'a>{p:std::marker::PhantomData<&'a ()>}
fn paid(_: &mut StepContext<'_>,_:usize)->Result<bool,String>{Ok(true)}
#[derive(Default,Clone,Copy)] struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,depth:usize,release_bytes:usize}
mod metadata{use super::*;pub struct Control;impl Control{pub fn charge(&mut self,_:usize)->Result<(),String>{Ok(())}}
pub fn unit(_:RetirementDemand){} pub fn receive<F>(_:&mut StepContext<'_>,_:RetirementDemand,f:F)->Result<(),String> where F:FnOnce(&mut Control,())->Result<(),String>{f(&mut Control,())}}
mod semio_framework{pub mod manifest{pub struct ActionAddress{pub window_instance_id:String,pub window_kind_id:String,pub mode_id:String}}}
struct Window{id:String,window_kind_id:String} struct Utilities(Vec<(String,Option<String>)>);
impl Utilities{fn entry_at_rank(&self,i:usize)->Option<(&String,&Option<String>)>{self.0.get(i).map(|(k,v)|(k,v))}}
struct View{window_instances:Vec<Window>,active_utility_by_window_id:Utilities,window_id:Option<String>,active_window_kind_id:Option<String>,active_utility_id:Option<String>,active_mode_id:Option<String>,active_tool_id:Option<String>}
struct ActionMeta{view_state:Option<Arc<View>>} fn refusal(s:&str)->String{s.into()}
struct OriginalWindowViewBinding{source:Option<(usize,usize,usize,usize)>,window:usize,utility:usize,offset:usize,field:usize,phase:u8,new:ManuallyDrop<[Option<String>;3]>,old:ManuallyDrop<Option<[Option<String>;3]>>,mode_active:bool}
impl OriginalWindowViewBinding{
fn validate(&self,_:&StepContext<'_>)->Result<(),String>{Ok(())} fn ready(&self)->bool{self.phase==7}
fn close_old(&mut self,_:&mut StepContext<'_>)->Result<bool,String>{*self.old=None;Ok(true)}
`+s.slice(a,b)+String.raw`
}
fn run(u:Option<&str>,kind:&str)->Result<ActionMeta,String>{
let v=View{window_instances:vec![Window{id:"other-window".into(),window_kind_id:"other-main".into()},Window{id:"blueprint-window".into(),window_kind_id:"blueprint".into()}],active_utility_by_window_id:Utilities(vec![("other-window".into(),Some("stale".into())),("blueprint-window".into(),u.map(str::to_owned))]),window_id:Some("other-window".into()),active_window_kind_id:Some("other-main".into()),active_utility_id:Some("stale".into()),active_mode_id:Some("author".into()),active_tool_id:Some("select".into())};
let mut m=ActionMeta{view_state:Some(Arc::new(v))};let a=semio_framework::manifest::ActionAddress{window_instance_id:"blueprint-window".into(),window_kind_id:kind.into(),mode_id:"author".into()};
let mut b=OriginalWindowViewBinding{source:None,window:0,utility:0,offset:0,field:0,phase:0,new:ManuallyDrop::new(Default::default()),old:ManuallyDrop::new(None),mode_active:false};let mut c=StepContext{p:std::marker::PhantomData};
for _ in 0..100{if b.advance(&mut m,&a,&mut c)?{return Ok(m)}}Err("stalled".into())}
fn main(){for u in [Some("pan"),None]{let m=run(u,"blueprint").unwrap();let v=m.view_state.unwrap();assert_eq!(v.window_id.as_deref(),Some("blueprint-window"));assert_eq!(v.active_window_kind_id.as_deref(),Some("blueprint"));assert_eq!(v.active_utility_id.as_deref(),u);assert_eq!(v.active_tool_id.as_deref(),Some("select"));}assert!(run(Some("pan"),"foreign").err().unwrap().contains("foreign"));println!("actual-source projection: pan, disarm, foreign kind, and tool preservation passed");}
`;
let source=p.join(dir,"wgpu-window-projection-proof.rs"),bin=p.join(dir,"wgpu-window-projection-proof-bin");fs.writeFileSync(source,h);let tool=fs.readFileSync("rust-toolchain.toml","utf8").match(/channel = "([^"]+)"/)[1],d=fs.readdirSync(p.join(process.env.HOME,".rustup/toolchains")).filter(x=>x.startsWith(tool+"-"));assert.strictEqual(d.length,1);let rustc=p.join(process.env.HOME,".rustup/toolchains",d[0],"bin/rustc"),c=cp.spawnSync(rustc,["--edition=2021",source,"-o",bin],{encoding:"utf8"});process.stdout.write(c.stdout+c.stderr);if(c.status!==0)process.exit(c.status||1);let r=cp.spawnSync(p.resolve(bin),[],{encoding:"utf8"});process.stdout.write(r.stdout+r.stderr);if(r.status!==0)process.exit(r.status||1);fs.unlinkSync(source);fs.unlinkSync(bin);