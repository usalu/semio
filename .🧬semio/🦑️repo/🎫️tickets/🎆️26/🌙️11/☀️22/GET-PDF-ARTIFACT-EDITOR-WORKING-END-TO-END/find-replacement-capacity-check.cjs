const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated"), rows=JSON.parse(f.readFileSync(p.join(root,"find-replacement-capacity-cases.json"),"utf8"));
const source=f.readFileSync(p.join(product,"🔭️view/🔍️search/🦀️.rs"),"utf8");
const native=source.slice(source.indexOf("/// 📝 One searchable text run"),source.indexOf("/// 🖍️ One translucent layer"));
const bounded=native.includes("pub enum FindReplacementRefusal");
const literal=JSON.stringify;
const inputs=rows.map(({name,text,query,replacement,limit,only,want,refused=false})=>{
    const chars=Array.from(text), needle=Array.from(query);
    const matches=offset=>needle.every((part,i)=>chars[offset+i]===part);
    const chunks=[];
    let copied=0, found=false;
    for(let offset=0;offset+needle.length<=chars.length;){
        if(matches(offset)&&(only===undefined||only===offset)){
            chunks.push(...chars.slice(copied,offset),replacement);
            copied=offset+needle.length;
            offset=copied;
            found=true;
            if(only!==undefined)break;
        }else offset++;
    }
    const result=found?[...chunks,...chars.slice(copied)].join(""):null;
    a.equal(result!==null&&Buffer.byteLength(result)>limit,refused,name);
    if(!refused)a.equal(result,want,name);
    return "test("+[literal(name),literal(text),literal(query),literal(replacement),limit,only===undefined?"None":"Some("+only+")",want==null?"None":"Some("+literal(want)+")",refused].join(",")+");";
});
const rust=[
"#![allow(dead_code)]",
native,
...(bounded?[
"use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};",
"static DENY:AtomicUsize=AtomicUsize::new(0); static MAX:AtomicUsize=AtomicUsize::new(0);",
"struct Probe; #[global_allocator] static ALLOCATOR:Probe=Probe;",
"unsafe impl GlobalAlloc for Probe{unsafe fn alloc(&self,l:Layout)->*mut u8 {MAX.fetch_max(l.size(),Relaxed);if DENY.load(Relaxed)==l.size(){std::ptr::null_mut()}else{unsafe {System.alloc(l)}}}unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 {MAX.fetch_max(n,Relaxed);if DENY.load(Relaxed)==n{std::ptr::null_mut()}else{unsafe {System.realloc(p,l,n)}}}unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}}",
]:[]),
"fn test(name:&str,text:&str,query:&str,replacement:&str,limit:usize,only:Option<usize>,want:Option<&str>,refused:bool){",
"let mut pattern=FindPattern::new(query,true).unwrap();",
...(bounded?[
"let _=pattern.count(text); MAX.store(0,Relaxed);let output=pattern.replaced_text(text,replacement,only,limit); let largest=MAX.load(Relaxed);",
"assert!(largest<=limit,\"{name}: reserved {largest} bytes beyond {limit}\");",
"if refused{assert!(matches!(output,Err(FindReplacementRefusal::Capacity)),\"{name} observed {output:?}\");}else{assert_eq!(output.unwrap().as_deref(),want,\"{name}\");}",
]:[
"let _=limit;let output=pattern.replaced_text(text,replacement,only);assert_eq!((false,output.as_deref()),(refused,want),\"{name}\");"
]),
"}",
"fn main(){",...inputs,
...(bounded?[
"let mut pattern=FindPattern::new(\"a\",true).unwrap();let _=pattern.count(\"a\");",
"DENY.store(9,Relaxed);let denied=pattern.replaced_text(\"a\",\"123456789\",Some(0),9);DENY.store(0,Relaxed);assert_eq!(denied,Err(FindReplacementRefusal::Allocation));",
"assert_eq!(pattern.replaced_text(\"a\",\"123456789\",None,9).unwrap().as_deref(),Some(\"123456789\"));"
]:[]),
"}"
].join("\n");
const src=p.join(gen,"find-replacement-capacity-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
f.writeFileSync(src,rust);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(rows.length,"UTF-8 replacement capacity cases matched independent JavaScript, with forced allocation failure and retry.");
