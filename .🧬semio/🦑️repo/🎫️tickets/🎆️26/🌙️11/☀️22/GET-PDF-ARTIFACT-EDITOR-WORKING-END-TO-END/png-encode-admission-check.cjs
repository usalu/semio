const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, product=process.argv[2];const png=f.readFileSync(p.join(product,"📤️png-encoding-core/🦀️.rs"),"utf8");
const native=["encode_png","encode_png_gray16","pack_idat"].map(n=>png.match(new RegExp("^(?:pub )?fn "+n+"\\([\\s\\S]+?\\n\\}","m"))[0]).join("\n");
const cases=JSON.parse(f.readFileSync(p.join(root,"png-encode-admission-cases.json"),"utf8"));
const db=new DatabaseSync(":memory:");const check=db.prepare("select ? > 0 and ? > 0 and ? = ? * ? * (case ? when 'rgba' then 4 else 1 end) and (? = 0 or (? <> (? * (case ? when 'rgba' then 4 else 2 end) + 1) * ? and (? <> 'gray' or ? <> ? * ? * 2))) as ok");
for(const r of cases)a.equal(Boolean(check.get(r.width,r.height,r.samples,r.width,r.height,r.format,r.deny,r.deny,r.width,r.format,r.height,r.format,r.deny,r.width,r.height).ok),r.ok,r.name);db.close();
const lit=JSON.stringify, runtime=[
"#![allow(dead_code)] use std::alloc::{GlobalAlloc, Layout,System}; use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};",
"static DENY:AtomicUsize=AtomicUsize::new(0); static STAGED:AtomicUsize=AtomicUsize::new(0); struct Allocation; #[global_allocator] static ALLOCATION:Allocation=Allocation;",
"unsafe impl GlobalAlloc for Allocation{unsafe fn alloc(&self,l:Layout)->*mut u8{if l.size()==DENY.load(Relaxed){std::ptr::null_mut()}else{unsafe {System.alloc(l)}}}unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}}",
"pub struct RasterImage{width:u32,height:u32,pixels:Vec<u8>} #[derive(Debug)] pub enum RasterError{Codec(String)}",
"fn choose_filter(row:&[u8],_:Option<&[u8]>,_:usize,filtered:&mut[u8])->u8{filtered.copy_from_slice(row);0}",
"fn assemble_png(_:u32,_:u32,_:u8,_:u8,data:&[u8])->Result<Vec<u8>,RasterError>{STAGED.store(data.len()+1,Relaxed);Ok(Vec::new())}",
native,
"fn verify(gray:bool,w:u32,h:u32,bytes:usize,deny:usize,ok:bool,name:&str){let image=RasterImage{width:w,height:h,pixels:vec![0;bytes]};let samples=vec![0u16;bytes];DENY.store(deny,Relaxed);STAGED.store(0,Relaxed);let output=if gray{encode_png_gray16(w,h,&samples)}else{encode_png(&image)};DENY.store(0,Relaxed);assert_eq!(output.is_ok(),ok,\"{name}\");assert_eq!(STAGED.load(Relaxed)>0,ok,\"{name} output\");}",
"fn main(){",...cases.map(r=>"verify("+(r.format==="gray")+","+r.width+","+r.height+","+r.samples+","+r.deny+","+r.ok+","+lit(r.name)+");"),"}",
].join("\n");
const src=p.join(root,"🗑️generated","png-encode-admission-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(cases.length,"PNG encode/admission cases matched SQLite with forced allocation failures");
