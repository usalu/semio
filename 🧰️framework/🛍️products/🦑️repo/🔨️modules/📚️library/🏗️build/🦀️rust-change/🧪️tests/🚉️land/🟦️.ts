import {expect,test} from "bun:test";
import {landEmptySuiteTablesV1} from "../../../🚉️land/🧪️tests/🗂️suite-tables/🟦️.ts";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landRunGatesV1,landTouchedCratesV1} from "../../../🚉️land/🔬️gates/🟦️.ts";
import {landRunV1} from "../../../🚉️land/🧭️flow/🟦️.ts";
import {landArgumentsV1,landCheckoutV1,readLandPolicyV1,type LandPolicyV1} from "../../../🚉️land/🟦️.ts";
import {rustGateV1} from "../../🚦️gate/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {runBrokenCliV1} from "../../../💥️broken/⌨️command/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-rust-land-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const crate=(root:string)=>{write(root,"✏️s/base/Cargo.toml",'[package]\nname="base"\nversion="0.1.0"\nedition="2021"\n');write(root,"✏️s/base/src/lib.rs","pub fn one()->u32{1}\n");write(root,"✏️s/user/Cargo.toml",'[package]\nname="user"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nbase={path="../base"}\n');write(root,"✏️s/user/src/lib.rs","pub fn two()->u32{base::one()}\n");};

test("the land gate hands the Rust gate the roots, the changeset, the language and the touched crates, and an unverified answer never counts as passed",scratch(async directory=>{
 const root=join(directory,"live"),overlay=join(directory,"overlay");crate(root);crate(overlay);
 const text="pub fn uno()->u32{1}\n";write(overlay,"✏️s/base/src/lib.rs",text);
 const changeset={stage:{version:1 as const,id:"s",lane:"H177",title:"t",bases:{},deletes:[]},entries:[{path:"✏️s/base/src/lib.rs",op:"write" as const,base:null,after:"0".repeat(64),area:"other"}],bytes:new Map([["✏️s/base/src/lib.rs",new TextEncoder().encode(text)]])};
 const seen:{root:string;overlay:string;language:string;crates:readonly string[];notices:number}[]=[],notices:string[]=[];
 const rows=await landRunGatesV1({root,overlay,cacheDirectory:join(directory,"cache"),changeset,language:"de",bench:false},{rust:async request=>{request.notice("hello");seen.push({root:request.root,overlay:request.overlay,language:request.language,crates:request.crates,notices:request.changeset.entries.length});return {passed:false,lines:["unverified"],unverified:true};},notice:line=>notices.push(line)});
 expect(seen).toEqual([{root,overlay,language:"de",crates:["base"],notices:1}]);
 const row=rows.find(item=>item.id==="rust")!;
 expect(row.status).not.toBe("passed");expect(row.detail).toEqual(["unverified"]);expect(notices).toContain("hello");
}));

test("repo fleet broken dependents and held answer from the Rust change command, and the usage names them",scratch(async directory=>{
 const root=join(directory,"live");crate(root);const out:string[]=[];
 expect(await runBrokenCliV1(root,["dependents","base","--language=en"],{},line=>out.push(line))).toBe(0);
 expect(out[0]).toMatch(/^base: 1 direct dependents, 1 in total, interface digest [0-9a-f]{16}$/u);expect(out[1]).toBe("  1 user (✏️s/user)");
 out.length=0;
 expect(await runBrokenCliV1(root,["unknown","--language=en"],{},line=>out.push(line))).toBe(2);expect(out[0]).toContain("dependents <crate|file>");
}));

test("a Rust input of any workspace puts its owning crates under the Rust gate and is never skipped, equal to the independent Python oracle (a module mounted from outside the manifest directory with an emoji path, a lock file, a workspace manifest, a deletion)",scratch(async directory=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as Record<string,string[]>;
 expect(Object.keys(oracle).length).toBe(fixture.cases.length);
 for(const [index,row] of fixture.cases.entries()){
  const root=join(directory,"live"+index),overlay=join(directory,"overlay"+index);
  for(const [path,text] of Object.entries(fixture.files)){write(root,path,text);write(overlay,path,text);}
  landEmptySuiteTablesV1(root);landEmptySuiteTablesV1(overlay);
  for(const entry of row.entries)if(entry.op==="delete")rmSync(join(overlay,entry.path),{force:true});
  const bytes=new Map(row.entries.filter(entry=>entry.op==="write").map(entry=>[entry.path,new TextEncoder().encode((entry as {text?:string}).text??"//x\n")] as const));
  for(const [path,body] of bytes)write(overlay,path,new TextDecoder().decode(body));
  const changeset={stage:{version:1 as const,id:"s",lane:"H351",title:"t",bases:{},deletes:[]},entries:row.entries.map(entry=>({path:entry.path,op:entry.op as "write"|"delete",base:null,after:entry.op==="write"?"0".repeat(64):null,area:"other"})),bytes};
  let seen:readonly string[]|undefined;
  const rows=await landRunGatesV1({root,overlay,cacheDirectory:join(directory,"cache"+index),changeset:changeset as never,language:"en",bench:false},{rust:async request=>{seen=request.crates;return {passed:true,lines:[]};},notice:()=>{}});
  const status=rows.find(item=>item.id==="rust")!.status;
  if((row as {stoppedBy?:string}).stoppedBy!==undefined){
   expect(row.crates,row.name).toEqual(oracle[row.name]);
   continue;
  }
  expect([...seen??[]],row.name).toEqual(oracle[row.name]);
  expect(row.crates,row.name).toEqual(oracle[row.name]);
  if(row.crates.length>0)expect(status,row.name).toBe("passed");else expect(status,row.name).not.toBe("passed");
 }
}));

