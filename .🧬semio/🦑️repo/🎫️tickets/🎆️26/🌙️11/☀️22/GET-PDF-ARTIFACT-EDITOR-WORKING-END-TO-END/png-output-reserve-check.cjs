const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite"),{inflateSync}=require("node:zlib");
const root=__dirname, product=process.argv[2];const png=f.readFileSync(p.join(product,"📤️png-encoding-core/🦀️.rs"),"utf8");
const framing=f.readFileSync(p.join(product,"🧱️png-chunks-and-header/🦀️.rs"),"utf8");
const pick=(src,name)=>src.match(new RegExp("^(?:pub\\(super\\) )?fn "+name+"\\([\\s\\S]+?\\n\\}","m"))[0];
const assemble=pick(png,"assemble_png"),fallible=assemble.includes("-> Result");
const cases=JSON.parse(f.readFileSync(p.join(root,"png-output-reserve-cases.json"),"utf8"));
const db=new DatabaseSync(":memory:");const check=db.prepare("select ?=0 as passes");for(const r of cases)a.equal(Boolean(check.get(r.cap).passes),r.expect,r.name);db.close();
const lit=JSON.stringify, artifact=p.join(root,"🗑️generated","png-output-reserve-witness.png"), runtime=[
"#![allow(dead_code)] use std::alloc::{GlobalAlloc, Layout,System}; use std::sync::atomic::{AtomicIsize,Ordering::Relaxed};",
"static DENY:AtomicIsize=AtomicIsize::new(0); struct Allocation; #[global_allocator] static ALLOCATION:Allocation=Allocation;",
"fn denied(len:usize)->bool{let n=DENY.load(Relaxed);(n>0&&len==n as usize)||(n<0&&len>(-n) as usize)}",
"unsafe impl GlobalAlloc for Allocation{unsafe fn alloc(&self,l:Layout)->*mut u8{if denied(l.size()){std::ptr::null_mut()}else{unsafe {System.alloc(l)}}}unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if denied(n){std::ptr::null_mut()}else{unsafe {System.realloc(p,l,n)}}}unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}}",
"mod codec { #[derive(Debug)] pub enum RasterError{Codec(String)} const PNG_SIGNATURE:[u8;8]=[137,80,78,71,13,10,26,10];",
"#[path="+lit(p.resolve(product,"🗜️deflate/🦀️.rs"))+"] mod deflate;",
"fn crc32(data:&[u8])->u32 { !data.iter().fold(u32::MAX,|crc,b|(0..8).fold(crc^*b as u32,|x,_| if x&1!=0 { (x>>1)^0xedb88320 } else {x>>1})) }",
...["begin_chunk","finish_chunk","write_chunk"].map(n=>pick(framing,n)),assemble,
"pub fn run(w:u32,h:u32,cap:isize,name:&str,expect:bool){let mut s=31u32;let n=w as usize*4+1;let raw=(0..n*h as usize).map(|i|{s=s.wrapping_mul(1664525).wrapping_add(1013904223);if i%n==0{0}else{(s>>24) as u8}}).collect::<Vec<_>>();",
"super::DENY.store(cap,super::Relaxed);let result="+(fallible?"assemble_png(w,h,6,8,&raw)":"Ok::<Vec<u8>,RasterError>(assemble_png(w,h,6,8,&raw))")+";super::DENY.store(0,super::Relaxed);",
"assert_eq!(result.is_ok(),expect,\"{name}\");if let Ok(bytes)=result{std::fs::write("+lit(p.resolve(artifact))+",bytes).unwrap();}}}",
"fn main(){",...cases.map(r=>"codec::run("+[r.width,r.height,r.cap,lit(r.name),r.expect].join(",")+");"),"}",
].join("\n");
const src=p.join(root,"🗑️generated","png-output-reserve-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
const bytes=f.readFileSync(artifact);a.equal(bytes.toString("ascii",37,41),"IDAT");const end=41+bytes.readUInt32BE(33);const decoded=inflateSync(bytes.subarray(41,end));
let state=31;a.deepEqual(decoded,Buffer.from(Array.from({length:65*16},(_,i)=>{state=(Math.imul(state,1664525)+1013904223)>>>0;return i%65?state>>>24:0;})));
console.log(cases.length,"PNG output reservations matched SQLite and independent zlib recovered every valid sample");
