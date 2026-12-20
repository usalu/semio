/** 🏎️ Contract: a store that opens over the pins its predecessor persisted measures their blobs several at a time (bounded by the file budget), never one after the other, so the start of the service that hosts the endpoint does not wait for tens of thousands of sequential stats. */
import {afterAll,expect,spyOn,test} from "bun:test";
import * as fs from "node:fs/promises";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-width-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};

test("the persisted pins of a predecessor are measured several at a time and never more than the bound",async()=>{
 const root=directory("cas"),store=directory("store"),host=createCasStoreV1({root,policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}});
 const hashes=Array.from({length:300},(_,index)=>index.toString(16).padStart(64,"0"));
 mkdirSync(join(store,"v1",".retention"),{recursive:true});writeFileSync(join(store,"v1",".retention","pinned.json"),JSON.stringify(hashes));
 const original=fs.stat;let inflight=0,peak=0,measured=0;
 const spy=spyOn(fs,"stat").mockImplementation((async(path:Parameters<typeof fs.stat>[0],...rest:unknown[])=>{
  if(!String(path).startsWith(join(root,"v1","o")))return (original as (...args:unknown[])=>Promise<Awaited<ReturnType<typeof fs.stat>>>)(path,...rest);
  measured++;inflight++;peak=Math.max(peak,inflight);
  try{await new Promise<void>(done=>setTimeout(done,2));return await (original as (...args:unknown[])=>Promise<Awaited<ReturnType<typeof fs.stat>>>)(path,...rest);}finally{inflight--;}
 }) as unknown as typeof fs.stat);
 try{
  const opened=await RemoteCacheStoreV1.open({identity:"width",directory:store,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:0,retention,startupScan:"background"} as never);
  await opened.indexed();await opened.close();
 }finally{spy.mockRestore();}
 expect(measured).toBeGreaterThanOrEqual(hashes.length);
 expect(peak).toBeGreaterThan(1);
 expect(peak).toBeLessThanOrEqual(64);
});
