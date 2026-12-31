import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {closeSync,openSync,renameSync,rmdirSync,existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync,linkSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeDirectoryAnchorBytesV1,nativeDirectoryLayoutV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {selectAnchoredNativeStorageBackendV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧭️selection/🟦️.ts";
import * as retire from "../🟦️.ts";
import {observeOriginalCompilerCaseV1,quarantineOrphanedCompilerStoreV1,retireFoldSafeOriginalCompilerV1,retireOrphanedOriginalCompilerV1,strandedCompilerStoresV1,removeQuarantinedCompilerStoreV1,selectOriginalCompilerRetirementV1} from "../🟦️.ts";
import {compilerStoreInUseV1,compilerStoreLockOwnerV1,openHoldersV1,openTableNamesV1} from "../🔒️usage.ts";
import {disposeNativeRecomputablePayloadV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const real={rename:(from:string,to:string)=>renameSync(from,to),dispose:(root:string,capsule:string,phase:never)=>disposeNativeRecomputablePayloadV1(root,capsule,100000,phase),remove:(path:string)=>rmdirSync(path),exists:(path:string)=>existsSync(path)};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as never;

test("the original compiler partition is retired exactly when it folds case and a case-sensitive lane replaces it",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.decisions){
  const oracle=db.query("select case when ?1='retiring' or ?1='fold-safe' and ?2 then 'retire' else 'keep' end as decision").get(row.original,Number(row.lane)) as {decision:string};
  expect(selectOriginalCompilerRetirementV1(row.original as never,row.lane),row.id).toBe(row.decision);expect(oracle.decision,row.id).toBe(row.decision);
 }}finally{db.close();}
});

test("the case mode of the original partition is read from its published anchor alone",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.anchors){
  const directory=mkdtempSync(join(tmpdir(),"retire-"));
  try{
   for(const file of (row as {files?:string[]}).files??[]){mkdirSync(join(directory,file,".."),{recursive:true});writeFileSync(join(directory,file),"x");}
   if(row.anchor)writeFileSync(nativeDirectoryLayoutV1(directory).anchor,nativeDirectoryAnchorBytesV1(row.anchor as never));
   const text=row.anchor?JSON.stringify(row.anchor):"{}",oracle=db.query("select case when json_extract(?1,'$.caseFold') is not null then 'fold-safe' when json_extract(?1,'$.kind') is not null then 'sensitive' when json_array_length(?2)>0 and not exists(select 1 from json_each(?2) where value in ('fixed.dir','fixed.dmg','image.json','storage-events.jsonl')) then 'orphaned' else 'absent' end as mode").get(text,JSON.stringify(((row as {files?:string[]}).files??[]).map(file=>file.split('/')[0]))) as {mode:string};
   expect(observeOriginalCompilerCaseV1(directory),row.id).toBe(row.observed);expect(oracle.mode,row.id).toBe(row.observed);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }}finally{db.close();}
});

test("an unreadable anchor is refused instead of being taken for an absent partition",()=>{
 const directory=mkdtempSync(join(tmpdir(),"retire-"));
 try{writeFileSync(nativeDirectoryLayoutV1(directory).anchor,"not an anchor");expect(()=>observeOriginalCompilerCaseV1(directory)).toThrow();}finally{rmSync(directory,{recursive:true,force:true});}
});

test("retirement runs the whole-cache reset only for a decided retirement and reports what it did",async()=>{
 for(const row of fixture.decisions){
  let resets=0;
  const retired=await retireFoldSafeOriginalCompilerV1("/workspace",{} as never,control,{observe:()=>row.original as never,lane:()=>row.lane,retire:async()=>{resets++;return true;}});
  expect(resets,row.id).toBe(row.decision==="retire"?1:0);expect(retired,row.id).toBe(row.decision==="retire");
 }
 expect(await retireFoldSafeOriginalCompilerV1("/workspace",{} as never,control,{observe:()=>"fold-safe",lane:()=>true,retire:async()=>false})).toBe(false);
});

test("a darwin host without a published partition selects the mounted image, a published one keeps its owner until it is retired",()=>{
 for(const row of fixture.selection)expect(selectAnchoredNativeStorageBackendV1({platform:"darwin"},row.observed).id,row.id).toBe(row.backend);
});

