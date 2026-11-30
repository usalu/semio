/** 🧽️ Contract: a blob the server created that no entry claimed within the grace is offered back to the host store and removed, a blob an entry claimed stays, and nothing is removed before the grace ends. */
import {afterAll,expect,spyOn,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {REMOTE_CACHE_ORPHANS_V1} from "../../../🧽️orphans/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {bodyV1,publishEntryV1,sha256V1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-orphans-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const open=(host:ReturnType<typeof createCasStoreV1>)=>RemoteCacheStoreV1.open({identity:"orphans",directory:directory("store"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>2**30,retention,startupScan:"await" as const});
const world=()=>createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}});
const orphan=async(store:RemoteCacheStoreV1,name:string)=>{const blob=new TextEncoder().encode(name.repeat(40)),hash=sha256V1(blob);await store.put("main","cas",hash,bodyV1(blob),{mode:"content",verify:true,declaredLength:blob.length});return hash;};
const settle=async()=>{for(let turn=0;turn<20;turn++)await new Promise<void>(done=>setTimeout(done,5));};

test("an unclaimed blob leaves the host store after the grace, a claimed blob and a young blob stay",async()=>{
 const host=world(),store=await open(host),real=Date.now(),clock=spyOn(Date,"now");
 try{
  clock.mockImplementation(()=>real);
  const claimed=(await publishEntryV1(store,"claimed")).hashes[0]!,lonely=await orphan(store,"lonely");
  expect((await host.has([claimed,lonely])),"both blobs are stored").toEqual([true,true]);
  clock.mockImplementation(()=>real+REMOTE_CACHE_ORPHANS_V1.graceMs-1000);
  const young=await orphan(store,"young");await settle();
  expect(await host.has([claimed,lonely,young]),"before the grace nothing leaves").toEqual([true,true,true]);
  clock.mockImplementation(()=>real+REMOTE_CACHE_ORPHANS_V1.graceMs+REMOTE_CACHE_ORPHANS_V1.throttleMs+1);
  await orphan(store,"trigger");await settle();
  expect(await host.has([claimed,lonely,young]),"the unclaimed blob left, the claimed and the young blob stay").toEqual([true,false,true]);
 }finally{clock.mockRestore();await store.close();}
});

test("a blob an entry claims after it was uploaded is never offered back",async()=>{
 const host=world(),store=await open(host),real=Date.now(),clock=spyOn(Date,"now");
 try{
  clock.mockImplementation(()=>real);
  const blob=new TextEncoder().encode("late-".repeat(40)),hash=sha256V1(blob);
  await store.put("main","cas",hash,bodyV1(blob),{mode:"content",verify:true,declaredLength:blob.length});
  const {actionResultOfV1}=await import("../🧰️entries.ts"),result=actionResultOfV1([blob]),key=sha256V1(new TextEncoder().encode("ac-late"));
  await store.put("main","ac",key,bodyV1(result),{mode:"replace",declaredLength:result.length});
  clock.mockImplementation(()=>real+10*REMOTE_CACHE_ORPHANS_V1.graceMs);
  await orphan(store,"trigger");await settle();
  expect(await host.has([hash])).toEqual([true]);
 }finally{clock.mockRestore();await store.close();}
});
