const f=require("fs"),p=require("path"),cp=require("child_process"),a=require("node:assert/strict"),{DatabaseSync}=require("node:sqlite");
const r=process.argv[3],t=process.argv[2];const input=f.readFileSync(p.join(t,"structure-page-index-cases.json"),"utf8");const cases=JSON.parse(input);
const s=f.readFileSync(p.join(r,"🔭️view/♿️accessibility/🏷️structure/🦀️.rs"),"utf8");
const native=["entry","dictionary","name","page_indices"].map(name=>s.match(new RegExp("^fn "+name+"(?:<'a>)?\\([\\s\\S]+?\\n\\}","m"))[0]).join("\n");
const db=new DatabaseSync(":memory:");const lookup=db.prepare("with raw as (select count(*) as n from json_each(?) where value = ?), current as (select count(*) as n, min(key) as page from json_each(?) where value = ?) select case when raw.n > 1 or current.n > 1 then null when current.n = 1 then current.page else ? end as found, raw.n = 1 and current.n = 1 as matched from raw, current");
function literal(slice){return "vec!["+slice.map(k=>k===null?"None":"Some("+k+")").join(",")+"]";}
const tests=cases.map(({name,snapshot,raw,repeat=0})=>{
  const pages=repeat?Array.from({length:repeat},(_,i)=>i):snapshot;
  const rawPages=repeat?pages.toReversed():raw;
  const bindings=rawPages.map((key,i)=>lookup.get(JSON.stringify(rawPages),key,JSON.stringify(pages),key,i));
  const proved=new Set(bindings.filter(({matched})=>matched).map(({found})=>found));
  const expected=bindings.map(({found,matched})=>matched||!proved.has(found)?found:null);
  const init=repeat?"let pages=(0.."+repeat+").map(Some).collect::<Vec<_>>();let raw=pages.iter().rev().map(|key|key.map(i64::from)).collect::<Vec<_>>();":"let pages="+literal(pages)+"; let raw="+literal(rawPages)+";";
  return "{"+init+"test("+JSON.stringify(name)+",pages,raw,&["+expected.map(page=>page===null?"None":"Some("+page+")").join(",")+"]);}";
});db.close();
const rust=[
"#![allow(dead_code)]",
"use std::collections::{HashMap,HashSet}; use std::cell::Cell;",
"#[derive(Copy,Clone)] struct ObjRef {num:u32,gen:u16}",
"enum PdfObject{Dict(Vec<PdfDictEntry>),Stream{dict:Vec<PdfDictEntry>},Array(Vec<PdfObject>),Ref(ObjRef),Name(String),Int(i64)}",
"struct PdfDictEntry{key:String,value:PdfObject} fn field(key:&str,value:PdfObject)->PdfDictEntry{PdfDictEntry{key:key.into(),value}}",
"struct PdfPage{struct_parents:Option<u32>}",
"struct Pages{value:Vec<PdfPage>,visited:Cell<usize>} impl Pages{fn iter(&self)->impl Iterator<Item=&PdfPage>{self.value.iter().inspect(|_|self.visited.set(self.visited.get()+1))}fn len(&self)->usize{self.value.len()}}",
"struct Indirect{id:ObjRef,value:PdfObject} struct PdfSnapshot{objects:Vec<Indirect>,pages:Pages}",
"struct Graph<'a>(&'a [Indirect]); impl<'a> Graph<'a>{fn get(&self,reference:ObjRef)->Option<&'a PdfObject>{self.0.get(reference.num as usize).map(|object|&object.value)}fn resolve(&self,value:&'a PdfObject)->Option<&'a PdfObject>{match value{PdfObject::Ref(reference)=>self.get(*reference),value=>Some(value)}}}",
native,
"fn test(name:&str,pages:Vec<Option<u32>>,raw:Vec<Option<i64>>,expected:&[Option<usize>]){",
"let id=|num:usize|ObjRef{num:num as u32,gen:0};",
"let root=Indirect{id:id(0),value:PdfObject::Dict(vec![field(\"Type\",PdfObject::Name(\"Pages\".into())),field(\"Kids\",PdfObject::Array((1..=raw.len()).map(|i|PdfObject::Ref(id(i))).collect()))])};",
"let objects=std::iter::once(root).chain(raw.iter().enumerate().map(|(i,key)|Indirect{id:id(i+1),value:PdfObject::Dict(key.map(|value|field(\"StructParents\",PdfObject::Int(value))).into_iter().collect())})).collect();",
"let value=pages.into_iter().map(|struct_parents|PdfPage{struct_parents}).collect();let snapshot=PdfSnapshot{objects,pages:Pages{value,visited:Cell::new(0)}};",
"let actual=page_indices(&snapshot,&Graph(&snapshot.objects));assert_eq!((1..=raw.len()).map(|i|actual.get(&(i as u64,0)).copied()).collect::<Vec<_>>(),expected,\"{name}\");",
"let visits=snapshot.pages.visited.get();assert!(visits<=snapshot.pages.len(),\"{name}: {visits} snapshot page visits\");println!(\"{name}: {visits} snapshot page visits\");}",
"fn main(){",...tests,"}",
].join("\n");
const path=p.join(t,"🗑️generated","structure-page-index-check.rs"),bin=path.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(path,rust);
a.equal(cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",path,"-o",bin],{stdio:"inherit"}).status,0);a.equal(cp.spawnSync(bin,[],{stdio:"inherit"}).status,0);
