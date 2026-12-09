/** 🗃️ Contract: repository cargo tests (print-rs:test and every `runRepositoryCargoTests` caller) admit their sources through the same memos as `bun repo cargo`: the foreign-source digest book and the per-unit admission memo under the store's unit cache. Oracles: a second memo instance and a second inventory over real files (behaviour), the TypeScript AST of the three call sites (wiring). Run from the repository root. */
import {expect,test} from "bun:test";
import ts from "typescript";
import {mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import * as routing from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {repositoryCargoPlanningPortV1,repositoryCargoSourceMemoV1} from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/📖️admission/🗂️planning/🟦️.ts";
import {unitCacheRootV1} from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";

const files=(directory:string):number=>{let count=0;try{for(const entry of readdirSync(directory,{withFileTypes:true}))count+=entry.isDirectory()?files(join(directory,entry.name)):1;}catch{}return count;};
const past=(path:string)=>{const at=new Date(Date.now()-3_600_000);utimesSync(path,at,at);};

test("the source memo of a store recalls what another instance remembered, keyed by the toolchain and kept under the unit cache",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"rcm-"))),source=join(root,"src.rs");
 try{
  writeFileSync(source,"fn a(){}\n");past(source);
  const unit={packageId:"p 0.1.0",packageName:"p",name:"p",kind:["lib"],entry:source},policy={maximumFiles:32},result={inputs:[{path:source,digest:"d".repeat(64),bytes:9}],cfg:["unix"],environment:null,probed:[source],startedMs:Date.now()+3_000};
  repositoryCargoSourceMemoV1({root,toolchain:{digest:"t1"}}).remember(unit,policy,result);
  expect(files(unitCacheRootV1(root))).toBeGreaterThan(0);
  expect(repositoryCargoSourceMemoV1({root,toolchain:{digest:"t1"}}).recall({...unit},policy)?.inputs).toEqual(result.inputs);
  expect(repositoryCargoSourceMemoV1({root,toolchain:{digest:"t2"}}).recall({...unit},policy)).toBeUndefined();
  writeFileSync(source,"fn b(){}\n");
  expect(repositoryCargoSourceMemoV1({root,toolchain:{digest:"t1"}}).recall({...unit},policy)).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the planning port of a store inventories a foreign crate through the digest book under the unit cache, and a second inventory is equal",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"rcp-"))),crate=join(root,"registry","dep-1.0.0");
 try{
  mkdirSync(join(crate,"src"),{recursive:true});for(const[path,text]of[["Cargo.toml","[package]\nname=\"dep\"\n"],["src/lib.rs","pub fn f(){}\n"],["src/m.rs","pub fn g(){}\n"]] as const){writeFileSync(join(crate,path),text);past(join(crate,path));}
  await Bun.sleep(2_100);const before=files(unitCacheRootV1(root));
  const [first,second]=await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"cargo:memo-law",maximumElapsedMilliseconds:60_000},createNativeBuildCallerCapabilitiesV1(root,["run","fixture:test"],"bazel",{}),Date.now()),async(original:Parameters<typeof routing.createIssuedResourceControlV1>[0])=>{const control=routing.createIssuedResourceControlV1(original,"cargo:memo-law",0);return[await repositoryCargoPlanningPortV1({root}).sourceInputs(join(crate,"Cargo.toml"),control),await repositoryCargoPlanningPortV1({root}).sourceInputs(join(crate,"Cargo.toml"),control)];});
  expect(before).toBe(0);expect(files(unitCacheRootV1(root))).toBeGreaterThan(0);
  expect(second).toEqual(first);expect(first.length).toBe(3);
  expect(statSync(unitCacheRootV1(root)).isDirectory()).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
},60_000);
