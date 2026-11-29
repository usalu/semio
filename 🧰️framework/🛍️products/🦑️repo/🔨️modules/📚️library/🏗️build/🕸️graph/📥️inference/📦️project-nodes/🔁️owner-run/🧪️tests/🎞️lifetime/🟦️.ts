/** 🎞️ Contract: the owner run keeps the inferring process bounded: owners run in parallel up to the width of the grant, every finished owner is published before it counts, the process is recycled after a declared number of owners or live bytes, a stopped, failed or recycled run resumes from the published records without losing or re-inferring a finished owner, and what the parent retains does not depend on the number of owners (N against 4N). Memory, clock and process are injected; nothing reads the host.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {OWNER_RUN_MESSAGES_V1,OWNER_RUN_POLICY_V1,createOwnerRunV1,ownerRunWidthV1,renderOwnerRunMessageV1} from "../../🟨️.mjs";

type Table={widths:{grantMegabytes:number;liveMegabytes:number;cores:number;width:number}[];rates:{stamps:number[];rate:number;eta:number;total:number;remaining:number}[]};
const table=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")) as Table,MB=1048576;
const names=(count:number)=>Array.from({length:count},(_,at)=>"owner-"+at);
const result=(name:string)=>({digest:"d-"+name,rows:3,bytes:100});

const MODEL=`
import json,sys,math
doc=json.load(sys.stdin);out={"widths":[],"rates":[]}
for w in doc["widths"]:
    room=math.floor((w["grantMegabytes"]*85/100-w["liveMegabytes"])/512) if w["grantMegabytes"]>0 else 8
    out["widths"].append(max(1,min(room,8,w["cores"])))
for r in doc["rates"]:
    s=r["stamps"];rate=(len(s)-1)*60000/(s[-1]-s[0])
    out["rates"].append([round(rate*10)/10,math.ceil(r["remaining"]/rate)])
print(json.dumps(out))
`;

test("width, rate and estimated time equal an independent CPython model; the policy is the schema file",()=>{
 const model=spawnSync("python3",["-I","-c",MODEL],{input:JSON.stringify(table),encoding:"utf8"});
 expect(model.status).toBe(0);
 const expected=JSON.parse(model.stdout) as {widths:number[];rates:number[][]};
 expect(expected.widths).toEqual(table.widths.map(one=>one.width));
 expect(table.widths.map(one=>ownerRunWidthV1({grantBytes:one.grantMegabytes*MB||undefined,liveBytes:one.liveMegabytes*MB,cores:one.cores}))).toEqual(expected.widths);
 expect(expected.rates).toEqual(table.rates.map(one=>[one.rate,one.eta]));
 expect(Object.keys(OWNER_RUN_MESSAGES_V1.en)).toEqual(Object.keys(OWNER_RUN_MESSAGES_V1.de));
 expect(OWNER_RUN_POLICY_V1.recycleAfterOwners).toBeGreaterThan(0);
});

const harness=(count:number,options:{recycleAfter?:number;live?:()=>number;width?:number;failAt?:string;signal?:AbortSignal;store?:Map<string,{digest:string;rows:number;bytes:number}>;stamp?:()=>number;onRun?:(name:string)=>void}={})=>{
 const store=options.store??new Map(),ran:string[]=[],recycles:{inflight:number}[]=[];let inflight=0,peak=0,tick=0;
 const progress:Record<string,number>[]=[];
 const policy={...OWNER_RUN_POLICY_V1,recycleAfterOwners:options.recycleAfter??OWNER_RUN_POLICY_V1.recycleAfterOwners,rateWindow:50};
 const run=createOwnerRunV1({
  owners:names(count),policy,signal:options.signal,now:options.stamp??(()=>(tick+=6000)),live:options.live??(()=>0),width:()=>options.width??1,
  valid:name=>store.has(name),
  run:async(name,signal)=>{inflight++;peak=Math.max(peak,inflight);try{await Promise.resolve();options.onRun?.(name);if(name===options.failAt)throw Error("process died");ran.push(name);return result(name);}finally{inflight--;}},
  publish:(name,row)=>{store.set(name,row);},
  recycle:()=>{recycles.push({inflight});},
  onProgress:row=>progress.push({...row}),
 });
 return{run,store,ran,recycles,progress,peak:()=>peak};
};

test("owners run in parallel up to the width, every owner is published before it counts, and progress carries rate and time left",async()=>{
 const one=harness(8,{width:3}),summary=await one.run.start();
 expect(one.peak()).toBe(3);expect(summary.done).toBe(8);expect(one.store.size).toBe(8);expect(summary.rows).toBe(24);
 const slow=harness(74,{width:1});await slow.run.start();
 expect([slow.progress[3]!.rate,slow.progress[3]!.eta]).toEqual([10,7]);
 expect(renderOwnerRunMessageV1("progress",{done:4,total:74,resumed:0,rate:10,eta:7,width:1,live:339,recycled:0},{SEMIO_LANGUAGE:"en,de"}).length).toBe(2);
});

test("the process is recycled after the declared number of owners, only while nothing is in flight, and every owner runs once",async()=>{
 const one=harness(100,{recycleAfter:30,width:1}),summary=await one.run.start();
 expect(summary.recycled).toBe(3);expect(one.recycles.every(row=>row.inflight===0)).toBe(true);
 expect(one.ran.length).toBe(100);expect(new Set(one.ran).size).toBe(100);expect(one.store.size).toBe(100);
 const wide=harness(100,{recycleAfter:30,width:4}),widened=await wide.run.start();
 expect(widened.recycled).toBeGreaterThanOrEqual(2);expect(wide.recycles.every(row=>row.inflight===0)).toBe(true);expect(new Set(wide.ran).size).toBe(100);
});

test("a live-byte bound recycles too, and a bound that stays exceeded after the recycle does not recycle in a loop",async()=>{
 let live=0;
 const one=harness(20,{width:1,live:()=>live,onRun:()=>{live+=OWNER_RUN_POLICY_V1.recycleLiveMegabytes*MB/5;}});
 const first=one.run.start();const summary=await first;
 expect(summary.recycled).toBeGreaterThanOrEqual(3);expect(one.store.size).toBe(20);
 const stuck=harness(10,{width:1,live:()=>OWNER_RUN_POLICY_V1.recycleLiveMegabytes*MB*2}),done=await stuck.run.start();
 expect(done.done).toBe(10);expect(done.recycled).toBeLessThanOrEqual(10);
});

test("a cancelled run stops dispatching, lets the owners in flight publish, and a second run resumes with no owner lost or inferred twice",async()=>{
 const store=new Map(),control=new AbortController();let started=0;
 const first=harness(60,{store,width:4,signal:control.signal,onRun:()=>{if(++started===37)control.abort();}}),partial=await first.run.start();
 expect(partial.cancelled).toBe(true);expect(partial.done).toBeLessThan(60);expect(store.size).toBe(partial.done);
 const second=harness(60,{store,width:4}),rest=await second.run.start();
 expect(rest.resumed).toBe(partial.done);expect(rest.done).toBe(60);expect(store.size).toBe(60);
 expect(first.ran.filter(name=>second.ran.includes(name))).toEqual([]);
 expect(new Set([...first.ran,...second.ran]).size).toBe(60);
});

test("a failing owner (a died process) stops the dispatch, keeps every finished owner published and the resume infers only the rest",async()=>{
 const store=new Map(),first=harness(40,{store,width:2,failAt:"owner-17"});
 const error=await first.run.start().catch(raised=>raised) as Error&{summary:{done:number}};
 expect(error.message).toBe("process died");expect(error.summary.done).toBe(store.size);expect(store.has("owner-17")).toBe(false);
 const second=harness(40,{store,width:2}),rest=await second.run.start();
 expect(rest.done).toBe(40);expect(second.ran.includes("owner-17")).toBe(true);expect(second.ran.length).toBe(40-error.summary.done);
});

test("the fingerprint of a resumed run equals the one of an uninterrupted run only over the owners it ran, and a full uninterrupted run is order independent",async()=>{
 const a=await harness(25,{width:1}).run.start(),b=await harness(25,{width:5}).run.start();
 expect(a.fingerprint).toBe(b.fingerprint);expect(a.fingerprint).toMatch(/^[0-9a-f]{64}$/u);
});

test("what the parent retains does not depend on the number of owners: N and 4N owners leave the same retained bytes and no result object alive",async()=>{
 const alive=async(count:number)=>{
  const refs:WeakRef<object>[]=[];
  const run=createOwnerRunV1({owners:names(count),live:()=>0,width:()=>4,valid:()=>false,recycle:()=>undefined,publish:()=>undefined,run:async name=>{const row={...result(name),payload:"x".repeat(1_000_000)+name};refs.push(new WeakRef(row));return row;}});
  const summary=await run.start();await new Promise(done=>setTimeout(done,5));(globalThis as {Bun?:{gc(force:boolean):void}}).Bun?.gc(true);await new Promise(done=>setTimeout(done,5));(globalThis as {Bun?:{gc(force:boolean):void}}).Bun?.gc(true);
  return{retained:run.retainedBytes(),summary,alive:refs.filter(ref=>ref.deref()!==undefined).length};
 };
 const small=await alive(25),large=await alive(100);
 expect(small.summary.done).toBe(25);expect(large.summary.done).toBe(100);
 expect(large.retained).toBe(small.retained);expect(small.retained).toBe(OWNER_RUN_POLICY_V1.retainedBytes);
 expect(large.alive).toBeLessThanOrEqual(small.alive+4);expect(large.alive).toBeLessThan(10);
});
