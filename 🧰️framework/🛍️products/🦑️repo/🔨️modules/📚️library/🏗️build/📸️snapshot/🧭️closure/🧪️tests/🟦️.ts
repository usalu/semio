import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,posix,relative} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotInClosureV1} from "../../⏩️advance/🟦️.ts";
import {snapshotDependencyScopeRootsV1,snapshotEffectiveLimitsV1,snapshotEnumerateV1,snapshotWorkspaceRootsV1} from "../../🟦️.ts";
import {type SnapshotPolicyV1} from "../../🪨️lane-store/🟦️.ts";
import {readJavascriptLockScopesV1,requireJavascriptLocksInSyncV1} from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";

const limits={...policy,...fixture.policy} as unknown as SnapshotPolicyV1;
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as {members:boolean[];missing:string[];scopeRoots:string[];lockInputs:string[]};

test("the closure rule answers every case as the declared fixture and as an independent Python implementation do",()=>{
 const mine=fixture.cases.map(row=>snapshotInClosureV1(row.path,fixture.policy.heavyMembers,limits));
 expect(mine).toEqual(fixture.cases.map(row=>row.member));
 expect(mine).toEqual(oracle.members);
 expect(policy.roots).toEqual(expect.arrayContaining(fixture.policy.roots));
});

const outsideReferenceMisses=(files:Readonly<Record<string,string>>,tracked:ReadonlySet<string>,heavy:readonly string[],rules:SnapshotPolicyV1):string[]=>{
 const missing:string[]=[];
 for(const [source,text] of Object.entries(files)){
  if(!source.startsWith("🧰️framework/")||source.includes("🧪️tests/"))continue;
  for(const match of text.matchAll(/["'`]((?:\.\.\/)+\.[A-Za-z][A-Za-z0-9_-]*\/[^"'`]+)["'`]/gu)){
   const inside=posix.normalize(posix.join(posix.dirname(source),match[1]!));
   if(!inside.startsWith("..")&&tracked.has(inside)&&!snapshotInClosureV1(inside,heavy,rules))missing.push(source+" -> "+inside);
  }
 }
 return missing;
};

test("a file read by relative import from outside the framework is never missing from a snapshot: the injected tracked inventory and an independent Python implementation name the same misses",()=>{
 const files=fixture.references.files as Record<string,string>,found=outsideReferenceMisses(files,new Set(Object.keys(files)),fixture.policy.heavyMembers,limits);
 expect(found).toEqual(fixture.references.missing);
 expect(found).toEqual(oracle.missing);
 expect(outsideReferenceMisses(files,new Set(Object.keys(files).filter(path=>!path.startsWith(".hidden/"))),fixture.policy.heavyMembers,limits)).toEqual([]);
});

const tomlReach=(base:string,seeds:readonly string[]):string[]=>{
 const reached=new Set<string>(),queue=[...seeds],tables=(value:unknown):Record<string,unknown>[]=>value!==null&&typeof value==="object"&&!Array.isArray(value)?[value as Record<string,unknown>,...Object.values(value as object).flatMap(tables)]:[];
 for(const manifest of queue){
  let document:unknown;try{document=Bun.TOML.parse(readFileSync(join(base,manifest),"utf8"));}catch{continue;}
  const directory=dirname(manifest),targets:string[]=[];
  for(const table of tables(document)){
   for(const value of Object.values(table))if(value!==null&&typeof value==="object"&&typeof (value as {path?:unknown}).path==="string"&&!(value as {path:string}).path.endsWith(".rs"))targets.push((value as {path:string}).path);
   if(Array.isArray(table.members))targets.push(...(table.members as string[]));
  }
  for(const target of targets){
   const wild=target.endsWith("/*"),path=relative(".",join(directory,wild?target.slice(0,-2):target)),found:string[]=[];
   if(path.startsWith(".."))continue;
   if(wild){try{for(const name of readdirSync(join(base,path)))if(existsSync(join(base,path,name,"Cargo.toml")))found.push(path+"/"+name);}catch{}}
   else if(existsSync(join(base,path,"Cargo.toml")))found.push(path);
   for(const directoryFound of found)if(!reached.has(directoryFound)){reached.add(directoryFound);queue.push(directoryFound+"/Cargo.toml");}
  }
 }
 return [...reached].sort();
};

test("the roots a Cargo workspace reaches (members, wildcard members and path dependencies, transitively) are source roots, as the TOML parser of the runtime sees them",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-ws-"));
 try{
  const files:Record<string,string>={
   "Cargo.toml":"[workspace]\nmembers=[\"🧰️framework/a\",\"🌎️hub/*\"]\n[workspace.dependencies]\nx={path=\"🧰️framework/a\"}\n",
   "🧰️framework/a/Cargo.toml":"[package]\nname=\"a\"\n[dependencies]\nlib={path=\"../../🧱️lib/l\"}\n[lib]\npath=\"src/lib.rs\"\n",
   "🌎️hub/w/Cargo.toml":"[package]\nname=\"w\"\n[dev-dependencies]\nd={path=\"../../🧪️dev/d\"}\n",
   "🧱️lib/l/Cargo.toml":"[package]\nname=\"l\"\n","🧪️dev/d/Cargo.toml":"[package]\nname=\"d\"\n","🙈️unrelated/Cargo.toml":"[package]\nname=\"u\"\n"
  };
  for(const [path,text] of Object.entries(files)){mkdirSync(join(directory,path,".."),{recursive:true});writeFileSync(join(directory,path),text);}
  const mine=[...snapshotWorkspaceRootsV1(directory,limits)];
  expect(mine).toEqual(["🌎️hub","🧪️dev","🧱️lib","🧰️framework"].sort());
  expect(snapshotEffectiveLimitsV1(directory,limits).roots).toEqual(expect.arrayContaining(mine));
  const listing=[...snapshotEnumerateV1(directory,[],limits).keys()];
  for(const manifest of ["🌎️hub/w/Cargo.toml","🧪️dev/d/Cargo.toml","🧱️lib/l/Cargo.toml"])expect(listing).toContain(manifest);
  expect(listing).not.toContain("🙈️unrelated/Cargo.toml");
  const python=tomlReach(directory,["Cargo.toml"]);
  expect(python).toEqual(["🌎️hub/w","🧪️dev/d","🧱️lib/l","🧰️framework/a"].sort());
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("every Cargo path dependency and workspace member of a checkout has its manifest and sources in the snapshot closure, for the tracked inventory injected as the fixture tree itself",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-closure-")),heavy=["🔌️plugins"];
 try{
  const files:Record<string,string>={
   "Cargo.toml":"[workspace]\nmembers=[\"🧰️framework/a\",\"🌎️hub/*\"]\n",
   "🧰️framework/a/Cargo.toml":"[package]\nname=\"a\"\n[dependencies]\nlib={path=\"../../🧱️lib/l\"}\n",
   "🧰️framework/a/src/lib.rs":"","🧰️framework/a/src/deep/x.rs":"",
   "🌎️hub/w/Cargo.toml":"[package]\nname=\"w\"\n","🌎️hub/w/src/main.rs":"",
   "🌎️hub/🔌️plugins/Cargo.toml":"[package]\nname=\"p\"\n","🌎️hub/🔌️plugins/src/lib.rs":"",
   "🧱️lib/l/Cargo.toml":"[package]\nname=\"l\"\n","🧱️lib/l/src/lib.rs":"",
   "🙈️unrelated/Cargo.toml":"[package]\nname=\"u\"\n","🙈️unrelated/src/lib.rs":""
  };
  for(const [path,text] of Object.entries(files)){mkdirSync(join(directory,path,".."),{recursive:true});writeFileSync(join(directory,path),text);}
  const tracked=Object.keys(files),seeds=tracked.filter(name=>name.endsWith("Cargo.toml")&&name.split("/").length<=2&&!name.startsWith("."));
  const reached=tomlReach(directory,seeds);
  expect(reached).toEqual(["🌎️hub/w","🌎️hub/🔌️plugins","🧱️lib/l","🧰️framework/a"].sort());
  const listing=snapshotEnumerateV1(directory,heavy,limits),owners=new Set(reached.filter(path=>!path.split("/").some(part=>heavy.includes(part)))),missing:string[]=[];
  for(const file of tracked.filter(name=>name.endsWith("Cargo.toml")||name.includes("/src/"))){
   const parts=file.split("/"),owner=parts.slice(0,parts[parts.length-1]==="Cargo.toml"?-1:parts.lastIndexOf("src")).join("/");
   if(owners.has(owner)&&!listing.has(file))missing.push(file);
  }
  expect(missing).toEqual([]);
  for(const file of ["🧰️framework/a/src/deep/x.rs","🌎️hub/w/src/main.rs","🧱️lib/l/src/lib.rs"])expect(listing.has(file)).toBe(true);
  expect(listing.has("🙈️unrelated/src/lib.rs")).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const tree=(directory:string,files:Readonly<Record<string,string>>)=>{for(const [path,text] of Object.entries(files)){mkdirSync(join(directory,path,".."),{recursive:true});writeFileSync(join(directory,path),text);}};
const capture=(live:string,into:string)=>{
 const listing=snapshotEnumerateV1(live,[],limits);
 for(const path of listing.keys()){mkdirSync(join(into,path,".."),{recursive:true});copyFileSync(join(live,path),join(into,path));}
 return [...listing.keys()];
};
const english={SEMIO_LANGUAGE:"en"};

test("every dependency scope the lock check reads is a source root, so a snapshot holds the scope manifest, its lock and every member manifest and passes the lock check the live tree passes",()=>{
 const live=mkdtempSync(join(tmpdir(),"semio-scope-")),snapshot=mkdtempSync(join(tmpdir(),"semio-scope-snapshot-")),scopes=fixture.dependencyScopes;
 try{
  tree(live,scopes.files);
  expect(snapshotDependencyScopeRootsV1(live,limits)).toEqual(scopes.roots);
  expect([...snapshotDependencyScopeRootsV1(live,limits)]).toEqual(oracle.scopeRoots);
  expect(snapshotEffectiveLimitsV1(live,limits).roots).toEqual(expect.arrayContaining(scopes.roots));
  const listed=capture(live,snapshot);
  expect(listed.filter(path=>oracle.lockInputs.includes(path)).sort()).toEqual([...oracle.lockInputs].sort());
  expect(oracle.lockInputs.sort()).toEqual([...scopes.lockInputs].sort());
  expect(listed).not.toContain("s1/node_modules/p/package.json");
  expect(listed).not.toContain("plain/readme.md");
  expect(()=>requireJavascriptLocksInSyncV1(live,undefined,english)).not.toThrow();
  expect(()=>requireJavascriptLocksInSyncV1(snapshot,undefined,english)).not.toThrow();
  const members=(root:string)=>readJavascriptLockScopesV1(root).map(scope=>[scope.scope,[...scope.manifests.keys()]]);
  expect(members(snapshot)).toEqual(members(live));
 }finally{rmSync(live,{recursive:true,force:true});rmSync(snapshot,{recursive:true,force:true});}
});

test("a lock that really drifted is still refused from the snapshot of the scope, naming the member",()=>{
 const live=mkdtempSync(join(tmpdir(),"semio-scope-")),snapshot=mkdtempSync(join(tmpdir(),"semio-scope-snapshot-")),scopes=fixture.dependencyScopes;
 try{
  tree(live,{...scopes.files,[scopes.drift.path]:scopes.drift.text});
  capture(live,snapshot);
  expect(()=>requireJavascriptLocksInSyncV1(live,undefined,english)).toThrow(scopes.drift.refusal);
  expect(()=>requireJavascriptLocksInSyncV1(snapshot,undefined,english)).toThrow(scopes.drift.refusal);
 }finally{rmSync(live,{recursive:true,force:true});rmSync(snapshot,{recursive:true,force:true});}
});
