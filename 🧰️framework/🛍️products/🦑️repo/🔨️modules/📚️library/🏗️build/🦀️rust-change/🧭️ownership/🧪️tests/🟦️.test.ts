import {strict as assert} from "node:assert";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {test} from "node:test";
import {rustReadCratesV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const manifest='[package]\nname = "crate"\n';
test("the current-directory inline module does not mount its parent's siblings",()=>{
 const root=mkdtempSync(join(tmpdir(),"rust-current-mount-"));
 try{
  const {manifest,source,leaf,roots}=fixture.inlineCurrentDirectory;
  for(const [path,value] of [
   ["modules/package/Cargo.toml",manifest],
   ["modules/dsl/entry.rs",source],
   ["modules/dsl/family/leaf.rs",leaf],
  ] as const){
   const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,value);
  }
  const graph=rustReadCratesV1(root,{roots:[""],excludedSegments:[],manifestName:"Cargo.toml"});
  assert.deepEqual(graph.get("modules/package")?.roots,roots);
 }finally{rmSync(root,{recursive:true,force:true});}
});
for(const row of fixture.cases)test(row.name,()=>{
 const root=mkdtempSync(join(tmpdir(),"rust-graph-"));
 const write=(path:string,value:string)=>{
  const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,value);
 };
 try{
  switch(row.name){
   case "ordinary":write("child/Cargo.toml",manifest);write("child/src/lib.rs","fn main() {}");break;
   case "entries":for(let i=0;i<row.entries;i++)write(`file-${i}`,"");break;
   case "depth":mkdirSync(join(root,...Array.from({length:row.depth},()=>"d")),{recursive:true});break;
   case "manifests":for(let i=0;i<row.manifests;i++)write(`crate-${i}/Cargo.toml`,"");break;
   case "file":write("Cargo.toml",manifest.padEnd(row.fileBytes));break;
   case "manifest bytes":write("first/Cargo.toml",manifest.padEnd(row.fileBytes));write("second/Cargo.toml",manifest.padEnd(row.fileBytes));break;
   case "aggregate":write("Cargo.toml",manifest.padEnd(row.fileBytes));write("src/lib.rs"," ".repeat(row.fileBytes));break;
   case "mount fanout":write("Cargo.toml",manifest);write("src/lib.rs",'include!("a.rs");\ninclude!("b.rs");\ninclude!("c.rs");');break;
   case "mount path":write("Cargo.toml",manifest);write("src/lib.rs",`include!("${"a".repeat(row.pathCharacters!-7)}.rs");`);break;
   case "shared mount":
    for(const crate of ["first","second"])write(`${crate}/Cargo.toml`,manifest+'[lib]\npath = "../shared/lib.rs"\n');
    write("shared/lib.rs"," ".repeat(row.fileBytes));
    break;
  }
  const scan=(limits=fixture.limits)=>rustReadCratesV1(root,{roots:[""],excludedSegments:[],manifestName:"Cargo.toml",limits});
  if(row.name==="shared mount"){
   assert.deepEqual([...scan().values()].map(crate=>crate.roots),[["shared"],["shared"]]);
   assert.throws(()=>scan({...fixture.limits,maximumMountCacheBytes:0}),/rust-graph-read-bytes/);
  }else if(row.result==="ok")assert.equal(scan().get("child")?.name,"crate");
  else assert.throws(scan,new RegExp(`^Error: rust-graph-${row.result}(?::.*)?$`));
 }finally{rmSync(root,{recursive:true,force:true});}
});
