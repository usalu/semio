import {httpRemoteExecutionContentV1} from "../../../../🌐️remote-execution/🗄️content/🟦️.ts";
import {checkoutContentRecoveryV1} from "../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import zeroBound from "./zero-bound.json" with {type:"json"};
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasGuardV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {createRemoteCacheHandlerV1} from "../../../🖥️server/🟦️.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-law-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const body=(bytes:Uint8Array)=>(async function*(){yield bytes;})(),sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const varint=(value:number):number[]=>{const out:number[]=[];let rest=value;while(rest>=0x80){out.push((rest&0x7f)|0x80);rest=Math.floor(rest/0x80);}out.push(rest);return out;};
const named=(files:readonly {path:string;bytes:Uint8Array}[]):Uint8Array<ArrayBuffer>=>{
 const parts:number[]=[];
 for(const file of files){const text=new TextEncoder().encode(sha(file.bytes)),path=new TextEncoder().encode(file.path),digest=[0x0a,0x40,...text,0x10,...varint(file.bytes.length)],entry=[0x0a,...varint(path.length),...path,0x12,...varint(digest.length),...digest];parts.push(0x12,...varint(entry.length),...entry);}
 return new Uint8Array(parts);
};
const retention=(minimumAgeMilliseconds:number)=>({minimumAgeMilliseconds,targetHours:48,consistencyBatch:100,dropLogBytes:1048576});
const setup=async(minimumAgeMilliseconds:number,bound:number|(()=>number))=>{
 const root=directory("cas"),policy={...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}};
 const guard=createCasGuardV1({root,policy,partition:()=>({partition:"consistency-fixture",totalBytes:2**40,freeBytes:2**39})});
 const host=createCasStoreV1({root,policy,guard}),store=await RemoteCacheStoreV1.open({directory:directory("store"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:typeof bound==="number"?()=>bound:bound,retention:retention(minimumAgeMilliseconds)});
 return {host,store};
};
const publish=async(store:RemoteCacheStoreV1,name:string,size:number)=>{
 const blob=new TextEncoder().encode(name.repeat(size)),result=named([{path:"out/lib.rlib",bytes:blob}]),hash=sha(blob);
 expect(await store.put("main","cas",hash,body(blob),{mode:"content",verify:true,declaredLength:blob.length})).toMatch(/created|exists/u);
 const key=sha(new TextEncoder().encode("ac-"+name));
 return {key,hash,outcome:await store.put("main","ac",key,body(result),{mode:"replace",declaredLength:result.length})};
};

test("a blob that left the host store makes its action result dangling: the check names it, the repair and the next collection drop it and the ledger counts the drop",async()=>{
 const {host,store}=await setup(0,2**30),first=await publish(store,"alpha",40),second=await publish(store,"beta",40);
 expect(first.outcome).toBe("created");
 expect((await store.verifyConsistency(false)).dangling).toEqual([]);
 await rm(host.objectPath(first.hash));
 const found=await store.verifyConsistency(false);
 expect(found.dangling).toEqual([`main/ac/${first.key.slice(0,2)}/${first.key}`]);
 expect((await store.read("main","ac",first.key))).toBeDefined();
 await store.collect();
 expect(await store.read("main","ac",first.key)).toBeUndefined();
 expect(await store.read("main","ac",second.key)).toBeDefined();
 expect(store.usage().retained?.drops.dangling).toBe(1);
 await rm(host.objectPath(second.hash));
 expect(await store.verifyConsistency(true)).toMatchObject({checked:1,repaired:1});
 expect(await store.read("main","ac",second.key)).toBeUndefined();
 await store.close();
});

test("an action result put without a slot gets a sidecar, so its blobs are known and pinned after a restart",async()=>{
 const {host,store}=await setup(86400000,2**30),entry=await publish(store,"gamma",30);
 expect(store.usage().slotted).toBe(1);
 await store.collect();
 await store.close();
 const again=await RemoteCacheStoreV1.open({directory:store["options"].directory,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>2**30,retention:retention(86400000)});
 expect(await again.pinLive()).toBe(1);
 expect(await again.read("main","ac",entry.key)).toBeDefined();
 await again.close();
});

