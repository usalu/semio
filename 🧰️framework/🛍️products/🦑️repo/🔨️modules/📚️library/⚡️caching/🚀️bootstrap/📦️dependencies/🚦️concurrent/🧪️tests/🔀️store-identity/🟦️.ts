import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import * as glue from "../../💾️storage/🟦️.ts";
import * as core from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("physical store aliases share generation pins and store gates",async()=>{
 const area=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"store-id-")),store=join(area,"store"),alias=join(area,"alias"),other=join(area,"other"),leases=join(area,"leases"),signal=new AbortController().signal;
 mkdirSync(store);mkdirSync(other);mkdirSync(leases);symlinkSync(store,alias,process.platform==="win32"?"junction":"dir");
 const db=new Database(":memory:");
 try{
  const a=glue.concurrentStoreIdentityV1(store),b=glue.concurrentStoreIdentityV1(alias),c=glue.concurrentStoreIdentityV1(other);
  expect(db.query("select ?1 = ?2 equal").get(a,b)).toEqual({equal:1});expect(a).toBe(realpathSync(store));expect(a).not.toBe(c);
  await glue.withConcurrentPinsV1(leases,a,[fixture.generation],undefined,signal,async()=>{
   expect(await glue.tryConcurrentPinExclusiveV1(leases,b,fixture.generation.slice(0,20),undefined,signal)).toBeNull();
   const child=spawnSync(process.execPath,["--eval",`import * as g from ${JSON.stringify(new URL("../../💾️storage/🟦️.ts",import.meta.url).href)};const [directory,store,generation]=process.argv.slice(1);const held=await g.tryConcurrentPinExclusiveV1(directory,g.concurrentStoreIdentityV1(store),generation,undefined,new AbortController().signal);if(held)held.release();console.log(held?"acquired":"blocked");`,leases,alias,fixture.generation.slice(0,20)],{encoding:"utf8"});expect(child.status,child.stderr).toBe(0);expect(child.stdout.trim()).toBe("blocked");
   const independent=await glue.tryConcurrentPinExclusiveV1(leases,c,fixture.generation.slice(0,20),undefined,signal);expect(independent).not.toBeNull();independent!.release();
   const different=await glue.tryConcurrentPinExclusiveV1(leases,b,fixture.otherGeneration.slice(0,20),undefined,signal);expect(different).not.toBeNull();different!.release();
  });
  for(const kind of ["build","writer"] as const){const ports=glue.concurrentLeasePortsV1(leases,undefined,signal,undefined,()=>{}),first=await glue.acquireConcurrentLeaseV1(kind,a,"exclusive",ports,1000);expect(first).not.toBeNull();const blocked=await ports.acquire(core.concurrentLeaseResourceV1(kind,b),"exclusive");expect(blocked).toBeNull();first!.release();}
  const source=readFileSync(new URL("../../../💾️storage/🟦️.ts",import.meta.url),"utf8");expect(source).toContain("concurrentStoreIdentityV1(frame.store.root)");expect(source).toContain("concurrentStoreIdentityV1(store.root)");
  const retirement=readFileSync(new URL("../../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts",import.meta.url),"utf8");expect(retirement).toContain("concurrentStoreIdentityV1(context.root)");
  const gc=readFileSync(new URL("../../../../../../🏗️build/🧹️cache-gc/⌨️command/🟦️.ts",import.meta.url),"utf8");expect(gc.match(/concurrentStoreIdentityV1\(store\)/gu)?.length).toBe(2);
 }finally{db.close();rmSync(area,{recursive:true,force:true});}
});

test("two checkout roots over one machine state share the lease directory and the store identity, so their builds serialize on one lease",async()=>{
 const{repositoryLeaseDirectoryV1}=await import("../../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),state=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"machine-")),previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  mkdirSync(join(state,"shared"));process.env.SEMIO_MACHINE_STATE_DIRECTORY=join(state,"shared");
  const first=repositoryLeaseDirectoryV1(join(state,"lane-a")),second=repositoryLeaseDirectoryV1(join(state,"lane-b")),store=join(state,"store");mkdirSync(store);
  expect(first).toBe(second);
  const ports=glue.concurrentLeasePortsV1(first,undefined,new AbortController().signal,undefined,()=>{}),held=await glue.acquireConcurrentLeaseV1("build",glue.concurrentStoreIdentityV1(store),"exclusive",ports,1000);expect(held).not.toBeNull();
  expect(await glue.concurrentLeasePortsV1(second,undefined,new AbortController().signal,undefined,()=>{}).acquire(core.concurrentLeaseResourceV1("build",glue.concurrentStoreIdentityV1(store)),"exclusive")).toBeNull();
  held!.release();
 }finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;rmSync(state,{recursive:true,force:true});}
});
