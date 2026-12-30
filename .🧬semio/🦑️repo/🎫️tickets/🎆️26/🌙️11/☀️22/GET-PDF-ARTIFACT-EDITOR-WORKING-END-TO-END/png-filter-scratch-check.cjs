const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");
const {spawnSync}=require("node:child_process");
const {deflateSync,inflateSync}=require("node:zlib");
const [pixels,mode]=process.argv.slice(2);
const groups=[
  [path.join(pixels,"🧮️png-filters-and-samples/🦀️.rs"),["paeth","filter_row","choose_filter","accumulate_scores"]],
  [path.join(pixels,"📤️png-encoding-core/🦀️.rs"),["pack_idat"]]
];
const exact=groups.flatMap(([file,names])=>{
  const text=fs.readFileSync(file,"utf8");
  return names.map(name=>text.match(new RegExp("^(?:pub\\(super\\) )?fn "+name+"\\([\\s\\S]+?\\n\\}","m"))?.[0] ?? "");
}).join("\n");
function paeth(a,b,c) {
  const perfect=a+b-c;
  const [aDist,bDist,cDist]=[a,b,c].map(value=>Math.abs(value-perfect));
  return aDist<=bDist && aDist<=cDist ? a : bDist<=cDist ? b : c;
}
function reference(packed,width,height,bpp) {
  const stride=width*bpp;
  const output=[];
  for(let y=0;y<height;y++) {
    const row=packed.subarray(y*stride,(y+1)*stride), above=y===0 ? undefined : packed.subarray((y-1)*stride,y*stride);
    const candidates=Array.from({length:5},(_,filter)=>{
      const bytes=Array.from(row,(sample,x)=>{
        const left=x<bpp?0:row[x-bpp],up=above?.[x]??0,corner=x<bpp?0:above?.[x-bpp]??0;
        const predictors=[0,left,up,Math.trunc((left+up)/2),paeth(left,up,corner)];
        return (sample-predictors[filter]+256)%256;
      });
      return {filter,bytes,score:bytes.reduce((total,x)=>total+Math.min(x,256-x),0)};
    });
    const best=candidates.reduce((best,candidate)=>candidate.score<best.score?candidate:best);
    output.push(best.filter,...best.bytes);
  }
  return Buffer.from(output);
}
function input(row) {
  let seed=row.seed;
  return Buffer.from(Array.from({length:row.width*row.height*row.bpp},(_,index)=>{
    seed=(Math.imul(seed,1664525)+1013904223)>>>0;
    return index%13===0 ? seed>>>24 : index%17;
  }));
}
const fixtures=JSON.parse(fs.readFileSync(path.join(__dirname,"png-filter-scratch-fixtures.json"),"utf8"));
const output=path.join(__dirname,"🗑️generated");
const sourcePath=path.join(output,"png-filter-scratch-check.rs");
const binary=path.join(output,process.platform==="win32"?"png-filter-scratch-check.exe":"png-filter-scratch-check");
const cases=fixtures.map((row,index)=>{
  const packed=input(row),expected=reference(packed,row.width,row.height,row.bpp);
  assert.deepEqual(inflateSync(deflateSync(expected)),expected);
  fs.writeFileSync(path.join(output,"png-filter-input-"+index+".bin"),packed);
  fs.writeFileSync(path.join(output,"png-filter-expected-"+index+".bin"),expected);
  return 'check(' + [row.width,row.height,row.bpp].join(",") + ',include_bytes!("png-filter-input-'+index+'.bin"),include_bytes!("png-filter-expected-'+index+'.bin"))';
});
const runtime=[
'#![allow(dead_code)]',
'use std::alloc::{GlobalAlloc,Layout,System};',
'use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};',
'static REQUESTS: AtomicUsize=AtomicUsize::new(0);',
'struct Allocator; #[global_allocator] static ALLOCATOR: Allocator=Allocator;',
'unsafe impl GlobalAlloc for Allocator {',
'unsafe fn alloc(&self,l:Layout)->*mut u8 { REQUESTS.fetch_add(1,Relaxed); unsafe {System.alloc(l)} }',
'unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8 { REQUESTS.fetch_add(1,Relaxed); unsafe {System.alloc_zeroed(l)} }',
'unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 {REQUESTS.fetch_add(1,Relaxed); unsafe {System.realloc(p,l,n)} }',
'unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe {System.dealloc(p,l)}}',
'}',
'mod codec {',
'#[derive(Debug)] enum RasterError { Codec(String) }',
exact,
'pub fn check(width:u32,height:u32,bpp:usize,packed:&[u8],expected:&[u8])->usize {',
'let before=super::REQUESTS.load(super::Relaxed);',
mode==="--before"?'let result=pack_idat(width,height,if bpp==4{6}else{0},if bpp==4{8}else{16},packed,bpp);':'let result=pack_idat(width,height,if bpp==4{6}else{0},if bpp==4{8}else{16},packed,bpp).unwrap();',
'let allocations=super::REQUESTS.load(super::Relaxed)-before;',
'assert_eq!(result,expected); println!("{width}x{height} bpp={bpp} requested {allocations} allocations"); allocations',
'}',
'}',
'fn main(){ use codec::check;',
'let counts=['+cases.join(",")+'];',
mode==="--before"?'assert!(counts[0]>1000);':'assert_eq!(counts,[1,1,1,1,0]);',
'}'
].join("\n");
fs.writeFileSync(sourcePath,runtime);
const run=(exe,args)=>spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),0);
console.log("Rust adaptive PNG output matches independent scanlines and zlib for",fixtures.length,"fixtures.");
