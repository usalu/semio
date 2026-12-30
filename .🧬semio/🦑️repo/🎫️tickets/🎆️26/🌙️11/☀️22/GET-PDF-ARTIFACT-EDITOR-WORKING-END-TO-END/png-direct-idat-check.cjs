const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");
const {spawnSync}=require("node:child_process");
const {inflateSync}=require("node:zlib");
const [pixels,mode]=process.argv.slice(2);
const groups=[
  [path.join(pixels,"🧮️png-filters-and-samples/🦀️.rs"),["paeth","filter_row","choose_filter","accumulate_scores"]],
  [path.join(pixels,"📤️png-encoding-core/🦀️.rs"),["encode_png","encode_png_gray16","pack_idat","assemble_png"]],
  [path.join(pixels,"🧱️png-chunks-and-header/🦀️.rs"),["write_chunk","begin_chunk","finish_chunk"]]
];
const exact=groups.flatMap(([file,names])=>{
  const text=fs.readFileSync(file,"utf8");
  return names.map(name=>text.match(new RegExp("^(?:pub(?:\\(super\\))? )?fn "+name+"\\([\\s\\S]+?\\n\\}","m"))[0]);
}).join("\n");
const deflate=path.resolve(pixels,"🗜️deflate/🦀️.rs");
const fixtures=JSON.parse(fs.readFileSync(path.join(__dirname,"png-filter-scratch-fixtures.json"),"utf8")).filter(row=>row.width&&row.height);
const output=path.join(__dirname,"🗑️generated");
const sourcePath=path.join(output,"png-direct-idat-check.rs");
const binary=path.join(output,process.platform==="win32"?"png-direct-idat-check.exe":"png-direct-idat-check");
const targets=fixtures.map((row,index)=>{
  let state=row.seed;
  const bytes=Buffer.from(Array.from({length:row.width*row.height*row.bpp},(_,x)=>{
    state=(Math.imul(state,1664525)+1013904223)>>>0;
    return index===1||x%19!==0 ? state>>>24 : x%251;
  }));
  fs.writeFileSync(path.join(output,"png-direct-idat-input-"+index+".bin"),bytes);
  return {row,index,bytes,artifact:path.join(output,"png-direct-idat-"+(mode==="--before"?"old":"new")+"-"+index+".png")};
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
'#[path='+JSON.stringify(deflate)+'] mod deflate;',
'#[derive(Debug)] pub enum RasterError { Codec(String) }',
'pub struct RasterImage { pub width:u32,pub height:u32,pub pixels:Vec<u8> }',
'const PNG_SIGNATURE:[u8;8]=[137,80,78,71,13,10,26,10];',
'fn crc32(data:&[u8])->u32 { !data.iter().fold(u32::MAX,|crc,b|(0..8).fold(crc^*b as u32,|x,_| if x&1!=0 { (x>>1)^0xedb88320 } else {x>>1})) }',
exact,
'pub fn check(pixels:&[u8],width:u32,height:u32,bpp:usize,path:&str){',
'let image=RasterImage{width,height,pixels:pixels.to_vec()};',
'let samples=pixels.chunks_exact(2).map(|p|u16::from_be_bytes([p[0],p[1]])).collect::<Vec<_>>();',
'let before=super::REQUESTS.load(super::Relaxed);',
'let png=if bpp==4 {encode_png(&image)} else {encode_png_gray16(width,height,&samples)}.unwrap();',
'let allocations=super::REQUESTS.load(super::Relaxed)-before;',
'println!("{width}x{height} {bpp} channels bytes: {} output bytes, {allocations} allocations",png.len());',
'std::fs::write(path,png).unwrap();',
'} }',
'fn main(){',
...targets.map(({row,index,artifact})=>'codec::check(include_bytes!("png-direct-idat-input-'+index+'.bin"),'+[row.width,row.height,row.bpp].join(",")+','+JSON.stringify(path.resolve(artifact))+');'),
'}'
].join("\n");
fs.writeFileSync(sourcePath,runtime);
const run=(exe,args)=>spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),0);
function predictor(filter,left,up,corner) {
  const ideal=left+up-corner;
  const [a,b,c]=[left,up,corner].map(n=>Math.abs(n-ideal));
  return [0,left,up,(left+up)>>1,a<=b&&a<=c?left:b<=c?up:corner][filter];
}
function crc32(data) {
  let crc=-1;
  for (const byte of data) {
    crc ^= byte;
    for(let i=0;i<8;i++) crc=(crc>>>1)^((crc&1)?0xedb88320:0);
  }
  return (crc^(-1))>>>0;
}
for(const {row,index,bytes,artifact} of targets) {
  const png=fs.readFileSync(artifact);
  assert.deepEqual([...png.subarray(0,8)],[137,80,78,71,13,10,26,10]);
  assert.equal(png.readUInt32BE(16),row.width);
  assert.equal(png.readUInt32BE(20),row.height);
  assert.equal(png[24],row.bpp===4?8:16);
  assert.equal(png[25],row.bpp===4?6:0);
  let at=8;
  const data=[],kinds=[];
  while(at<png.length) {
    const length=png.readUInt32BE(at);
    const kind=png.toString("ascii",at+4,at+8);
    kinds.push(kind);
    assert.equal(png.readUInt32BE(at+8+length),crc32(png.subarray(at+4,at+8+length)));
    if(kind==="IDAT")data.push(png.subarray(at+8,at+8+length));
    at+=12+length;
  }
  assert.equal(at,png.length);
  assert.deepEqual(kinds,["IHDR","IDAT","IEND"]);
  const filtered=inflateSync(Buffer.concat(data)), stride=row.width*row.bpp;
  assert.equal(filtered.length,(stride+1)*row.height);
  const decoded=Buffer.alloc(bytes.length);
  for(let y=0;y<row.height;y++)for(let x=0;x<stride;x++){
    const index=y*stride+x, left=x<row.bpp?0:decoded[index-row.bpp], up=y===0?0:decoded[index-stride], corner=y===0||x<row.bpp?0:decoded[index-stride-row.bpp];
    decoded[index]=(filtered[y*(stride+1)+x+1]+predictor(filtered[y*(stride+1)],left,up,corner))%256;
  }
  assert.deepEqual(decoded,bytes);
  if(mode!=="--before") assert.deepEqual(png,fs.readFileSync(path.join(output,"png-direct-idat-old-"+index+".png")));
}
console.log("Independent zlib unpack and PNG checksum check passed",targets.length,"PNG fixtures.");