test("a used budget evicts the oldest entries even below the minimum age, never refuses a put for retention and refuses only an entry larger than the whole bound",async()=>{
 const {store}=await setup(86400000,1.5*4096),names=["a","b","c"],keys:string[]=[];
 for(const name of names){keys.push((await publish(store,name.repeat(5),50)).key);await new Promise<void>(done=>setTimeout(done,20));}
 await new Promise<void>(done=>setTimeout(done,120));
 await store.collect();
 expect(store.usage().evictedEntries).toBeGreaterThanOrEqual(2);
 expect(await store.read("main","ac",keys[0]!),"the oldest entry left although it is below the minimum age").toBeUndefined();
 expect(await store.read("main","ac",keys[2]!),"the newest stays").toBeDefined();
 const blob=new TextEncoder().encode("late".repeat(10));
 expect(await store.put("main","cas",sha(blob),body(blob),{mode:"content",verify:true,declaredLength:blob.length})).toBe("created");
 const huge=new TextEncoder().encode("h".repeat(8000));
 expect(await store.put("main","cas",sha(huge),body(huge),{mode:"content",verify:true,declaredLength:huge.length})).toBe("too-large");
 const handler=createRemoteCacheHandlerV1({store,tokens:{},defaultInstance:"main"});
 const response=await handler(new Request("http://127.0.0.1/cas/"+sha(huge),{method:"PUT",body:huge,headers:{"content-length":String(huge.length)}}),"127.0.0.1");
 expect(response.status).toBe(413);
 expect(await response.text()).toBe("Entry exceeds the maximum entry size: declared 8000 bytes, entry limit 4194304 bytes, CAS bound 6144 bytes\n");
 await store.close();
});

test("interleaved puts, collections and blob losses never leave a readable action result without its blobs",async()=>{
 const {host,store}=await setup(0,400),keys:{key:string;hash:string}[]=[];
 const work=Array.from({length:12},async(_,index)=>{
  const entry=await publish(store,`n${index}`,30+index);keys.push(entry);
  if(index%3===0)await rm(host.objectPath(entry.hash)).catch(()=>undefined);
  if(index%2===0)await store.collect();
 });
 await Promise.all(work);await store.collect();
 const report=await store.verifyConsistency(true);
 expect(report.checked).toBeGreaterThanOrEqual(0);
 expect((await store.verifyConsistency(false)).dangling).toEqual([]);
 for(const {key,hash} of keys)if(await store.read("main","ac",key)!==undefined)expect(await host.has([hash])).toEqual([true]);
 await store.close();
});

test("zero CAS room preserves retry and a recovered bound accepts the same bytes",async()=>{
 let bound=0;
 const {store}=await setup(0,()=>bound);
 const handler=createRemoteCacheHandlerV1({store,tokens:{},defaultInstance:"main"});
 const put=(size:number)=>{
  const bytes=new Uint8Array(size);
  return handler(new Request("http://127.0.0.1/cas/"+sha(bytes),{method:"PUT",body:bytes,headers:{"content-length":String(size)}}),"127.0.0.1");
 };
 try{
  await store.collect();
  expect((await put(store.maximumEntryBytes+1)).status).toBe(zeroBound.oversizedStatus);
  const closed=await put(zeroBound.requestBytes);
  expect(closed.status).toBe(zeroBound.closed.status);
  expect(closed.headers.get("retry-after")).toBe(zeroBound.closed.retryAfter);
  bound=zeroBound.recoveredBytes;
  await store.collect();
  expect((await put(zeroBound.requestBytes)).status).toBe(zeroBound.recoveredStatus);
 }finally{await store.close();}
});

test("checkout bytes cross the HTTP store boundary after one bounded relief wait",async()=>{
 let bound=0,clock=0;
 const {store}=await setup(0,()=>bound);
 const handler=createRemoteCacheHandlerV1({store,tokens:{},defaultInstance:"main"});
 const statuses:number[]=[];
 const server=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
  const response=await handler(request,"127.0.0.1");
  if(request.method==="PUT")statuses.push(response.status);
  return response;
 }});
 try{
  await store.collect();
  const http=httpRemoteExecutionContentV1({endpoint:server.url.origin,retries:0});
  const client=checkoutContentRecoveryV1(http,()=>clock,async delay=>{
   clock+=delay;
   bound=zeroBound.recoveredBytes;
   await store.collect();
  },{retryStoreFull:true});
  const bytes=new Uint8Array(zeroBound.requestBytes).fill(23),digest={hash:sha(bytes),size:bytes.length};
  await client.write("",digest,bytes);
  expect(statuses).toEqual([zeroBound.closed.status,zeroBound.recoveredStatus]);
  expect(clock).toBeGreaterThan(0);
  expect(await client.read("",digest)).toEqual(bytes);
 }finally{await server.stop(true);await store.close();}
});
