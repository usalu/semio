import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,resolve} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotInClosureV1} from "../../⏩️advance/🟦️.ts";
import {snapshotEffectiveLimitsV1,snapshotEnumerateV1,snapshotWorkspaceRootsV1,type SnapshotPolicyV1} from "../../🟦️.ts";

const root=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??resolve(import.meta.dir,"../../../../../../../../..");
const limits={...policy,...fixture.policy} as unknown as SnapshotPolicyV1;
const git=(...args:string[])=>spawnSync("git",["-c","core.quotePath=false",...args],{cwd:root,encoding:"utf8",maxBuffer:64*1024*1024});

test("the closure rule answers every case as the declared fixture and as an independent Python implementation do",()=>{
 const mine=fixture.cases.map(row=>snapshotInClosureV1(row.path,fixture.policy.heavyMembers,limits));
 expect(mine).toEqual(fixture.cases.map(row=>row.member));
 expect(mine).toEqual(JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout));
 expect(policy.roots).toEqual(expect.arrayContaining(fixture.policy.roots));
});

test("the policy copies every tracked source folder the framework imports from outside itself: a file read by relative import is never missing from a snapshot",()=>{
 const pattern="(\\.\\./)+\\.[A-Za-z][A-Za-z0-9_-]*/[^\"'`]+",sources=git("grep","-lE","-e",pattern,"--","🧰️framework",":(exclude)**/🧪️tests/**").stdout.split("\n").filter(Boolean),missing:string[]=[];
 expect(sources.length).toBeGreaterThan(0);
 for(const source of sources)for(const match of readFileSync(join(root,source),"utf8").matchAll(/["'`]((?:\.\.\/)+\.[A-Za-z][A-Za-z0-9_-]*\/[^"'`]+)["'`]/gu)){
  const target=relative(root,resolve(dirname(join(root,source)),match[1]!));
  if(!target.startsWith("..")&&git("ls-files","--error-unmatch","--",target).status===0&&!snapshotInClosureV1(target,["🔌️plugins"],policy as SnapshotPolicyV1))missing.push(source+" -> "+target);
 }
 expect(missing).toEqual([]);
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

test("every Cargo path dependency and workspace member of the checkout has its manifest and sources in the snapshot closure",()=>{
 const seeds=git("ls-files","-z","--","Cargo.toml","*/Cargo.toml").stdout.split("\0").filter(name=>name!==""&&name.split("/").length<=2&&!name.startsWith(".")),heavy=["🔌️plugins"];
 const reached=tomlReach(root,seeds);
 expect(reached.length).toBeGreaterThan(1000);
 const listing=snapshotEnumerateV1(root,heavy,policy as SnapshotPolicyV1),owners=new Set(reached.filter(directory=>!directory.split("/").some(part=>heavy.includes(part)))),missing:string[]=[];
 for(const file of git("ls-files","-z","--","*Cargo.toml","*/src/*").stdout.split("\0").filter(Boolean)){
  const parts=file.split("/"),directory=parts.slice(0,parts[parts.length-1]==="Cargo.toml"?-1:parts.lastIndexOf("src")).join("/");
  if(owners.has(directory)&&!listing.has(file))missing.push(file);
 }
 expect(missing.slice(0,5)).toEqual([]);
},60000);
