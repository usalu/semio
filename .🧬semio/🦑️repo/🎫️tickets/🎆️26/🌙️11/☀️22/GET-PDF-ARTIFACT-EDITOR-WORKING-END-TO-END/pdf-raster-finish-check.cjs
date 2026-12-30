const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");
const {spawnSync}=require("node:child_process");
const {DatabaseSync}=require("node:sqlite");
const [page]=process.argv.slice(2);
const source=fs.readFileSync(path.join(page,"🖼️page-picture/🦀️.rs"),"utf8");
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,"pdf-raster-finish-fixtures.json"),"utf8"));
const db=new DatabaseSync(":memory:");
const quantize=db.prepare("SELECT cast(max(0,min(255,round(? * 255 / ?) * ?)) as integer) AS byte");
for(const row of fixture){
    const rgba=row.step>0?row.pixels.flatMap((rgb,index)=>{
        const x=index%row.width,y=Math.floor(index/row.width);
        const color=row.border&&(x===0||y===0||x+1===row.width||y+1===row.height)?row.border:rgb;
        return [...color.map(value=>quantize.get(value,row.step,row.step).byte),255];
    }):null;
    assert.deepEqual(rgba,row.expected,row.name);
}
const finish=source.match(/^    pub fn finish\(self, step: f64\) -> Option<semio_framework_pixels::RasterImage> \{[\s\S]+?\n    \}/m)?.[0];
assert.ok(finish,"Raster finishing must return allocation refusal");
const finishPlan=source.match(/^pub struct PageRasterFinish[\s\S]+?^impl PageRasterFinish[\s\S]+?^}/m)?.[0];
const finishBirth=source.match(/^    pub fn begin_finish\([\s\S]+?^    }/m)?.[0];
assert.ok(finishPlan&&finishBirth,"RGBA conversion must have a resumable owner");
const num=n=>Number.isInteger(n)?n+".0":String(n);
const code=[
'use std::alloc::{GlobalAlloc,Layout,System};',
'use std::sync::atomic::{AtomicBool,Ordering::Relaxed};',
'static DENY: AtomicBool = AtomicBool::new(false);',
'struct Allocator;',
'#[global_allocator] static ALLOCATOR: Allocator = Allocator;',
'unsafe impl GlobalAlloc for Allocator {',
'unsafe fn alloc(&self,l:Layout)->*mut u8 { if DENY.swap(false,Relaxed) { std::ptr::null_mut() } else { unsafe{System.alloc(l)} } }',
'unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8 { if DENY.swap(false,Relaxed) { std::ptr::null_mut() } else { unsafe{System.alloc_zeroed(l)} } }',
'unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}',
'}',
'mod semio_framework_pixels { pub struct RasterImage { pub width:u32,pub height:u32,pub pixels:Vec<u8> } }',
'struct Picture { width:usize,height:usize,pixels:Vec<[f64;3]> }',
'struct PageRaster { picture:Picture,border:Option<[f64;3]> }',
finishPlan,'impl PageRaster {',finish,finishBirth,'}',
'fn main(){',
...fixture.map(row=>'let raster=PageRaster{picture:Picture{width:'+row.width+',height:'+row.height+',pixels:vec!['
  +row.pixels.map(rgb=>'['+rgb.map(num)+']')+']},border:'+(row.border?'Some(['+row.border.map(num)+'])':'None')
  +'}; let result=raster.finish('+num(row.step)+'); '+(row.expected
  ? 'let image=result.unwrap(); assert_eq!((image.width,image.height),('+row.width+','+row.height+')); assert_eq!(image.pixels,['+row.expected+']);'
  : 'assert!(result.is_none());')),
'let raster=PageRaster{picture:Picture{width:3,height:3,pixels:vec![[1.0;3];9]},border:None};',
'DENY.store(true,Relaxed); assert!(raster.finish(1.0).is_none()); assert!(!DENY.load(Relaxed));',
'let raster=|| PageRaster{picture:Picture{width:3,height:3,pixels:vec![[0.8,0.6,0.1];9]},border:Some([0.75,0.75,0.78])};',
'let expected=raster().finish(8.0).unwrap().pixels;',
'for budget in [1,2,4,9,usize::MAX] {',
'let mut finish=raster().begin_finish(8.0).unwrap();',
'assert!(!finish.advance(0)); assert_eq!(finish.pixels.len(),0);',
'while !finish.advance(budget) {}',
'assert!(finish.advance(1)); assert_eq!(finish.into_image().unwrap().pixels,expected);',
'}',
'let mut partial=raster().begin_finish(8.0).unwrap(); assert!(!partial.advance(1)); assert_eq!(partial.pixels.len(),4); assert!(partial.into_image().is_none());',
'}'
].join("\n");
const output=path.join(__dirname,"🗑️generated");
const sourcePath=path.join(output,"pdf-raster-finish-check.rs");
const binary=path.join(output,process.platform==="win32"?"pdf-raster-finish-check.exe":"pdf-raster-finish-check");
fs.writeFileSync(sourcePath,code);
const run=(exe,args)=>spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),0);
console.log("Exact Rust conversion and SQLite quantization passed",fixture.length,"fixtures and forced allocation refusal.");
