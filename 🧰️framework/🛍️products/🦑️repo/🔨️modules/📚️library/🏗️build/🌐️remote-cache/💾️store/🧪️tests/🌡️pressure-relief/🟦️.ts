/** 🌡️ Contract: after the host store refused a write at its cap, the next writes wait (bounded) for the relief that refusal started instead of meeting the same cap, and a calm store never waits. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readdirSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CasCapRefusalV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import {Database} from "bun:sqlite";
import {createCasGuardV1,resetCasGuardsV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import {CAS_ADMISSION_V1} from "../../../../🗄️cas/⚖️budget/🟦️.ts";
import {casReserveBytesV1} from "../../../../🗄️cas/🌡️partition/🟦️.ts";
import vector from "./reserve.json" with {type:"json"};
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {CAPACITY_RELIEF_WAIT_MILLISECONDS_V1,RemoteCacheStoreV1} from "../../🟦️.ts";
import {bodyV1,noiseV1,publishEntryV1,sha256V1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-relief-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const sleep=(milliseconds:number)=>new Promise<void>(done=>{setTimeout(done,milliseconds);});

const open=async(events:string[],reliefMilliseconds:number,refusals:{left:number})=>{
 const original=createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0}}),
  host={...original,putChecked:async(...args:Parameters<typeof original.putChecked>)=>{if(refusals.left>0){refusals.left--;events.push("refused");throw new CasCapRefusalV1(2,1);}events.push("put");return original.putChecked(...args);}} as typeof original;
 return RemoteCacheStoreV1.open({identity:"relief",directory:directory("store"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:async(fresh)=>{if(fresh!==undefined)events.push(`incoming:${fresh.capBytes}:${fresh.reserveBytes}`);events.push("relief-start");await sleep(reliefMilliseconds);events.push("relief-end");return 2**30;},retention,startupScan:"await" as const});
};
const putBlob=(store:RemoteCacheStoreV1,text:string)=>{const bytes=new TextEncoder().encode(text);return store.put("main","cas",sha256V1(bytes),bodyV1(bytes),{mode:"keep",verify:true,declaredLength:bytes.length});};

test("a write that follows a capacity refusal waits for the relief that refusal started, then meets the room",async()=>{
 const events:string[]=[],store=await open(events,300,{left:1});
 expect(await putBlob(store,"first")).toBe("capacity");
 const second=await putBlob(store,"second");
 expect(second).toBe("created");
 expect(events.indexOf("relief-end"),events.join(",")).toBeGreaterThan(-1);
 expect(events).toContain("incoming:5:5");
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

test("a projected write at the reserve frees an eligible cache entry before its retry",async()=>{
 const sql=new Database(":memory:");try{expect((sql.query("select ? - ? < ? as into_reserve").get(vector.free,vector.incoming,vector.reserve) as {into_reserve:number}).into_reserve).toBe(1);}finally{sql.close();}
 resetCasGuardsV1();const root=directory("cas-projected"),policy={...CAS_POLICY_V1,minAgeMs:0},total=100000*2**20,reserve=casReserveBytesV1(policy,{totalBytes:total,role:"worker"});
 const stored=()=>{const base=join(root,"v1","o");let sum=0;for(const shard of existsSync(base)?readdirSync(base):[])for(const file of readdirSync(join(base,shard)))sum+=statSync(join(base,shard,file)).size;return sum;};let baseline=0,pressure=false;
 const guard=createCasGuardV1({root,policy,refuseOverCap:true,partition:()=>({partition:"/v",totalBytes:total,freeBytes:pressure?reserve+baseline-stored():Math.floor(total/2),role:"worker"}),usage:async()=>stored()}),host=createCasStoreV1({root,policy,guard,refuseOverCap:true});
 const store=await RemoteCacheStoreV1.open({identity:"projected",directory:directory("store-projected"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:20,blobBoundBytes:upload=>upload===undefined?2**30:350000,retention:{...retention,minimumAgeMilliseconds:0},startupScan:"await"});
 try{const entry=await publishEntryV1(store,"eligible",1,0,label=>noiseV1(label,440000));await sleep(100);await store.collect();baseline=stored();expect(baseline).toBeGreaterThan(vector.incoming);pressure=true;const payload=noiseV1("incoming",vector.incoming),put=()=>store.put("main","cas",sha256V1(payload),bodyV1(payload),{mode:"keep",verify:true,declaredLength:payload.length});expect(await put()).toBe("capacity");await sleep(250);expect(await put()).toBe("created");expect(existsSync(host.objectPath(entry.hashes[0]!))).toBe(false);expect(reserve+baseline-stored()).toBeGreaterThanOrEqual(reserve);}finally{await store.close();}
});

test("a claimed entry stays protected when projected reserve relief has no eligible data",async()=>{
 resetCasGuardsV1();const root=directory("cas-protected"),policy={...CAS_POLICY_V1,minAgeMs:0},total=100000*2**20,reserve=casReserveBytesV1(policy,{totalBytes:total,role:"worker"});
 const stored=()=>{const base=join(root,"v1","o");let sum=0;for(const shard of existsSync(base)?readdirSync(base):[])for(const file of readdirSync(join(base,shard)))sum+=statSync(join(base,shard,file)).size;return sum;};let baseline=0,pressure=false;
 const guard=createCasGuardV1({root,policy,refuseOverCap:true,partition:()=>({partition:"/v",totalBytes:total,freeBytes:pressure?reserve+baseline-stored():Math.floor(total/2),role:"worker"}),usage:async()=>stored()}),host=createCasStoreV1({root,policy,guard,refuseOverCap:true});
 const store=await RemoteCacheStoreV1.open({identity:"protected",directory:directory("store-protected"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:20,blobBoundBytes:()=>2**30,retention:{...retention,minimumAgeMilliseconds:0},claimed:()=>true,startupScan:"await"});
 try{const entry=await publishEntryV1(store,"protected",1,0,label=>noiseV1(label,440000));await sleep(100);await store.collect();baseline=stored();pressure=true;const payload=noiseV1("incoming",vector.incoming),put=()=>store.put("main","cas",sha256V1(payload),bodyV1(payload),{mode:"keep",verify:true,declaredLength:payload.length});expect(await put()).toBe("capacity");await sleep(250);expect(await put()).toBe("capacity");expect(existsSync(host.objectPath(entry.hashes[0]!))).toBe(true);}finally{await store.close();}
});

test("a partition a little under its reserve leaves no room for the blobs of the entries, yet a leased input of a running check is stored by the guard of the host; a result is refused, and further down both are",async()=>{
 resetCasGuardsV1();const MiB=2**20,root=directory("cas-leased"),policy={...CAS_POLICY_V1,minAgeMs:0,admissionBudgetMs:200},total=926*2**30,reserve=casReserveBytesV1(policy,{totalBytes:total,role:"cache-host"});let under=0;
 const guard=createCasGuardV1({root,policy,refuseOverCap:true,partition:()=>({partition:"/v",totalBytes:total,freeBytes:reserve-under*MiB,role:"cache-host"}),usage:async()=>48*2**30}),host=createCasStoreV1({root,policy,guard,refuseOverCap:true});
 const store=await RemoteCacheStoreV1.open({identity:"leased",directory:directory("store-leased"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:20,blobBoundBytes:()=>under>0?0:2**30,retention,startupScan:"await"});
 const put=(label:string,transient:boolean)=>{const bytes=noiseV1(label,CAS_ADMISSION_V1.controlBytes+1);return store.put("main","cas",sha256V1(bytes),bodyV1(bytes),{mode:"keep",verify:true,declaredLength:bytes.length,...transient?{transient:true}:{}});};
 try{
  under=20;await store.collect();expect(store.blobBoundBytes,"no room for blobs of entries").toBe(0);
  expect([await put("result",false),await put("input",true),await put("input-two",true)]).toEqual(["capacity","created","created"]);
  under=600;await store.collect();expect([await put("result",false),await put("input-three",true)]).toEqual(["capacity","capacity"]);
 }finally{await store.close();}
},30000);

test("concurrent refusals retain a larger outstanding relief need",async()=>{
 const events:string[]=[],store=await open(events,0,{left:0}),calls:number[]=[];let release=()=>{},arrived=0,proceed=()=>{};
 const gate=new Promise<void>(done=>{release=done;}),both=new Promise<void>(done=>{proceed=done;});
 const subject=store as any;subject.collect=(_need:number,upload:{reserveBytes:number})=>{calls.push(upload.reserveBytes);return gate;};subject.options.host.putChecked=async()=>{if(++arrived===2)proceed();await both;throw new CasCapRefusalV1(2,1,{role:"worker",reserveBytes:100,freeBytes:100});};
 try{const a=new Uint8Array(10).fill(11),b=new Uint8Array(20).fill(12),put=(bytes:Uint8Array)=>store.put("main","cas",sha256V1(bytes),bodyV1(bytes),{mode:"keep",verify:true,declaredLength:bytes.length});expect(await Promise.all([put(a),put(b)])).toEqual(["capacity","capacity"]);expect(Math.max(...calls)).toBe(20);}finally{release();await store.close();}
});