test("a failed retirement keeps the partition and does not fail the setup, a cancelled one does",async()=>{
 const failing={observe:()=>"fold-safe" as const,lane:()=>true,retire:async()=>{throw Error("Directory partition capacity exceeded");}},quiet=console.error;let said="";console.error=(text:string)=>{said=text;};
 try{expect(await retireFoldSafeOriginalCompilerV1("/workspace",{} as never,control,failing)).toBe(false);expect(said).toContain("capacity exceeded");}finally{console.error=quiet;}
 const abort=new AbortController(),cancelled={signal:abort.signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as never;
 await expect(retireFoldSafeOriginalCompilerV1("/workspace",{} as never,cancelled,{...failing,retire:async()=>{abort.abort(Error("cancelled"));throw Error("late");}})).rejects.toThrow();
});

test("a compiler store is in use while a lane lock has a live owner or a process holds a file, and when that cannot be told",()=>{
 for(const row of fixture.usage){
  const directory=mkdtempSync(join(tmpdir(),"usage-"));
  try{
   row.locks.forEach((lock,index)=>{mkdirSync(join(directory,"m","u","k"),{recursive:true});writeFileSync(join(directory,"m","u","k","lane-"+index+".lock"),JSON.stringify(lock));});
   expect(compilerStoreInUseV1(directory,pid=>row.alive.includes(pid),()=>row.holders===null?undefined:row.holders),row.id).toBe(row.inUse);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("a lock owner is the process that wrote it, never a later process with the same pid",()=>{
 for(const row of fixture.owners)expect(compilerStoreLockOwnerV1(100,row.startMs??undefined,()=>row.alive,()=>row.started as number|"gone"|"unknown"),row.id).toBe(row.owner);
});

test("the open-file table is searched for the directory itself and everything below it",()=>{
 for(const row of fixture.openTables)expect(openTableNamesV1(row.table,row.directory),row.id).toBe(row.held);
 if(process.platform==="win32")return;
 const directory=mkdtempSync(join(tmpdir(),"open-")),file=join(directory,"held");writeFileSync(file,"x");
 try{
  expect(openHoldersV1(directory)).toBe(false);
  const held=openSync(file,"r");
  try{expect(spawnSync("lsof",["-t","--",file],{encoding:"utf8"}).stdout.trim()).toBe(String(process.pid));expect(openHoldersV1(directory)).toBe(true);}finally{closeSync(held);}
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an anchor-less store is quarantined and removed, hard links included, only while nothing uses it",async()=>{
 const base=mkdtempSync(join(tmpdir(),"orphan-")),store=join(base,"r");
 try{
  mkdirSync(join(store,"m","u","l"),{recursive:true});writeFileSync(join(store,"m","u","l","out"),"x");linkSync(join(store,"m","u","l","out"),join(store,"m","u","l","out2"));
  expect(await quarantineOrphanedCompilerStoreV1(store,control,{...real,inUse:()=>true})).toBe(false);
  expect(existsSync(join(store,"m","u","l","out"))).toBe(true);expect(existsSync(store+".orphaned")).toBe(false);
  let calls=0;
  expect(await quarantineOrphanedCompilerStoreV1(store,control,{...real,inUse:path=>path.endsWith(".orphaned")&&++calls>0})).toBe(false);
  expect(existsSync(store)).toBe(true);expect(existsSync(store+".orphaned")).toBe(false);
  expect(await quarantineOrphanedCompilerStoreV1(store,control,{...real,inUse:()=>false})).toBe(true);
  expect(existsSync(store)).toBe(false);expect(existsSync(store+".orphaned")).toBe(false);
  expect(await quarantineOrphanedCompilerStoreV1(store,control,{...real,inUse:()=>false})).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("an interrupted quarantine resumes",async()=>{
 const base=mkdtempSync(join(tmpdir(),"orphan-")),store=join(base,"r");
 try{
  mkdirSync(store+".orphaned/m",{recursive:true});writeFileSync(store+".orphaned/m/f","x");
  expect(await quarantineOrphanedCompilerStoreV1(store,control,{...real,inUse:()=>false})).toBe(true);
  expect(existsSync(store+".orphaned")).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("stranded quarantines of failed births are found by name and removed beside the lane, never while in use",async()=>{
 expect(strandedCompilerStoresV1("/c/b/r",()=>["r","r-stranded-1797576499240","r-stranded-x","p-stranded-1","r.orphaned","r-stranded-12"])).toEqual(["/c/b/r-stranded-1797576499240","/c/b/r-stranded-12"]);
 const base=mkdtempSync(join(tmpdir(),"stranded-")),quarantine=join(base,"r-stranded-1");
 try{
  mkdirSync(join(quarantine,"m"),{recursive:true});writeFileSync(join(quarantine,"m","a"),"x");linkSync(join(quarantine,"m","a"),join(quarantine,"m","b"));
  expect(await removeQuarantinedCompilerStoreV1(quarantine,control,{...real,inUse:()=>true})).toBe(false);expect(existsSync(quarantine)).toBe(true);
  expect(await removeQuarantinedCompilerStoreV1(quarantine,control,{...real,inUse:()=>false})).toBe(true);expect(existsSync(quarantine)).toBe(false);
  const seen:string[]=[],ports={setAside:()=>undefined,undeclared:()=>[]};
  expect(await retireOrphanedOriginalCompilerV1("/nonexistent-workspace",control,{...ports,lane:()=>true,stranded:()=>["/s1","/s2"],remove:async path=>{seen.push(path);return path==="/s1";}})).toBe(false);
  expect(seen).toEqual(["/s1","/s2"]);
  expect(await retireOrphanedOriginalCompilerV1("/nonexistent-workspace",control,{...ports,lane:()=>false,stranded:()=>["/s1"],remove:async()=>true})).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a store set aside goes only when every name in it is declared rebuildable",async()=>{
 const db=new Database(":memory:"),quiet=console.error;let said="";console.error=(text:string)=>{said+=text+"\n";};
 try{for(const row of fixture.setAside){
  const base=mkdtempSync(join(tmpdir(),"aside-")),aside=join(base,"r.orphaned");
  try{
   mkdirSync(aside);for(const name of row.top){mkdirSync(join(aside,name));if(name!=="m")writeFileSync(join(aside,name,"f"),"x");}
   for(const name of row.mounted)writeFileSync(join(aside,"m",name),"x");
   const oracle=db.query("select value as name from json_each(?1) where value<>'m' union all select 'm/'||value from json_each(?2) where value not in (select value from json_each(?3)) order by 1").all(JSON.stringify(row.top),JSON.stringify(row.mounted),JSON.stringify(fixture.declared)) as {name:string}[];
   expect(oracle.map(found=>found.name),row.id).toEqual(row.undeclared);
   expect(retire.undeclaredSetAsideNamesV1(aside),row.id).toEqual(row.undeclared);
   said="";
   const gone=await retireOrphanedOriginalCompilerV1("/nonexistent-workspace",control,{lane:()=>true,setAside:()=>aside,undeclared:path=>retire.undeclaredSetAsideNamesV1(path),stranded:()=>[],remove:(path,phase)=>removeQuarantinedCompilerStoreV1(path,phase,{...real,inUse:()=>false} as never)});
   expect(gone,row.id).toBe(row.undeclared.length===0);expect(existsSync(aside),row.id).toBe(row.undeclared.length>0);
   for(const name of row.undeclared)expect(said,row.id).toContain(name);
  }finally{rmSync(base,{recursive:true,force:true});}
 }}finally{console.error=quiet;db.close();}
});

test("the setup leaves the plain store of repo cargo where it is while no build runs",async()=>{
 const base=mkdtempSync(join(tmpdir(),"plain-")),workspace=join(base,"w"),store=join(workspace,".cache","b","r"),out=join(store,"m","u","l","out");
 try{
  mkdirSync(join(out,".."),{recursive:true});writeFileSync(out,"x");
  expect(observeOriginalCompilerCaseV1(store)).toBe("orphaned");
  await retireOrphanedOriginalCompilerV1(workspace,control,{lane:()=>true,observe:observeOriginalCompilerCaseV1,quarantine:(directory:string,phase:never)=>quarantineOrphanedCompilerStoreV1(directory,phase,{...real,inUse:()=>false} as never),setAside:()=>undefined,undeclared:()=>[],stranded:()=>[],remove:async()=>true} as never);
  expect(existsSync(out)).toBe(true);expect(existsSync(store+".orphaned")).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});
