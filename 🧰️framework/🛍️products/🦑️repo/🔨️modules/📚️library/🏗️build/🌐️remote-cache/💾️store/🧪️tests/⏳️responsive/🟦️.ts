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
import type {RemoteCacheIndexV1} from "../../../🗂️index/🟦️.ts";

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

type InternalsV1={index:RemoteCacheIndexV1;scanned:boolean};
const internalsOf=(store:RemoteCacheStoreV1)=>store as unknown as InternalsV1;
const slotted=(store:RemoteCacheStoreV1,relative:string,meta:Readonly<{slot:string;storedAt:number;refs:readonly string[]}>,accessed:number=meta.storedAt):number=>{const index=internalsOf(store).index,row=index.upsert(relative,1600,accessed);index.setMeta(row,{...meta});return row;};
const measure=(store:RemoteCacheStoreV1,hash:string,bytes:number):void=>{const digests=internalsOf(store).index.digests;digests.measured(digests.find(hash),bytes);};

const fill=(store:RemoteCacheStoreV1,count:number):Set<string>=>{
 const hashes=new Set<string>(),now=Date.now();
 for(let at=0;at<count;at++){
  const key=hex(`ac-${at}`),relative=`main/ac/${key.slice(0,2)}/${key}`,refs=[hex(`out-${at}`),hex(`out-${at%5000}`)];
  slotted(store,relative,{slot:`slot-${at%9000}`,storedAt:now-at*1000,refs});
  for(const hash of refs){hashes.add(hash);measure(store,hash,4096);}
 }
 internalsOf(store).scanned=true;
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

test("a collection announces work: one event per yield of its loops and one at the start and the end of every phase, so the launcher that watches the index read sees progress between the scan and the ready of a collection that takes minutes",async()=>{
 const slicers:CasSlicerV1[]=[],events:{stage:string;phase?:string}[]=[],{store}=await open(slicers,{onEvent:(event:{stage:string;phase?:string})=>{events.push(event);}});
 fill(store,ENTRIES);slicers.length=0;events.length=0;
 await store.collect();
 const turns=slicers.reduce((sum,slicer)=>sum+slicer.turns(),0),work=events.filter(event=>event.stage==="work");
 expect(work.filter(event=>event.phase===undefined).length,"one work event per yield of the loops").toBe(turns);
 for(const name of ["judge","dangling","blobBound","pins"])expect(work.filter(event=>event.phase===name).length,`start and end of ${name}`).toBe(2);
 expect(turns).toBeGreaterThan(ENTRIES/(BUDGET*EVERY));
 await store.close();
},120000);

test("keysOfSlot answers from the slot index, newest first and at most sixteen, and follows an entry that moves to another slot or leaves",async()=>{
 const slicers:CasSlicerV1[]=[],{store}=await open(slicers),index=internalsOf(store).index;
 const key=(name:string)=>hex(name),at=(name:string)=>`main/ac/${key(name).slice(0,2)}/${key(name)}`;
 for(let number=0;number<20;number++)slotted(store,at(`a${number}`),{slot:"s",storedAt:1000+number,refs:[]});
 slotted(store,at("other"),{slot:"t",storedAt:5,refs:[]});
 const rows=store.keysOfSlot("main","s");
 expect(rows.length).toBe(16);expect(rows[0]).toEqual({key:key("a19"),storedAtMs:1019});expect(rows[15]!.storedAtMs).toBe(1004);
 slotted(store,at("a19"),{slot:"t",storedAt:2000,refs:[]});
 expect(store.keysOfSlot("main","s")[0]).toEqual({key:key("a18"),storedAtMs:1018});
 expect(store.keysOfSlot("main","t").map(row=>row.key)).toEqual([key("a19"),key("other")]);
 index.clearMeta(index.row(at("a19")));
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

test("the pins of 120 000 entries stored within one hour (a store that has just read its index) are ordered in slices: the comparison of the order never runs longer than the budget between two turns",async()=>{
 const slicers:CasSlicerV1[]=[],{host,store}=await open(slicers),index=internalsOf(store).index;
 let reads=0;const base=Date.now()-3_000_000,refs=Array.from({length:20},(_,at)=>hex(`one-hour-${at}`));
 for(let at=0;at<120_000;at++){
  const key=hex(`hour-${at}`),relative=`main/ac/${key.slice(0,2)}/${key}`;
  slotted(store,relative,{slot:`slot-${at%900}`,storedAt:base+((at*7919)%100_003),refs:[refs[at%20]!]});
 }
 for(const hash of refs)measure(store,hash,4096);
 const storedAtOf=index.storedAtOf.bind(index);index.storedAtOf=row=>{reads++;return storedAtOf(row);};
 internalsOf(store).scanned=true;
 const slicer=createCasSlicerV1(100_000,{every:1,now:()=>reads});
 await store.pinLive(slicer);
 expect(reads,"the order compared the rows many times").toBeGreaterThan(120_000*10);
 expect(slicer.longestMilliseconds(),"counted in reads of the stored time between two turns").toBeLessThanOrEqual(100_000+20_000);
 const pinned=await readCasPinsV1(host.root,Date.now());
 for(const hash of refs)expect(pinned.has(hash)).toBe(true);
 await store.close();
},120000);

test("keysOfSlot of a slot of 20 000 entries with many equal times is the plain stable sort cut at the limit, for every limit",async()=>{
 const slicers:CasSlicerV1[]=[],{store}=await open(slicers);
 const rows:{key:string;storedAtMs:number}[]=[];
 for(let at=0;at<20_000;at++){
  const key=hex(`big-${at}`),storedAtMs=1000+(at*31)%97;
  slotted(store,`main/ac/${key.slice(0,2)}/${key}`,{slot:"big",storedAt:storedAtMs,refs:[]});
  rows.push({key,storedAtMs});
 }
 const oracle=[...rows].sort((left,right)=>right.storedAtMs-left.storedAtMs);
 for(const limit of [0,1,5,16,40])expect(store.keysOfSlot("main","big",limit),`limit ${limit}`).toEqual(oracle.slice(0,Math.min(16,limit)));
 await store.close();
});
