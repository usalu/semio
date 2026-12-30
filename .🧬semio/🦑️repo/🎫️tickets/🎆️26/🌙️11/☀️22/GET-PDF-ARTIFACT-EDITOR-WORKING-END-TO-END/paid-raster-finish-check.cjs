const fs=require("node:fs"),path=require("node:path"),assert=require("node:assert/strict"),cp=require("node:child_process");
const {DatabaseSync}=require("node:sqlite");
const ticket=__dirname, product="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs";
const source=fs.readFileSync(product,"utf8"), rows=JSON.parse(fs.readFileSync(path.join(ticket,"pdf-raster-finish-fixtures.json"),"utf8"));
const db=new DatabaseSync(":memory:"),sql=db.prepare("SELECT CAST(max(0,min(255,round(? * 255 / ?) * ?)) AS INTEGER) AS byte");
for(const r of rows){const oracle=r.step>0?r.pixels.flatMap((c,i)=>{const x=i%r.width,y=Math.floor(i/r.width);const rgb=r.border&&(x===0||y===0||x+1===r.width||y+1===r.height)?r.border:c;return [...rgb.map(v=>sql.get(v,r.step,r.step).byte),255]}):null;assert.deepEqual(oracle,r.expected,r.name)}
let state=420531;
function random(){state=(Math.imul(state,1664525)+1013904223)>>>0;return state/4294967296}
for(let n=0;n<64;n++){
 const width=1+Math.floor(random()*5),height=1+Math.floor(random()*5),step=[0.5,1,2,8,16][Math.floor(random()*5)];
 const pixels=Array.from({length:width*height},()=>Array.from({length:3},()=>Math.round((random()*2-0.5)*10000)/10000));
 const border=random()<0.5?null:Array.from({length:3},()=>Math.round(random()*10000)/10000);
 const expected=pixels.flatMap((rgb,i)=>{const x=i%width,y=Math.floor(i/width);const color=border&&(x===0||y===0||x+1===width||y+1===height)?border:rgb;return [...color.map(v=>sql.get(v,step,step).byte),255]});
 rows.push({name:`random-${n}`,width,height,step,pixels,border,expected});
}
const old=source.match(/^pub struct PageRasterFinish[\s\S]+?^impl PageRasterFinish[\s\S]+?^}/m)?.[0],birth=source.match(/^    pub fn begin_finish\([\s\S]+?^    }/m)?.[0];assert(old&&birth,"live baseline changed");
const candidate=fs.readFileSync(path.join(ticket,"page-raster-finish-paid.rs"),"utf8").replace(/^\/\/!.*\n/,"");
const prefix=String.raw`#![allow(dead_code,unused_imports,private_interfaces)]
extern crate self as semio_framework_value;
extern crate self as semio_framework_pixels;
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicBool,Ordering};
static DENY:AtomicBool=AtomicBool::new(false);struct Allocator;
#[global_allocator] static ALLOCATOR:Allocator=Allocator;
unsafe impl GlobalAlloc for Allocator{unsafe fn alloc(&self,l:Layout)->*mut u8{if DENY.swap(false,Ordering::SeqCst){std::ptr::null_mut()}else{unsafe{System.alloc(l)}}}unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}}
#[derive(Default,Debug)] pub struct RasterImage{pub width:u32,pub height:u32,pub pixels:Vec<u8>}
#[derive(Clone,Copy,Debug,Default)] pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,Default)] pub struct Grant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Debug)] pub struct ValueError; pub enum ValueRefusalKind{InvalidValue,WorkLimit,AllocationFailed} impl ValueError{pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self}}
pub mod retained_clone{#[derive(Clone,Copy,Debug,Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}}
pub struct RetainedAllocationEffect<'a>{g:Grant,remaining:u64,work:u64,deny_work:bool,actual:&'a mut Option<usize>}
impl RetainedAllocationEffect<'_>{pub fn grant(&self)->Grant{self.g}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}pub fn funds(&self,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(self.g.maximum_items>0&&self.g.maximum_copy_bytes>=d.copy_bytes&&self.g.maximum_capacity_bytes>=d.capacity_bytes&&self.g.maximum_release_bytes>=d.release_bytes&&self.g.maximum_depth>=d.depth&&self.remaining>=w)}pub fn performed(&mut self,w:u64)->Result<bool,ValueError>{if self.remaining<w{return Ok(false)}self.remaining-=w;self.work+=w;Ok(!self.deny_work)}pub fn actual(&mut self)->&mut Option<usize>{self.actual}}
struct Picture{width:usize,height:usize,pixels:Vec<[f64;3]>}struct PageRaster{picture:Picture,border:Option<[f64;3]>}
fn full()->Grant{Grant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:8}}
fn turn<T>(g:Grant,fuel:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->(T,u64,Option<usize>){let mut actual=None;let mut e=RetainedAllocationEffect{g,remaining:fuel,work:0,deny_work:false,actual:&mut actual};let result=f(&mut e);(result,e.work,actual)}
mod old { use crate::semio_framework_pixels;struct Picture{width:usize,height:usize,pixels:Vec<[f64;3]>}pub struct PageRaster{picture:Picture,border:Option<[f64;3]>} REPLACE_OLD impl PageRaster{REPLACE_BIRTH} pub fn run(w:usize,h:usize,pixels:Vec<[f64;3]>,border:Option<[f64;3]>,step:f64)->Option<Vec<u8>>{let raster=PageRaster{picture:Picture{width:w,height:h,pixels},border};let mut finish=raster.begin_finish(step)?;finish.advance(usize::MAX);Some(finish.into_image()?.pixels)} }
`;
let stub=prefix.replace("REPLACE_OLD",old).replace("REPLACE_BIRTH",birth);
const num=n=>Number.isInteger(n)?n+".0":String(n);
const fixtures=rows.filter(r=>r.expected).map(r=>{
 const pixels="vec!["+r.pixels.map(x=>"["+x.map(num).join(",")+"]").join(",")+"]";
 const border=r.border?"Some(["+r.border.map(num).join(",")+"])​":"None";
 const b=border.replace("\u200b","");
 return `check_fixture(${r.width},${r.height},${pixels},${b},${num(r.step)},&[${r.expected.join(",")}]);`;
}).join("\n");
const suffix=String.raw`
fn check_fixture(w:usize,h:usize,input:Vec<[f64;3]>,border:Option<[f64;3]>,level:f64,expected:&[u8]){
 let old=old::run(w,h,input.clone(),border,level).unwrap();assert_eq!(old,expected);
 for budget in [1,2,4,usize::MAX]{let mut source=Some(PageRaster{picture:Picture{width:w,height:h,pixels:input.clone()},border});let source_pointer=source.as_ref().unwrap().picture.pixels.as_ptr();let mut owner=None;let(born,work,actual)=turn(full(),1,|e|PaidFinish::birth(&mut source,&mut owner,level,false,e));let progress=born.unwrap().unwrap();assert_eq!(work,1);assert_eq!(actual,Some(input.len()*4));assert_eq!(progress.retained_capacity_bytes,input.len()*4);assert!(source.is_none());let mut owner=owner.unwrap();assert_eq!(owner.input.as_ptr(),source_pointer);let initial_output=owner.pixels.as_ptr();let initial_capacity=owner.pixels.capacity();assert_eq!(owner.advance(0,false,&mut RetainedAllocationEffect{g:full(),remaining:1,work:0,deny_work:false,actual:&mut None}).unwrap().is_none(),true);
 while !owner.is_complete(){let(r,spent,_)=turn(full(),budget.min(u64::MAX as usize) as u64,|e|owner.advance(budget,false,e));let p=r.unwrap().unwrap();assert_eq!(p.copied_bytes as u64,4*spent);assert_eq!(owner.pixels.as_ptr(),initial_output);assert_eq!(owner.pixels.capacity(),initial_capacity);}
 let input_pointer=owner.input.as_ptr();let out_pointer=owner.pixels.as_ptr();let mut result=None;let mut short=full();short.maximum_copy_bytes=PaidFinish::handoff_demand().copy_bytes-1;assert!(turn(short,1,|e|owner.handoff(&mut result,false,e)).0.unwrap().is_none());assert_eq!(owner.pixels.as_ptr(),out_pointer);assert!(turn(full(),1,|e|owner.handoff(&mut result,true,e)).0.is_err());assert!(result.is_none());let(receipt,spent,_)=turn(full(),1,|e|owner.handoff(&mut result,false,e));assert!(receipt.unwrap().is_some());assert_eq!(spent,1);let image=result.unwrap();assert_eq!(image.pixels.as_ptr(),out_pointer);assert_eq!(image.pixels,expected);assert_eq!(owner.input.as_ptr(),input_pointer);assert!(turn(full(),1,|e|owner.handoff(&mut None,false,e)).0.is_err()); }
}
fn main(){
 REPLACE_FIXTURES
 let make=||PageRaster{picture:Picture{width:3,height:3,pixels:vec![[0.8,0.6,0.1];9]},border:None};
 let mut source=Some(make());let ptr=source.as_ref().unwrap().picture.pixels.as_ptr();let demand=PaidFinish::birth_demand(source.as_ref().unwrap()).unwrap();let mut output=None;
 for g in [Grant{maximum_items:0,..full()},Grant{maximum_copy_bytes:demand.copy_bytes-1,..full()},Grant{maximum_capacity_bytes:demand.capacity_bytes-1,..full()},Grant{maximum_depth:0,..full()}]{let(r,w,_)=turn(g,1,|e|PaidFinish::birth(&mut source,&mut output,1.0,false,e));assert!(r.unwrap().is_none());assert_eq!(w,0);assert_eq!(source.as_ref().unwrap().picture.pixels.as_ptr(),ptr);}
 assert!(turn(full(),1,|e|PaidFinish::birth(&mut source,&mut output,1.0,true,e)).0.is_err());assert_eq!(source.as_ref().unwrap().picture.pixels.as_ptr(),ptr);
 for level in [0.0,-1.0,f64::NAN,f64::INFINITY]{let(r,w,_)=turn(full(),1,|e|PaidFinish::birth(&mut source,&mut output,level,false,e));assert!(r.is_err());assert_eq!(w,0);assert_eq!(source.as_ref().unwrap().picture.pixels.as_ptr(),ptr);assert!(output.is_none());}
 DENY.store(true,Ordering::SeqCst);let(r,w,actual)=turn(full(),1,|e|PaidFinish::birth(&mut source,&mut output,1.0,false,e));assert!(r.is_err());assert_eq!(w,1);assert_eq!(actual,Some(0));assert_eq!(source.as_ref().unwrap().picture.pixels.as_ptr(),ptr);assert!(output.is_none());assert!(!DENY.load(Ordering::SeqCst));
 let(r,_,_)=turn(full(),1,|e|PaidFinish::birth(&mut source,&mut output,1.0,false,e));assert!(r.unwrap().is_some());let mut owner=output.unwrap();let input=owner.input.as_ptr();let prior=owner.pixels.len();
 assert!(turn(full(),1,|e|owner.advance(1,true,e)).0.is_err());assert_eq!(owner.index,0);assert_eq!(owner.pixels.len(),prior);assert_eq!(owner.input.as_ptr(),input);
 let short=Grant{maximum_copy_bytes:3,..full()};let(r,w,_)=turn(short,10,|e|owner.advance(1,false,e));assert!(r.unwrap().is_none());assert_eq!(w,0);assert_eq!(owner.index,0);
 assert!(turn(full(),1,|e|owner.handoff(&mut None,false,e)).0.is_err());
 let mut actual=None;let mut refusing=RetainedAllocationEffect{g:full(),remaining:1,work:0,deny_work:true,actual:&mut actual};assert!(owner.advance(1,false,&mut refusing).is_err());assert_eq!(refusing.work,1);assert_eq!(owner.index,0);assert_eq!(owner.input.as_ptr(),input);
 let mut other=Some(make());let other_ptr=other.as_ref().unwrap().picture.pixels.as_ptr();let mut occupied=Some(owner);assert!(turn(full(),1,|e|PaidFinish::birth(&mut other,&mut occupied,1.0,false,e)).0.is_err());assert_eq!(other.as_ref().unwrap().picture.pixels.as_ptr(),other_ptr);
 let mut vacant=None;let mut occupied_marker=Some(7);let mut e=RetainedAllocationEffect{g:full(),remaining:1,work:0,deny_work:false,actual:&mut occupied_marker};assert!(PaidFinish::birth(&mut other,&mut vacant,1.0,false,&mut e).is_err());assert_eq!(e.work,0);assert_eq!(other.as_ref().unwrap().picture.pixels.as_ptr(),other_ptr);assert!(vacant.is_none());
}
`.replace("REPLACE_FIXTURES",fixtures);
const out=path.join(ticket,"🗑️generated","paid-raster-finish-check");fs.mkdirSync(out,{recursive:true});try{const file=path.join(out,"main.rs"),bin=path.join(out,"test");fs.writeFileSync(file,stub+candidate.replace("use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError,ValueRefusalKind};","")+suffix);let r=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition","2021",file,"-o",bin],{encoding:"utf8"});process.stdout.write(r.stdout);process.stderr.write(r.stderr);if(r.status!==0)throw Error("rustc failed");r=cp.spawnSync(bin,[],{encoding:"utf8"});process.stdout.write(r.stdout);process.stderr.write(r.stderr);if(r.status!==0)throw Error("witness failed");console.log(`Paid candidate matches live old code and SQLite across ${rows.length-1} fixtures; grant, cancellation, refusal, pointer and one-shot controls pass.`)}finally{fs.rmSync(out,{recursive:true,force:true})}
