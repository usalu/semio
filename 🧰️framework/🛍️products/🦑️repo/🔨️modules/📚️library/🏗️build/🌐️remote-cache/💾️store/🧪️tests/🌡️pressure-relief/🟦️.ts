/** 🌡️ Contract: after the host store refused a write at its cap, the next writes wait (bounded) for the relief that refusal started instead of meeting the same cap, and a calm store never waits. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CasCapRefusalV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {CAPACITY_RELIEF_WAIT_MILLISECONDS_V1,RemoteCacheStoreV1} from "../../🟦️.ts";
import {bodyV1,sha256V1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-relief-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const sleep=(milliseconds:number)=>new Promise<void>(done=>{setTimeout(done,milliseconds);});

const open=async(events:string[],reliefMilliseconds:number,refusals:{left:number})=>{
 const original=createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0}}),
  host={...original,putChecked:async(...args:Parameters<typeof original.putChecked>)=>{if(refusals.left>0){refusals.left--;events.push("refused");throw new CasCapRefusalV1(2,1);}events.push("put");return original.putChecked(...args);}} as typeof original;
 return RemoteCacheStoreV1.open({identity:"relief",directory:directory("store"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:async()=>{events.push("relief-start");await sleep(reliefMilliseconds);events.push("relief-end");return 2**30;},retention,startupScan:"await" as const});
};
const putBlob=(store:RemoteCacheStoreV1,text:string)=>{const bytes=new TextEncoder().encode(text);return store.put("main","cas",sha256V1(bytes),bodyV1(bytes),{mode:"keep",verify:true,declaredLength:bytes.length});};

test("a write that follows a capacity refusal waits for the relief that refusal started, then meets the room",async()=>{
 const events:string[]=[],store=await open(events,300,{left:1});
 expect(await putBlob(store,"first")).toBe("capacity");
 const second=await putBlob(store,"second");
 expect(second).toBe("created");
 expect(events.indexOf("relief-end"),events.join(",")).toBeGreaterThan(-1);
 expect(events.lastIndexOf("put")).toBeGreaterThan(events.indexOf("relief-end"));
 await store.close();
});

test("a calm store never waits: without a refusal the write goes straight to the host store",async()=>{
 const events:string[]=[],store=await open(events,300,{left:0}),begin=Date.now();
 expect(await putBlob(store,"calm")).toBe("created");
 expect(events[0]).toBe("put");expect(events).not.toContain("relief-end");
 expect(Date.now()-begin).toBeLessThan(CAPACITY_RELIEF_WAIT_MILLISECONDS_V1);
 await store.close();
});