const stopped=fixture.cases.filter(row=>(row as {stoppedBy?:string}).stoppedBy!==undefined);
const pathOf=(row:(typeof stopped)[number]):string=>row.entries.find(entry=>entry.op==="delete")!.path;
const tree=(directory:string,row:(typeof stopped)[number])=>{
 const root=join(directory,"live"),overlay=join(directory,"overlay");
 for(const [path,text] of Object.entries(fixture.files)){write(root,path,text);write(overlay,path,text);}
 rmSync(join(overlay,pathOf(row)));
 return {root,overlay,oracle:(JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as Record<string,string[]>)[row.name]!};
};

test("a landing that deletes a file which stays mounted ends refused at the limits gate, names the file and never runs the Rust gate",scratch(async directory=>{
 for(const [index,row] of stopped.entries()){
  const folder=join(directory,String(index)),{root}=tree(folder,row),stage=join(folder,"stage"),path=pathOf(row),policy=readLandPolicyV1();
  mkdirSync(join(root,"locks"),{recursive:true});write(root,"landings.md","# landings\n");
  const limits={...policy,areas:[{prefix:"✏️s",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,retain:false,roots:["✏️s"],rustRoots:[],rootFiles:["Cargo.toml","Cargo.lock"].filter(name=>existsSync(join(root,name))),links:[...landEmptySuiteTablesV1(root)]}} as unknown as LandPolicyV1;
  landCheckoutV1(root,stage,[path],{lane:"T1",title:"Deleted but mounted"},root,limits);
  const document=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8"));
  writeFileSync(join(stage,"stage.json"),JSON.stringify({...document,deletes:[path]}));rmSync(join(stage,"tree",path));
  let ran=false;
  const green=async()=>({passed:true,lines:[] as string[]});
  const result=await landRunV1(root,{mode:"land",directory:stage,options:{...landArgumentsV1(["x"]),lane:"T1",wave:"Wave T"},language:"en",environment:{}},{cacheDirectory:join(folder,"cache"),running:async()=>[],healthy:async()=>{},bench:green,typecheck:green,tests:green,rust:async()=>{ran=true;return {passed:true,lines:[]};},notice:()=>{}},limits);
  const gate=result.gates.find(found=>found.id===(row as {stoppedBy?:string}).stoppedBy)!;
  expect([result.status,gate.status,ran],row.name).toEqual(["failed","failed",false]);
  expect(gate.detail.join("\n"),row.name).toContain(path);
  expect(result.gates.find(found=>found.id==="rust")!.status,row.name).toBe("skipped");
  expect(existsSync(join(root,path)),row.name).toBe(true);
 }
}),60000);

test("the Rust gate itself recognises a deleted mounted module and checks its crate",scratch(async directory=>{
 for(const [index,row] of stopped.entries()){
  const {root,overlay,oracle}=tree(join(directory,String(index)),row),path=pathOf(row),ran:string[]=[];
  const changeset={stage:{version:1 as const,id:"s",lane:"H351",title:"t",bases:{},deletes:[path]},entries:[{path,op:"delete" as const,base:null,after:null,area:"other"}],bytes:new Map<string,Uint8Array>()} as never;
  expect([...landTouchedCratesV1(overlay,changeset,readLandPolicyV1(),root)],row.name).toEqual(oracle);
  const result=await rustGateV1({root,overlay,changeset,language:"en"},{fleet:async()=>({kind:"unavailable",reason:"busy",detail:"no idle worker"}),local:async request=>{ran.push(...request.group.crates);return {exitCode:0,output:request.group.crates.map(crate=>JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///x/"+crate+"#0.1.0"})).join("\n")+"\n"};},known:async()=>new Map(),environment:{}});
  expect([result.verdict.touched,result.passed],row.name).toEqual([oracle,true]);
  expect(ran,row.name).toEqual(expect.arrayContaining(oracle));
 }
}),60000);
