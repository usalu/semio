import {expect,test} from "bun:test";
import {IndexedDbDouble} from "../../👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import {browserBlobStore} from "../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import {EncodeJob} from "../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import {imageReferenceLines} from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import {keepBrowserImagesV1} from "../🫧️images/🟦️.ts";
import {browserCustodyHolderV1,withBrowserCustodyV1} from "../🔒️custody/🟦️.ts";
const browserBlobHolderV1=(id:string)=>browserCustodyHolderV1(id,1);
const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
const keep=(blobs:Parameters<typeof keepBrowserImagesV1>[0],id:string,lines:readonly string[],signal?:AbortSignal,announce?:Parameters<typeof keepBrowserImagesV1>[4],source?:Parameters<typeof keepBrowserImagesV1>[5],missing?:Parameters<typeof keepBrowserImagesV1>[6])=>withBrowserCustodyV1(locks,id,permit=>keepBrowserImagesV1(blobs,id,lines,signal,announce,source,missing,{generation:1,permit}));

const encoded=new Map<string,Uint8Array>();
const job=new EncodeJob(1,1);job.step(Uint8Array.of(1,2,3,255),encoded,Number.MAX_SAFE_INTEGER);
const lines=imageReferenceLines([job.result!]);

test("every blob an image names is pinned under the document and survives the cache",async()=>{
 const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 await blobs.cache([...encoded].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes})));
 const kept=await keep(blobs,"doc",lines);
 expect(kept.length).toBeGreaterThan(0);
 for(const hash of kept)expect((await blobs.get(hash))!.pinned).toBe(true);
 expect(await blobs.holders()).toEqual([browserBlobHolderV1("doc")]);
 await keep(blobs,"copy",lines);
 await blobs.acknowledge(browserBlobHolderV1("doc"));
 for(const hash of kept)expect((await blobs.get(hash))!.pinned).toBe(true);
});

test("an image that is not on this device refuses the save",async()=>{
 const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 await expect(keep(blobs,"doc",lines)).rejects.toThrow("not on this device");
 expect(await blobs.holders()).toEqual([]);
});


test("an archive restore can only hand off the identical tree from its own holder", async () => {
 const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 const input=[...encoded].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes}));
 const hashes=new Set(encoded.keys());
 await blobs.cache(input);
 await expect(keep(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes})).rejects.toThrow("browser-archive.source-custody");
 await blobs.pin("foreign",input);
 await expect(keep(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes})).rejects.toThrow("browser-archive.source-custody");
 await blobs.pin("restore",input);
 await expect(keep(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes:new Set()})).rejects.toThrow("browser-archive.source-roster");
 expect(await blobs.holders()).toEqual(["foreign","restore"]);
 expect(await keep(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes})).toEqual([...hashes].sort());
 expect(await blobs.holders()).toEqual([browserBlobHolderV1("doc"),"foreign","restore"]);
});

test("a write that must not wait on a file stores and still names the missing one",async()=>{
 const told:string[]=[],blobs={get:async()=>undefined,pin:async()=>{},hold:async()=>[]};
 const line="a".repeat(64)+":1b";
 const kept=await keep(blobs,"doc",[line],undefined,undefined,undefined,hash=>told.push(hash));
 expect([kept,told]).toEqual([["a".repeat(64)],["a".repeat(64)]]);
});

test("an active custody scope pins the complete image tree under its generation holder",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts"),{withBrowserCustodyV1,browserCustodyHolderV1}=await import("../🔒️custody/🟦️.ts");
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 await blobs.cache([...encoded].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes})));
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{const {generation}=await store.reserveCustody("doc",permit);await store.createReserved("doc","D","s.draw",undefined,generation,permit);
  await keepBrowserImagesV1(blobs,"doc",lines,undefined,undefined,undefined,undefined,{generation,permit});
  expect(await blobs.holders()).toEqual([browserCustodyHolderV1("doc",generation)]);
 });
});

test("temporary file image scopes release separately and preserve document custody",async()=>{
 const {withTemporaryBrowserImagesV1}=await import("../🫧️images/🟦️.ts");const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 const input=[...encoded].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes}));await blobs.pin("browser-custody:3:doc:1",input);
 let release!:()=>void,entered!:()=>void;const paused=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<void>(resolve=>{entered=resolve;});
 const first=withTemporaryBrowserImagesV1(blobs,lines,undefined,async hashes=>{expect(hashes.length).toBeGreaterThan(0);entered();await paused;throw Error("cancelled");});await started;
 await withTemporaryBrowserImagesV1(blobs,lines,undefined,async()=>{const holders=await blobs.holders();expect(holders.filter(holder=>holder.startsWith("browser-file:")).length).toBe(2);});
 expect((await blobs.holders()).filter(holder=>holder.startsWith("browser-file:")).length).toBe(1);release();await expect(first).rejects.toThrow("cancelled");
 expect(await blobs.holders()).toEqual(["browser-custody:3:doc:1"]);
});

test("document image pins refuse missing custody before touching blobs",async()=>{
 const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});await blobs.cache([...encoded].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes})));
 await expect((keepBrowserImagesV1 as Function)(blobs,"doc",lines)).rejects.toThrow();expect(await blobs.holders()).toEqual([]);
});

test("retained blob-release receipt leaves exact retirement retryable",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts"),{recoverBrowserCustodyV1}=await import("../🔒️custody/🧹️recovery/🟦️.ts");
 const db=new IndexedDbDouble(),blobs=browserBlobStore({factory:db.factory}),store=await createBrowserStoreV1(memoryRecordStoreV1()),[hash,bytes]=[...encoded][0]!;
 await withBrowserCustodyV1(locks,"doc",async permit=>{const {generation}=await store.reserveCustody("doc",permit),holder=browserCustodyHolderV1("doc",generation);
  await blobs.pin(holder,[{hash,bytes,mediaType:"application/octet-stream"}]);await blobs.pin("shared",[{hash,bytes,mediaType:"application/octet-stream"}]);
  expect(await store.retirePendingCustody("doc",generation,permit)).toBe(true);
  await expect(recoverBrowserCustodyV1(store,{acknowledge:async()=>({released:0,retained:1})},"doc",permit)).rejects.toThrow();expect((await store.readRetiringCustody("doc",permit))?.generation).toBe(generation);expect(await blobs.holders()).toContain(holder);
  await recoverBrowserCustodyV1(store,blobs,"doc",permit);expect(await store.readRetiringCustody("doc",permit)).toBeNull();expect(await blobs.holders()).toEqual(["shared"]);expect((await blobs.get(hash))?.pinned).toBe(true);
 });
});
