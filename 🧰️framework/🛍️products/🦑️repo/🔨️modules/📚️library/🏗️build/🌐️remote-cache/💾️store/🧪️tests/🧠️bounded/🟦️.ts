/** 🧠️ Contract: the memory of a store is bounded by design. The index holds at most the entries its budget (`indexBytes`) allows, the least valuable leave first; under a steady stream of puts, reads and collections the retained heap stays flat once the store is full; every structure beside the index (blobs put and not yet pinned, pins, releases, adoptions, writes in flight, orphans) stays within a fixed multiple of the cap, and the digests the index holds follow its entries. */
import {afterAll,expect,test} from "bun:test";
import {heapSize} from "bun:jsc";
import {mkdtempSync} from "node:fs";
import {rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {openProvenanceV1} from "../../../🧾️provenance/🟦️.ts";
import {publishEntryV1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-bounded-${label}-`));scratch.push(path);return path;};
afterAll(async()=>{await Promise.all(scratch.map(path=>rm(path,{recursive:true,force:true})));},600_000);
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:0,dropLogBytes:1048576};
const open=(signal?:AbortSignal)=>RemoteCacheStoreV1.open({...(signal===undefined?{}:{signal}),identity:"bounded",directory:directory("store"),host:createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}}),maximumBytes:2**36,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:1,blobBoundBytes:()=>2**36,retention,indexBytes:1,startupScan:"await"});
const settled=()=>{Bun.gc(true);Bun.gc(true);return heapSize();};

test("the entries never stay above the cap the index budget allows: a collection brings them to nine tenths of it, the least recently used leave",async()=>{
 const store=await open(),cap=store.entryCap!;
 expect(cap,"the floor of the cap: an index budget of one byte still holds 1024 entries").toBe(1024);
 const keys:string[]=[];for(let at=0;at<1400;at++)keys.push((await publishEntryV1(store,`cap-${at}`)).key);
 await Bun.sleep(5);await store.collect();
 const left=store.usage().entries;
 expect(left,"the action results and their content rows fit the cap again").toBeLessThanOrEqual(Math.floor(cap*0.9));
 expect(await store.read("main","ac",keys.at(-1)!),"the newest entry stays").toBeDefined();
 expect(await store.read("main","ac",keys[0]!),"the oldest entry left").toBeUndefined();
 await store.close();
},300_000);

test("a steady stream of puts, reads and collections keeps the retained heap flat once the store is full, and every structure beside the index within a multiple of the cap",async()=>{
 const store=await open(),cap=store.entryCap!,heaps:number[]=[];let serial=0;
 for(let round=0;round<12;round++){
  const keys:string[]=[];for(let at=0;at<250;at++)keys.push((await publishEntryV1(store,`steady-${serial++}`)).key);
  for(const key of keys.slice(-50))await store.read("main","ac",key);
  await Bun.sleep(5);await store.collect();await store.pinLive();
  heaps.push(settled());
  const rows=store.memoryRows();
  expect(rows.index,`round ${round}: entries`).toBeLessThanOrEqual(cap);
  expect(rows.digests,`round ${round}: digests follow the entries`).toBeLessThanOrEqual(4*cap);
  for(const name of ["fresh","pinned","released","superseded","created","adopted","overlap","inflight","protected"])expect(rows[name]!,`round ${round}: ${name}`).toBeLessThanOrEqual(2*cap);
 }
 const full=heaps.slice(4),floor=Math.min(...full),top=Math.max(...full);
 expect(top-floor,`retained heap after rounds 5 to 12 (MB): ${full.map(bytes=>(bytes/1048576).toFixed(1)).join(" ")}`).toBeLessThan(8*1048576);
 expect(heaps.at(-1)!-heaps[4]!,"no growth from the first full round to the last").toBeLessThan(6*1048576);
 await store.close();
},600_000);

test("the long-lived signal of the store carries no listener after its writes and collections: each write and each staleness judgement links to it for its own time only",async()=>{
 const owner=new AbortController(),signal=owner.signal,add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
 let live=0,most=0,composites=0;
 const any=AbortSignal.any;
 AbortSignal.any=(sources:AbortSignal[])=>{if(sources.includes(signal))composites++;return any.call(AbortSignal,sources);};
 signal.addEventListener=((...args:Parameters<AbortSignal["addEventListener"]>)=>{live++;most=Math.max(most,live);add(...args);}) as AbortSignal["addEventListener"];
 signal.removeEventListener=((...args:Parameters<AbortSignal["removeEventListener"]>)=>{live--;remove(...args);}) as AbortSignal["removeEventListener"];
 const store=await open(signal),before=live;
 for(let at=0;at<400;at++)await publishEntryV1(store,`signal-${at}`,2);
 await Bun.sleep(5);await store.collect();
 AbortSignal.any=any;
 expect(composites,"no composite signal is made from the long-lived signal: the runtime keeps such a composite alive after it fired").toBe(0);
 expect(live-before,"400 entries of three writes each and one collection leave no listener on the signal").toBe(0);
 expect(most-before,"writes in sequence hold at most one listener at a time").toBeLessThanOrEqual(2);
 await store.close();
},300_000);

test("the provenance follows the store: recorded as the server does (for what the store holds, not the blobs of its host store), after many put and evict cycles it holds a row for exactly the entries the store holds, and a reopen agrees",async()=>{
 const store=await open(),folder=directory("provenance"),provenance=await openProvenanceV1(folder);
 store.useOrigins({origin:(namespace,kind,key)=>provenance.of(namespace,kind,key)?.origin,forget:(namespace,kind,key)=>provenance.forget(namespace,kind,key)});
 let serial=0;
 for(let round=0;round<8;round++){
  for(let at=0;at<300;at++){const {key,hashes}=await publishEntryV1(store,`provenance-${serial++}`,2);for(const [kind,name] of [...hashes.map(hash=>["cas",hash] as const),["ac",key] as const])if(store.contains("main",kind,name))provenance.record("main",kind,name,"g1-m01");}
  await Bun.sleep(5);await store.collect();
  expect(provenance.entries(),`round ${round}: rows equal the live entries`).toBe(store.usage().entries);
 }
 expect(store.usage().entries,"the collections evicted").toBeLessThan(serial);
 await provenance.flush();
 const again=await openProvenanceV1(folder);
 expect(again.entries(),"the reopened provenance holds the live entries").toBe(store.usage().entries);
 again.retain((namespace,kind,key)=>store.contains(namespace,kind as never,key));
 expect(again.entries(),"retain keeps every row of a held entry").toBe(store.usage().entries);
 await again.flush();await store.close();
},600_000);

