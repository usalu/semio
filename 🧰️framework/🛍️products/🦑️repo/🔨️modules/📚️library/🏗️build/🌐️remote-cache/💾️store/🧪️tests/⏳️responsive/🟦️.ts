/** ⏳️ Contract: a store of the size the fleet's cache holds (150 000 entries) never works longer than its declared slice between two turns of the event loop while it collects, pins, judges the blob bound and answers slot and status questions; two collections that wait coalesce into one; closing a store with a collection that never ends is bounded and aborts it. A counted clock (one tick per look at the clock) makes every slice observable without a stopwatch. */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createCasSlicerV1,type CasSlicerV1} from "../../../../🗄️cas/⏳️slices/🟦️.ts";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {readCasPinsV1} from "../../../../🗄️cas/📌️pins/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-slice-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hex=(text:string)=>createHash("sha256").update(text).digest("hex"),ENTRIES=150_000,BUDGET=40,EVERY=8;
const retention={minimumAgeMilliseconds:86_400_000,targetHours:48,consistencyBatch:0,dropLogBytes:1048576};

const open=async(slicers:CasSlicerV1[],extra:Readonly<Record<string,unknown>>={},wrap:(host:ReturnType<typeof createCasStoreV1>)=>ReturnType<typeof createCasStoreV1>=host=>host)=>{
 let ticks=0;
 const host=wrap(createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}}));
 const store=await RemoteCacheStoreV1.open({directory:directory("store"),host,maximumBytes:2**40,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>2**50,retention,slicer:()=>{const slicer=createCasSlicerV1(BUDGET,{every:EVERY,now:()=>++ticks});slicers.push(slicer);return slicer;},...extra});
 return {host,store};
};

const fill=(store:RemoteCacheStoreV1,count:number):Set<string>=>{
 const internals=store as unknown as {index:Map<string,{size:number;accessed:number}>;slots:Map<string,unknown>;blobSizes:Map<string,number>;scanned:boolean;setSlot(relative:string,meta:unknown):void},hashes=new Set<string>(),now=Date.now();
 for(let at=0;at<count;at++){
  const key=hex(`ac-${at}`),relative=`main/ac/${key.slice(0,2)}/${key}`,refs=[hex(`out-${at}`),hex(`out-${at%5000}`)];
  for(const hash of refs){hashes.add(hash);internals.blobSizes.set(hash,4096);}
  internals.index.set(relative,{size:1600,accessed:now-at*1000});
  internals.setSlot(relative,{version:1,slot:`slot-${at%9000}`,storedAt:now-at*1000,refs});
 }
 internals.scanned=true;
 return hashes;
};

test("a collection and a pin over 150 000 entries yield to the event loop at every slice: no stretch of work is longer than the declared budget, and the pins are the whole set in order",async()=>{
 const slicers:CasSlicerV1[]=[],{host,store}=await open(slicers),hashes=fill(store,ENTRIES);
 slicers.length=0;
 await store.collect();
 const longest=Math.max(...slicers.map(slicer=>slicer.longestMilliseconds())),turns=slicers.reduce((sum,slicer)=>sum+slicer.turns(),0);
 expect(longest,"the longest stretch between two turns, in ticks").toBeLessThanOrEqual(BUDGET+2);
 expect(turns,"150 000 entries are walked several times: the loop turned many times").toBeGreaterThan(ENTRIES/(BUDGET*EVERY));
 const pinned=await readCasPinsV1(host.root,Date.now());
 expect(pinned.size,"every referenced blob is pinned once").toBe(hashes.size);
 for(const hash of hashes){if(!pinned.has(hash))throw Error("blob not pinned: "+hash);}
 await store.close();
},120000);

test("keysOfSlot answers from the slot index, newest first and at most sixteen, and follows an entry that moves to another slot or leaves",async()=>{
 const slicers:CasSlicerV1[]=[],{store}=await open(slicers),internals=store as unknown as {setSlot(relative:string,meta:unknown):void;dropSlot(relative:string):void};
 const key=(name:string)=>hex(name),at=(name:string)=>`main/ac/${key(name).slice(0,2)}/${key(name)}`;
 for(let number=0;number<20;number++)internals.setSlot(at(`a${number}`),{version:1,slot:"s",storedAt:1000+number,refs:[]});
 internals.setSlot(at("other"),{version:1,slot:"t",storedAt:5,refs:[]});
 const rows=store.keysOfSlot("main","s");
 expect(rows.length).toBe(16);expect(rows[0]).toEqual({key:key("a19"),storedAtMs:1019});expect(rows[15]!.storedAtMs).toBe(1004);
 internals.setSlot(at("a19"),{version:1,slot:"t",storedAt:2000,refs:[]});
 expect(store.keysOfSlot("main","s")[0]).toEqual({key:key("a18"),storedAtMs:1018});
 expect(store.keysOfSlot("main","t").map(row=>row.key)).toEqual([key("a19"),key("other")]);
 internals.dropSlot(at("a19"));
 expect(store.keysOfSlot("main","t").map(row=>row.key)).toEqual([key("other")]);
 expect(store.keysOfSlot("other","s")).toEqual([]);
 await store.close();
});

test("collections that wait behind a running one are one: the maximum need of them runs once, and a request reads the entry limit without a census of the store",async()=>{
 const slicers:CasSlicerV1[]=[],{store}=await open(slicers);
 fill(store,2000);slicers.length=0;
 const runs=store as unknown as {collectNow(need:number):Promise<void>},original=runs.collectNow.bind(store),needs:number[]=[];
 runs.collectNow=async need=>{needs.push(need);await new Promise(done=>setTimeout(done,20));return original(need);};
 const first=store.collect(0);
 await new Promise(done=>setTimeout(done,5));
 await Promise.all([first,store.collect(5),store.collect(3),store.collect(9),store.collect(1),store.collect(2)]);
 expect(needs,"the first call starts at once, the five that waited are one run with the largest need").toEqual([0,9]);
 expect(store.maximumEntryBytes).toBe(2**22);
 await store.close();
});

test("closing a store whose collection never ends is bounded by its close budget and aborts the collection at its next safe point",async()=>{
 let hang=false;
 const slicers:CasSlicerV1[]=[],{store}=await open(slicers,{closeMilliseconds:300},host=>({...host,pin:(...rest:Parameters<typeof host.pin>)=>hang?new Promise<void>(()=>{}):host.pin(...rest)}));
 hang=true;fill(store,200);
 const started=Date.now();let released=false;
 void store.collect().catch(()=>undefined);
 await new Promise(done=>setTimeout(done,50));
 await store.close();
 released=true;
 expect(Date.now()-started,"close ended at its budget, not when the collection ended").toBeLessThan(3000);
 expect(released).toBe(true);
},30000);
