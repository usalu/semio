const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{inflateSync}=require("node:zlib");
const root=__dirname, product=process.argv[2],gen=p.join(root,"🗑️generated"),lit=JSON.stringify;
const encode=f.readFileSync(p.join(product,"📷️png/✍️encode/🦀️.rs"),"utf8");
const framing=f.readFileSync(p.join(product,"🧱️png-chunks-and-header/🦀️.rs"),"utf8");
const pick=(src,name)=>src.match(new RegExp("^    pub fn "+name+"\\([\\s\\S]+?\\n    \\}","m"))[0];
const bytes=p.join(gen,"png-step-allocated-output.bin");
const native=[
"#![allow(dead_code)] use std::{alloc::{GlobalAlloc, Layout,System},hash::{DefaultHasher,Hasher},sync::atomic::{AtomicUsize,Ordering::Relaxed}};",
"static MAXIMUM:AtomicUsize=AtomicUsize::new(0); struct Allocation; #[global_allocator] static ALLOCATION:Allocation=Allocation;",
"fn denied(len:usize)->bool{let n=MAXIMUM.load(Relaxed);n!=0&&len>n}",
"unsafe impl GlobalAlloc for Allocation{unsafe fn alloc(&self,l:Layout)->*mut u8{if denied(l.size()){std::ptr::null_mut()}else{unsafe {System.alloc(l)}}}unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if denied(n){std::ptr::null_mut()}else{unsafe {System.realloc(p,l,n)}}}unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}}",
"mod component {",
"#[path="+lit(p.resolve(product,"🗜️deflate/🦀️.rs"))+"] pub mod deflate;",
"fn crc32(data:&[u8])->u32 { !data.iter().fold(u32::MAX,|crc,b|(0..8).fold(crc^*b as u32,|x,_| if x&1!=0 { (x>>1)^0xedb88320 } else {x>>1})) }",
...["begin_chunk","finish_chunk","write_chunk"].map(n=>framing.match(new RegExp("^pub\\(super\\) fn "+n+"\\([\\s\\S]+?\\n\\}","m"))[0]),"use super::*;",
"use self::deflate::{ZlibEncodeCursor,ZLIB_ENCODE_BLOCK};",
"struct Raster{width:u32,pixels:Vec<u8>} impl Raster{fn raster(&self)->&Self{self}}",
"#[derive(Debug,PartialEq,Eq)] enum PixelEditError{Cancelled,Incomplete,Invalid(&'static str)}",
"struct PixelProgress{completed:usize,total:usize,done:bool}",
"struct PngEncodeJob{image:Raster,bytes:Vec<u8>,encoder:ZlibEncodeCursor,hasher:DefaultHasher,cursor:usize,total:usize,cancelled:bool,maximum_bytes:usize}",
"impl PngEncodeJob{"+["advance","progress","result"].map(n=>pick(encode,n)).join("\n")+"}",
"fn fixture()->PngEncodeJob {let mut s=31u32;let pixels=(0..64*64*4).map(|_|{s=s.wrapping_mul(1664525).wrapping_add(1013904223);(s>>24) as u8}).collect();PngEncodeJob{image:Raster{width:64,pixels},bytes:Vec::new(),encoder:ZlibEncodeCursor::new(),hasher:DefaultHasher::new(),cursor:0,total:64*(64*4+1),cancelled:false,maximum_bytes:40_000}}",
"pub fn run(){let mut error=fixture();MAXIMUM.store(512,Relaxed);let fault=error.advance();MAXIMUM.store(0,Relaxed);assert_eq!(fault.err(),Some(PixelEditError::Invalid(\"PNG output buffer could not be allocated\")));assert!(error.bytes.is_empty());assert_eq!(error.advance().err(),Some(PixelEditError::Cancelled));assert_eq!(error.result().err(),Some(PixelEditError::Cancelled));",
"let mut valid=fixture();while !valid.advance().unwrap().done {} std::fs::write("+lit(p.resolve(bytes))+",valid.result().unwrap()).unwrap();}", "}", "fn main(){component::run();}",
].join("\n");
const src=p.join(gen,"png-step-allocated-output.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,native);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
const encoded=f.readFileSync(bytes),stream=[];for(let i=0;i<encoded.length;){const n=encoded.readUInt32BE(i);const type=encoded.toString("ascii",i+4,i+8);if(type==="IDAT")stream.push(encoded.subarray(i+8,i+8+n));i+=12+n;}
let s=31;const expected=Buffer.from(Array.from({length:64*257},(_,i)=>{if(i%257===0)return 0;s=(Math.imul(s,1664525)+1013904223)>>>0;return s>>>24;}));
a.deepEqual(inflateSync(Buffer.concat(stream)),expected);
console.log("Actual stream step discards a refused IDAT and retires, and Node independently decoded",stream.length,"valid IDATs");
