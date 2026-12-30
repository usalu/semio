/** 📌️ Contract: the pins of the cache server never exceed the blob bound of its entries (one budget), the blobs of the entries a collection evicts are released and reclaimed in the same pass (the pin does not outlive the entry), and a restart pins what the predecessor left, bounded by the same bound, before the index is read. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {readCasPinsV1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {casSpaceTakenV1} from "../../../../🗄️cas/📏️space/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {publishEntryV1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-pins-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const options=(store:string,host:ReturnType<typeof createCasStoreV1>,identity:string,bound:number,extra:Partial<Parameters<typeof RemoteCacheStoreV1.open>[0]>={})=>({identity,directory:store,host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>bound,retention,startupScan:"await" as const,...extra});
const world=()=>createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}});
const sleep=(milliseconds:number)=>new Promise<void>(done=>{setTimeout(done,milliseconds);});
const bytesOf=(host:ReturnType<typeof createCasStoreV1>,hashes:Iterable<string>)=>{let total=0;for(const hash of hashes)try{total+=casSpaceTakenV1(statSync(host.objectPath(hash)));}catch{}return total;};
const names=Array.from({length:12},(_,index)=>`entry${index}`),bound=5.5*4096;

test("a collection that evicts entries over the bound releases their pins first and reclaims their blobs in the same pass, and what stays is pinned within the bound",async()=>{
 const host=world(),store=await RemoteCacheStoreV1.open(options(directory("store"),host,"live",bound)),rows=[];
 for(const name of names)rows.push(await publishEntryV1(store,name));
 await store.pinLive();
 const before=bytesOf(host,rows.flatMap(row=>row.hashes));
 expect(before).toBeGreaterThan(bound);
 await sleep(120);await store.collect();
 const kept=[];for(const row of rows)if(await store.read("main","ac",row.key)!==undefined)kept.push(row);
 expect(kept.length).toBeGreaterThan(0);expect(kept.length).toBeLessThan(rows.length);
 const pinned=await readCasPinsV1(host.root,Date.now()),mine=[...pinned.entries()].filter(([,holder])=>holder==="remote-cache-live-live").map(([hash])=>hash);
 expect(bytesOf(host,mine)).toBeLessThanOrEqual(bound);
 expect(store.usage().pins?.bytes,"the pins are counted by the space their blobs take").toBe(bytesOf(host,mine));
 for(const row of rows){
  const alive=kept.includes(row);
  expect(existsSync(host.objectPath(row.hashes[0]!)),`${row.key} blob`).toBe(alive);
  expect(pinned.has(row.hashes[0]!),`${row.key} pin`).toBe(alive);
 }
 expect(store.usage().pins?.bytes).toBeLessThanOrEqual(bound);
 expect(store.usage().pins?.ceilingBytes).toBe(bound);
 await store.close();
});

test("with a bound that holds every entry nothing is evicted, everything is pinned and nothing is released",async()=>{
 const host=world(),store=await RemoteCacheStoreV1.open(options(directory("store"),host,"live",2**30)),rows=[];
 for(const name of names.slice(0,5))rows.push(await publishEntryV1(store,name));
 await sleep(120);await store.collect();
 const pinned=await readCasPinsV1(host.root,Date.now());
 for(const row of rows){expect(existsSync(host.objectPath(row.hashes[0]!))).toBe(true);expect(pinned.get(row.hashes[0]!)).toBe("remote-cache-live-live");}
 expect(store.usage().pins?.dropped).toEqual({fresh:0,graph:0,live:0,superseded:0,adopted:0});
 await store.close();
});

test("a restart pins what the stopped predecessor left before it reads the index, and a smaller bound pins only what fits",async()=>{
 const host=world(),store=directory("store"),old=await RemoteCacheStoreV1.open(options(store,host,"old",2**30)),rows=[];
 for(const name of names.slice(0,8))rows.push(await publishEntryV1(old,name));
 await sleep(120);await old.collect();await old.close();
 const gone=await readCasPinsV1(host.root,Date.now());
 for(const row of rows)expect(gone.has(row.hashes[0]!),"the stopped server holds no pin").toBe(false);
 const stop=new AbortController(),next=await RemoteCacheStoreV1.open(options(store,host,"next",2**30,{startupScan:"background",signal:stop.signal}));
 stop.abort();
 const after=await readCasPinsV1(host.root,Date.now());
 for(const row of rows)expect(after.get(row.hashes[0]!),row.key).toBe("remote-cache-live-next");
 await next.close();
 const half=Math.floor(bytesOf(host,rows.flatMap(row=>row.hashes))/2),narrow=new AbortController(),small=await RemoteCacheStoreV1.open(options(store,host,"small",half,{startupScan:"background",signal:narrow.signal}));
 narrow.abort();
 const bounded=[...(await readCasPinsV1(host.root,Date.now())).entries()].filter(([,holder])=>holder==="remote-cache-live-small").map(([hash])=>hash);
 expect(bounded.length).toBeGreaterThan(0);
 expect(bytesOf(host,bounded)).toBeLessThanOrEqual(half);
 expect(small.usage().pins?.dropped.adopted).toBeGreaterThan(0);
 await small.close();
});
