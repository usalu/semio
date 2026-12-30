/** ✂️ Contract: a pass of slices frees the objects an independent Python model frees (oldest first up to the share of each batch of shards), a slice that is cancelled loses at most one batch and the next one goes on at the cursor, a pass that freed nothing makes the next slices wait, and a store below its high watermark is left alone.
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {casCollectHostV1} from "../../🚦️guard/🟦️.ts";
import {collectCasSlicesV1,casSliceNeedBytesV1,casSliceShardStepBytesV1,casSliceStatePathV1,readCasSliceStateV1} from "../🟦️.ts";
import {collectCasV1} from "../../🧹️collector/🟦️.ts";

const scratch:string[]=[],BLOCK=4096,UNIT=2*BLOCK;
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const policy={...CAS_POLICY_V1,capBytes:1000*UNIT,minimumCapBytes:1,minAgeMs:0,sliceShards:8,sliceMilliseconds:120000,sliceCooldownMs:60000},NOW=1_900_000_000_000;
const seeded=(seed:number)=>()=>{seed=(Math.imul(seed,1103515245)+12345)>>>0;return seed/4294967296;};
type Row={shard:string;name:string;size:number;access:number};

const build=(seed:number,count:number,usedBytes:number):{root:string;rows:Row[]}=>{
 const root=mkdtempSync(join(tmpdir(),"slice-"));scratch.push(root);const random=seeded(seed),rows:Row[]=[];
 for(let index=0;index<count;index++){
  const hash=(index*2654435761>>>0).toString(16).padStart(8,"0")+index.toString(16).padStart(56,"0"),shard=hash.slice(0,2),name=hash.slice(2),size=BLOCK*(1+Math.floor(random()*3)),access=NOW-1_000_000-index*1000;
  mkdirSync(join(root,"v1","o",shard),{recursive:true});writeFileSync(join(root,"v1","o",shard,name),"x".repeat(size));utimesSync(join(root,"v1","o",shard,name),access/1000,access/1000);rows.push({shard,name:shard+name,size,access});
 }
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:usedBytes,contentBytes:usedBytes,atMs:NOW-5000}));
 return {root,rows};
};
const model=(request:unknown)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(request),encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout) as {need:number;step:number;survivors:string[]};};
const survivorsOf=(root:string):string[]=>readdirSync(join(root,"v1","o")).flatMap(shard=>readdirSync(join(root,"v1","o",shard)).map(name=>shard+name)).sort();

test("the need and the share of a shard equal the Python model on a table of stores",()=>{
 for(const [used,cap,partition,shards,running] of [[2_000_000,1_000_000,0,40,false],[950_000,1_000_000,0,256,false],[800_000,1_000_000,0,256,false],[800_000,1_000_000,0,256,true],[740_000,1_000_000,0,256,true],[500_000,1_000_000,70_000,16,false],[0,1_000_000,0,1,false]] as const){
  const expected=model({policy:{capBytes:cap,lowWatermark:policy.lowWatermark,highWatermark:policy.highWatermark},usedBytes:used,partitionNeed:partition,running,batch:8,objects:Array.from({length:shards},(_,index)=>({shard:String(index),name:"n"+index,size:1,access:index}))});
  const need=casSliceNeedBytesV1({usedBytes:used,capBytes:cap,lowWatermark:policy.lowWatermark,highWatermark:policy.highWatermark,partitionNeedBytes:partition,running});
  expect(need).toBe(expected.need);expect(casSliceShardStepBytesV1(need,shards)).toBe(expected.step);
 }
});

test.skipIf(!Bun.which("python3"))("a pass of slices over 1500 objects leaves exactly the objects of the Python model and the store below its low watermark",async()=>{
 const {root,rows}=build(20261221,1500,0),total=rows.reduce((sum,row)=>sum+row.size,0);
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:total,contentBytes:total,atMs:NOW-5000}));
 const expected=model({policy:{capBytes:policy.capBytes,lowWatermark:policy.lowWatermark,highWatermark:policy.highWatermark},usedBytes:total,partitionNeed:0,batch:policy.sliceShards,objects:rows});
 expect(expected.need).toBeGreaterThan(0);
 const result=await collectCasSlicesV1({root,policy,now:()=>NOW});
 expect(survivorsOf(root)).toEqual(expected.survivors);
 const left=survivorsOf(root).length;expect(result.evicted).toBe(1500-left);
 expect(result.freedBytes).toBeGreaterThanOrEqual(expected.need);
 expect(result.partial).toBe(false);
 const again=await collectCasSlicesV1({root,policy,now:()=>NOW+1000});
 expect(again.status).toBe("idle");expect(survivorsOf(root).length).toBe(left);
});

test("a slice that is cancelled in its second batch keeps the cursor behind the first, the next slice goes on there and no shard is left out",async()=>{
 const {root,rows}=build(7,600,2000*UNIT),visited:string[]=[],controller=new AbortController();let batches=0;
 const collect=(async(options:Parameters<typeof collectCasV1>[0])=>{batches++;visited.push(...options.shards!);if(batches===2)controller.abort();return collectCasV1(options);}) as typeof collectCasV1;
 const one={...policy,sliceConcurrency:1},first=await collectCasSlicesV1({root,policy:one,now:()=>NOW,signal:controller.signal,collect});
 expect(first.partial).toBe(true);expect(batches).toBe(2);
 expect((await readCasSliceStateV1(root)).cursor).toBe(policy.sliceShards);
 await collectCasSlicesV1({root,policy:one,now:()=>NOW+10,collect:(async(options:Parameters<typeof collectCasV1>[0])=>{visited.push(...options.shards!);return collectCasV1(options);}) as typeof collectCasV1});
 const shards=[...new Set(rows.map(row=>row.shard))].sort();
 expect([...new Set(visited)].sort()).toEqual(shards);expect(visited.length).toBe(shards.length+policy.sliceShards);
});

test("a pass that freed nothing makes the next slice wait and a store below its high watermark is left alone",async()=>{
 const {root}=build(9,100,1000*UNIT);let calls=0;
 const collect=(async(options:Parameters<typeof collectCasV1>[0])=>{calls++;return {...await collectCasV1({...options,dryRun:true}),evicted:0,freedBytes:0};}) as typeof collectCasV1;
 await collectCasSlicesV1({root,policy:{...policy,minAgeMs:10**15},now:()=>NOW,collect});
 const first=calls;expect(first).toBeGreaterThan(0);expect((await readCasSliceStateV1(root)).lastPassFreedBytes).toBe(0);
 const waiting=await collectCasSlicesV1({root,policy,now:()=>NOW+1000,collect});
 expect(waiting.status).toBe("idle");expect(calls).toBe(first);
 const calm=build(11,50,100*UNIT);
 expect((await collectCasSlicesV1({root:calm.root,policy,now:()=>NOW,collect})).status).toBe("idle");expect(calls).toBe(first);
 expect(casSliceStatePathV1(root).endsWith("slice.json")).toBe(true);
});

test("the automatic host collection of the cache host is a run of slices",async()=>{
 const {root}=build(13,300,3000*UNIT);
 const automatic=await casCollectHostV1({root,home:root,policy,partition:{partition:"/v",totalBytes:2**40,freeBytes:2**39,role:"cache-host"},automatic:true,now:()=>NOW});
 expect(automatic.status).toBe("collected");expect(existsSync(casSliceStatePathV1(root))).toBe(true);
 expect(survivorsOf(root).length).toBeLessThan(300);
});

test("an answer that changed nothing is written once a minute with the number it stood for, and a failed collection records its cause",async()=>{
 const {recordCasGuardDiagnosticV1,CAS_GUARD_QUIET_MILLISECONDS_V1}=await import("../../🚦️guard/📋️diagnostics/🟦️.ts"),{readFileSync}=await import("node:fs");
 const root=mkdtempSync(join(tmpdir(),"quiet-"));scratch.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 const row=(atMs:number,status:string,cause?:string)=>({atMs,trigger:"cap-high",action:"collect-background",role:"cache-host",incomingBytes:1,usedBytes:10,capBytes:100,freeBytes:5,reserveBytes:2,targetBytes:null,automatic:true,status,...cause===undefined?{}:{cause}});
 for(let index=0;index<100;index++)recordCasGuardDiagnosticV1(root,row(NOW+index*100,"locked"));
 recordCasGuardDiagnosticV1(root,row(NOW+CAS_GUARD_QUIET_MILLISECONDS_V1+1,"locked"));
 recordCasGuardDiagnosticV1(root,row(NOW+CAS_GUARD_QUIET_MILLISECONDS_V1+2,"failed","The collection was cancelled / Die Sammlung wurde abgebrochen"));
 const rows=readFileSync(join(root,"v1","guard-collections.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as {status:string;repeated?:number;cause?:string});
 expect(rows.map(entry=>entry.status)).toEqual(["locked","locked","failed"]);
 expect(rows[1]!.repeated).toBe(99);expect(rows[2]!.cause).toContain("cancelled");
});

test("the slices take what they freed off the figure measured last and leave its time alone: the guard reads the same time with freed bytes",async()=>{
 const {root,rows}=build(21,1500,0),total=rows.reduce((sum,row)=>sum+row.size,0),measuredAtMs=NOW-1000;
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:10,contentBytes:10,atMs:NOW-60000,measuredBytes:total,measuredContentBytes:total,measuredAtMs}));
 const result=await collectCasSlicesV1({root,policy,now:()=>NOW+5});
 expect(result.freedBytes).toBeGreaterThan(0);
 const {readCasUsageHintV1}=await import("../../🧹️collector/🟦️.ts"),hint=await readCasUsageHintV1(root);
 expect(hint).toMatchObject({bytes:total-result.freedBytes,atMs:measuredAtMs,freedBytes:result.freedBytes});
});

test("after a complete pass the slices judge by the corrected figure, not by their own estimate, so inflow since the pass starts the next one",async()=>{
 const {root,rows}=build(23,600,0),total=rows.reduce((sum,row)=>sum+row.size,0),policy={...CAS_POLICY_V1,capBytes:Math.floor(total*0.6),minimumCapBytes:1,minAgeMs:0,sliceMilliseconds:60_000,sliceShards:256};
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:10,contentBytes:10,atMs:NOW-60000,measuredBytes:total,measuredContentBytes:total,measuredAtMs:NOW-1000}));
 const first=await collectCasSlicesV1({root,policy,now:()=>NOW});
 expect(first.freedBytes).toBeGreaterThan(0);
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:10,contentBytes:10,atMs:NOW-60000,measuredBytes:total,measuredContentBytes:total,measuredAtMs:NOW-1000,measuredFreedBytes:1}));
 const state=JSON.parse(require("node:fs").readFileSync(join(root,"v1","slice.json"),"utf8")) as {estimateBytes:number};
 expect(state.estimateBytes).toBeLessThan(policy.capBytes*policy.highWatermark);
 const again=await collectCasSlicesV1({root,policy,now:()=>NOW+policy.sliceCooldownMs+1});
 expect(again.status).toBe("collected");
});

test("batches run side by side up to `sliceConcurrency`, a whole pass visits every shard once, and the cursor stays at the first batch that has not finished",async()=>{
 const {root,rows}=build(31,600,2000*UNIT),shards=[...new Set(rows.map(row=>row.shard))].sort(),visited:string[]=[];let flying=0,peak=0;
 const collect=(async(options:Parameters<typeof collectCasV1>[0])=>{flying++;peak=Math.max(peak,flying);visited.push(...options.shards!);await new Promise(done=>setTimeout(done,10));flying--;return collectCasV1(options);}) as typeof collectCasV1;
 await collectCasSlicesV1({root,policy:{...policy,sliceConcurrency:3},now:()=>NOW,collect});
 expect(peak).toBe(3);expect([...visited].sort()).toEqual(shards);
 const second=build(32,600,2000*UNIT),controller=new AbortController();let calls=0;
 const stuck=(async(options:Parameters<typeof collectCasV1>[0])=>{const mine=++calls;if(mine===1){await new Promise<void>(done=>{options.signal!.addEventListener("abort",()=>done(),{once:true});});return {status:"collected",partial:true,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:{},byReason:{age:0,area:0,host:0}} as never;}if(mine===3)setTimeout(()=>controller.abort(),20);return collectCasV1({...options,dryRun:true});}) as typeof collectCasV1;
 await collectCasSlicesV1({root:second.root,policy:{...policy,sliceConcurrency:2},now:()=>NOW,signal:controller.signal,collect:stuck});
 expect((await readCasSliceStateV1(second.root)).cursor,"batches after the unfinished one do not move the cursor past it").toBe(0);
});

test("slices judge by the guard figure with the inflow since the last walk when it is larger than the measured figure, so writes never wait above the cap while slices see nothing to do",async()=>{
 const {root,rows}=build(29,600,0),total=rows.reduce((sum,row)=>sum+row.size,0),policy={...CAS_POLICY_V1,capBytes:Math.floor(total*0.6),minimumCapBytes:1,minAgeMs:0,sliceMilliseconds:60_000,sliceShards:256};
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:10,contentBytes:10,atMs:NOW-60000,measuredBytes:Math.floor(total*0.3),measuredContentBytes:Math.floor(total*0.3),measuredAtMs:NOW-1000}));
 expect((await collectCasSlicesV1({root,policy,now:()=>NOW})).status).toBe("idle");
 const guarded=await collectCasSlicesV1({root,policy,now:()=>NOW+policy.sliceCooldownMs+1,usedBytes:total});
 expect(guarded.status).toBe("collected");expect(guarded.freedBytes).toBeGreaterThan(0);
});
