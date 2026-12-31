/** 🧪️ What a carried source of one crate holds, and that laying it writes the author's bytes, keeps unchanged files and removes what is gone.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,existsSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {gateDiskTreeV1} from "../../🦀️crates/🟦️.ts";
import {gateLaySourceV1,gateMacroInputsV1,gateSourceV1,inlinePathsV1} from "../🟦️.ts";
import vectors from "../../🦀️crates/🧪️tests/🧫️fixtures/🔣️.json";

const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};

test("the source of one crate is what it mounts, includes and Cargo resolves, with the author's bytes over it",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-gate-source-")),out=mkdtempSync(join(tmpdir(),"semio-gate-laid-"));
 try{
  for(const[path,text]of Object.entries(vectors.tree))write(root,path,text);
  write(root,"w/Cargo.lock","version = 4\n");
  const over=new Map<string,string|null>([["w/a/lib.rs",vectors.tree["w/a/lib.rs"]+"#[path = \"new.rs\"]\nmod new;\n"],["w/a/new.rs","pub fn new(){}\n"]]);
  const manifests=()=>Object.keys(vectors.tree).filter(path=>path.endsWith("Cargo.toml"));
  const tree={...gateDiskTreeV1(root,over),manifests},found=gateSourceV1(root,tree,"w/Cargo.toml",["w/a/p"],[...over.keys()]);
  expect(found).toEqual({files:["Cargo.toml","base/Cargo.toml","base/src/lib.rs","extra/Cargo.toml","w/Cargo.lock","w/Cargo.toml","w/a/data/table.bin","w/a/lib.rs","w/a/new.rs","w/a/p/Cargo.toml","w/a/part.rs","w/a/table.json","w/b/Cargo.toml","w/b/src/lib.rs"],missing:[]});
  const bytes=new Map([...over].map(([path,text])=>[path,new TextEncoder().encode(text!)] as const)),signal=new AbortController().signal;
  write(out,"stale.rs","");
  await gateLaySourceV1(root,out,found.files,bytes,signal);
  expect([existsSync(join(out,"stale.rs")),existsSync(join(out,"w/c/Cargo.toml")),readFileSync(join(out,"w/a/new.rs"),"utf8")]).toEqual([false,false,"pub fn new(){}\n"]);
  const before=statSync(join(out,"base/src/lib.rs")).ino;
  await gateLaySourceV1(root,out,found.files,bytes,signal);
  expect(statSync(join(out,"base/src/lib.rs")).ino).toBe(before);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(out,{recursive:true,force:true});}
});

test("a path module inside an inline one is looked for below that module",()=>{
 expect(inlinePathsV1("w/a/lib.rs",'#[path = "beside.rs"]\nmod beside;\nmod inner { const S:&str="}"; #[path = "inside.rs"] mod inside; }\n#[path = "after.rs"]\nmod after;\n')).toEqual(["w/a/inner/inside.rs","w/a/lib/inner/inside.rs"]);
});

test("a mutation derive takes the whole schema index, and bindgen takes what its path names",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-gate-macros-")),index="🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/";
 try{
  const files={"w/Cargo.toml":"[workspace]\nmembers=[\"p\"]\n","w/Cargo.lock":"","w/p/Cargo.toml":"[package]\nname=\"p\"\n","w/p/src/lib.rs":'bindgen!({ path: "../../wit" });\n',"wit/a.wit":"package a:b;\n","wit/deps/c/d.wit":"package c:d;\n","wit/notes.json":"{}",[index+"x/one.json"]:"{}",[index+"two.json"]:"{}","m/🦀️.rs":"#[derive(Mutations)]\npub enum E{}\n"};
  for(const[path,text]of Object.entries(files))write(root,path,text);
  const tree={...gateDiskTreeV1(root),manifests:()=>[]};
  expect(gateSourceV1(root,tree,"w/Cargo.toml",["w/p"],[]).files.filter(path=>path.startsWith("wit/"))).toEqual(["wit/a.wit","wit/deps/c/d.wit","wit/notes.json"]);
  expect([...gateMacroInputsV1(["m/🦀️.rs"],tree,()=>undefined).files].sort()).toEqual([index+"two.json",index+"x/one.json"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("bindgen reads from the folder of the manifest, also when the source lies above it",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-gate-bindgen-"));
 try{
  const files={"w/Cargo.toml":"[workspace]\nmembers=[\"host/bind/pack/rust\"]\n","w/Cargo.lock":"","w/host/bind/pack/rust/Cargo.toml":"[package]\nname=\"bind\"\n[lib]\npath=\"../../lib.rs\"\n","w/host/bind/lib.rs":'engine::component::bindgen!({\n world: "w",\n path: "../../../../schema",\n});\n',"w/schema/a.wit":"package a:b;\n","schema/wrong.wit":"package no:no;\n"};
  for(const[path,text]of Object.entries(files))write(root,path,text);
  const found=gateSourceV1(root,{...gateDiskTreeV1(root),manifests:()=>[]},"w/Cargo.toml",["w/host/bind/pack/rust"],[]).files;
  expect(found.filter(path=>path.endsWith(".wit"))).toEqual(["w/schema/a.wit"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

