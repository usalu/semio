import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1, requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {remoteCacheFootprintMeasureV1,remoteCacheMemoryMeasureV1,createRemoteCacheBufferBudgetV1,createRemoteCacheMemoryGovernorV1,remoteCacheBufferRefusalV1,remoteCacheHeapMeasureV1,remoteCacheMemoryBoundsV1,remoteCacheRecycleDueV1,remoteCacheMemoryTextV1,startRemoteCacheMemoryGovernorV1,REMOTE_CACHE_MEMORY_POLICY_V1,type RemoteCacheMemoryLevelV1,type RemoteCacheMemoryRecordV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=requireTestToolV1("python"),oracle=join(import.meta.dir,"🐍️.py"),policy=schema.definitions.Policy.const,GIB=2**30;
const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};

test("the incident of 12/01: on a 32 GiB host 8.3 GB is above both bounds and the bounds sit above the 1.3 GB the server holds when it has read its index",()=>{
 const bounds=remoteCacheMemoryBoundsV1(32*GIB);
 expect(bounds.softBytes).toBe(Math.max(policy.softFloorBytes,Math.floor(32*GIB*policy.softPercentOfHost/100)));
 expect(bounds.hardBytes).toBe(Math.floor(32*GIB*policy.hardPercentOfHost/100));
 expect(bounds.bufferBytes).toBe(Math.floor(32*GIB*policy.bufferPercentOfHost/100));
 expect(8.3*GIB).toBeGreaterThan(bounds.hardBytes);
 expect(1.4*GIB).toBeLessThan(bounds.softBytes);
});

test("the bounds are clamped: a small host never goes below the floor, a huge one never above the ceiling, and soft is never above hard",()=>{
 const small=remoteCacheMemoryBoundsV1(2*GIB),huge=remoteCacheMemoryBoundsV1(2048*GIB);
 expect(small.softBytes).toBe(policy.softFloorBytes);
 expect(small.hardBytes).toBe(policy.softFloorBytes);
 expect(small.bufferBytes).toBe(policy.bufferFloorBytes);
 expect(huge.hardBytes).toBe(policy.hardCeilingBytes);
 expect(huge.softBytes).toBe(policy.hardCeilingBytes);
 for(const host of [0,GIB,8*GIB,16*GIB,64*GIB,128*GIB]){const row=remoteCacheMemoryBoundsV1(host);expect(row.softBytes).toBeLessThanOrEqual(row.hardBytes);}
 expect(REMOTE_CACHE_MEMORY_POLICY_V1.reclaimEverySamples).toBe(policy.reclaimEverySamples);
});

const run=(host:number,samples:readonly number[])=>{
 const records:RemoteCacheMemoryRecordV1[]=[],queue=[...samples],calls:string[]=[];let at=1000;
 const governor=createRemoteCacheMemoryGovernorV1({hostBytes:host,measure:()=>queue.shift()!,reclaim:()=>{calls.push("async");},shed:()=>{calls.push("shed");},now:()=>at+=1000,report:record=>{records.push(record);}});
 return {records,calls,rows:samples.map(()=>governor.tick()),governor};
};

test("a spike is judged by the level it reaches, the level is held until the heap is at most 85 % of its bound, and the process is never ended: only collections, shedding and admission change",()=>{
 const bounds=remoteCacheMemoryBoundsV1(32*GIB),soft=bounds.softBytes+1,hard=bounds.hardBytes+1,edge=Math.floor(bounds.softBytes*0.9),calm=Math.floor(bounds.softBytes*0.8);
 const sequence=run(32*GIB,[1,soft,edge,edge,calm,hard,soft,Math.floor(bounds.hardBytes*0.8),calm]);
 expect(sequence.rows.map(row=>row.level)).toEqual([0,1,1,1,0,2,1,1,0]);
 expect(sequence.records.map(record=>record.stage)).toEqual(["soft","calm","hard","soft","calm"]);
 expect(sequence.rows[1]!.reclaim).toBe("async");
 expect(sequence.rows[5]!.reclaim).toBe("async");
 expect(sequence.rows[5]!.shed).toBe(true);
});

test("a heap that falls after every request keeps the base cadence: a background collection every fourth sample and a shed every twentieth, entering a level acts at once",()=>{
 const bounds=remoteCacheMemoryBoundsV1(32*GIB),every=policy.reclaimEverySamples,shedEvery=policy.shedEverySamples,length=2*shedEvery+3;
 const falling=(start:number)=>{let heap=start;return Array.from({length},(_,index)=>{if(index>0&&index%every===0)heap=Math.floor(heap*0.9);return heap;});};
 const soft=bounds.softBytes+1,hard=bounds.hardBytes*20;
 const first=run(32*GIB,Array.from({length},()=>soft));
 expect(first.rows.map(row=>row.reclaim).filter(row=>row!==null).length).toBeGreaterThan(0);
 expect(first.rows.some(row=>row.shed)).toBe(false);
 const second=run(32*GIB,falling(hard));
 expect(second.rows.map(row=>row.reclaim)).toEqual(Array.from({length},(_,index)=>index%every===0?"async":null));
 expect(second.rows.map(row=>row.shed)).toEqual(Array.from({length},(_,index)=>index%shedEvery===0));
 expect(second.governor.counts()).toEqual({reclaims:Math.ceil(length/every),sheds:3});
});

test("a live set above the hard bound that no collection lowers backs the governor off: the gaps between background collections double up to the cap, the sheds thin out, and never a collection waits (no storm of one a second)",()=>{
 const bounds=remoteCacheMemoryBoundsV1(32*GIB),length=2000,stuck=run(32*GIB,Array.from({length},()=>bounds.hardBytes+1));
 const at=(rows:readonly {reclaim:string|null;shed:boolean}[],key:"reclaim"|"shed")=>rows.flatMap((row,index)=>(key==="reclaim"?row.reclaim!==null:row.shed)?[index]:[]);
 const reclaims=at(stuck.rows,"reclaim"),sheds=at(stuck.rows,"shed"),gaps=reclaims.slice(1).map((value,index)=>value-reclaims[index]!);
 expect(reclaims.slice(0,5)).toEqual([0,4,12,28,60]);
 expect(gaps.slice(0,6)).toEqual([4,8,16,32,64,128]);
 expect(Math.max(...gaps)).toBeLessThanOrEqual(policy.maxReclaimEverySamples);
 expect(reclaims.length).toBeLessThan(20);
 expect(sheds.length).toBeLessThan(6);
 expect(sheds[0]).toBe(0);
 expect(new Set(stuck.calls).has("full" as never)).toBe(false);
 const again=run(32*GIB,[...Array.from({length:100},()=>bounds.hardBytes+1),1,...Array.from({length:3},()=>bounds.hardBytes+1)]);
 expect(again.rows.slice(101).map(row=>row.reclaim)).toEqual(["async",null,null]);
 expect(again.rows[100]!.level).toBe(0);
});

test("every record is typed and bilingual: what was measured, the bounds, the counts, the time of the injected clock and one sentence per language, none of them speaking of a restart",()=>{
 const {records,governor}=run(32*GIB,[Math.floor(8.3*GIB)]);
 const record=records[0]!;
 expect(record.version).toBe(1);
 expect(record.stage).toBe("hard");
 expect(record.heapBytes).toBe(Math.floor(8.3*GIB));
 expect(record.softBytes).toBe(governor.bounds.softBytes);
 expect(record.hardBytes).toBe(governor.bounds.hardBytes);
 expect(record.hostBytes).toBe(32*GIB);
 expect(record.reclaims).toBe(1);
 expect(record.sheds).toBe(1);
 expect(record.atMs).toBe(2000);
 expect(record.text.en).toContain("8.3 GiB");
 expect(record.text.en).toContain("6.4 GiB");
 expect(record.text.de).toContain("harten Grenze");
 expect(record.text.en).toContain("no restart");
 expect(record.text.de).toContain("kein Neustart");
});

test("the timer samples the heap, collects and sheds at level 2 and reports the record",async()=>{
 const bounds=remoteCacheMemoryBoundsV1(32*GIB);let collected=0,shed=0;
 const record=await new Promise<RemoteCacheMemoryRecordV1>(done=>{void startRemoteCacheMemoryGovernorV1({hostBytes:32*GIB,measure:()=>bounds.hardBytes+1,reclaim:()=>{collected++;},shed:()=>{shed++;},sampleMilliseconds:1,report:done}).then(governor=>{setTimeout(()=>governor.stop(),50);});});
 expect(record.stage).toBe("hard");
 expect(collected).toBeGreaterThan(0);
 expect(shed).toBeGreaterThan(0);
 expect(await remoteCacheHeapMeasureV1().then(measure=>measure())).toBeGreaterThan(0);
});

test("the heap measure costs the same on a heap of a million objects as on an empty one: the governor samples four times a second and a measure that walks every object kept a cache of 100 million objects busy for seconds",async()=>{
 const measure=await remoteCacheHeapMeasureV1(),held:{index:number;rows:number[]}[]=[];
 for(let index=0;index<1_000_000;index++)held.push({index,rows:[index]});
 const began=process.cpuUsage();let last=0;for(let sample=0;sample<400;sample++)last=measure();
 const spent=process.cpuUsage(began);expect((spent.user+spent.system)/1000).toBeLessThan(5000);
 expect(last).toBeGreaterThan(held.length);
});

test("the buffer budget reserves copies of every exchange, refuses another exchange that does not fit, always admits the only one and releases once",()=>{
 const budget=createRemoteCacheBufferBudgetV1({bytes:1000,copies:5}),first=budget.open();
 expect(first.reserve(150)).toBe(true);
 expect(budget.used()).toBe(750);
 const second=budget.open();
 expect(second.reserve(60)).toBe(false);
 expect(second.reserve(50)).toBe(true);
 expect(budget.used()).toBe(1000);
 first.release();first.release();
 expect(budget.used()).toBe(250);
 second.release();
 expect(budget.used()).toBe(0);
 const alone=budget.open();
 expect(alone.reserve(10_000)).toBe(true);
 expect(alone.reserve(10_000)).toBe(true);
 expect(budget.used()).toBe(100_000);
 const waiting=budget.open();
 expect(waiting.reserve(1)).toBe(false);
 alone.release();waiting.release();
 expect(budget.used()).toBe(0);
 expect(remoteCacheBufferRefusalV1(budget)).toContain(" / Ausgelastet");
});

test("under pressure the budget shrinks to a quarter at level 1 and admits one exchange at a time at level 2, and grows back with the level",()=>{
 let level:RemoteCacheMemoryLevelV1=0;
 const budget=createRemoteCacheBufferBudgetV1({bytes:1000,copies:1,level:()=>level}),a=budget.open(),b=budget.open();
 expect(a.reserve(100)).toBe(true);
 expect(b.reserve(800)).toBe(true);
 b.release();
 level=1;
 const c=budget.open();
 expect(c.reserve(100)).toBe(true);
 expect(c.reserve(100)).toBe(false);
 c.release();
 level=2;
 const d=budget.open();
 expect(d.reserve(1)).toBe(false);
 a.release();d.release();
 expect(budget.open().reserve(5_000)).toBe(true);
});

const cases=(seed:number)=>{
 const random=seeded(seed),host=()=>Math.floor(random()*600*GIB);
 const hosts=Array.from({length:400},()=>({hostBytes:random()<0.1?Math.floor(random()*2*GIB):host()}));
 const governors=Array.from({length:150},()=>{
  const hostBytes=1+(random()<0.5?32*GIB:host()),bounds=remoteCacheMemoryBoundsV1(hostBytes);
  return {hostBytes,samples:Array.from({length:40},()=>Math.floor(random()<0.5?random()*bounds.softBytes*1.1:random()*bounds.hardBytes*1.3))};
 });
 return {hosts,governors};
};

test("the bounds and the governor equal an independent Python model on 400 seeded hosts and 150 seeded sample runs",()=>{
 const {hosts,governors}=cases(20261202),run1=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({policy,bounds:hosts,governors})),stdout:"pipe",stderr:"pipe"});
 expect(run1.stderr.toString()).toBe("");
 const expected=JSON.parse(run1.stdout.toString()) as {bounds:unknown[];governors:{level:RemoteCacheMemoryLevelV1;reclaim:"async"|null;shed:boolean}[][]};
 expect(hosts.map(row=>remoteCacheMemoryBoundsV1(row.hostBytes))).toEqual(expected.bounds as never);
 expect(governors.map(row=>run(row.hostBytes,row.samples).rows.map(decision=>({level:decision.level,reclaim:decision.reclaim,shed:decision.shed})))).toEqual(expected.governors);
 const flat=expected.governors.flat();
 expect(flat.filter(row=>row.level===1).length).toBeGreaterThan(50);
 expect(flat.filter(row=>row.level===2).length).toBeGreaterThan(50);
 expect(flat.filter(row=>row.shed).length).toBeGreaterThan(5);
});

test("the footprint measure sees what the process holds: 256 MiB written to memory raise it by at least 200 MiB, it is never below the heap, and it equals the operating system's own tool within 10 % where there is one",async()=>{
 const footprint=await remoteCacheFootprintMeasureV1(),memory=await remoteCacheMemoryMeasureV1(),heap=await remoteCacheHeapMeasureV1();
 expect(footprint).toBeDefined();
 const before=footprint!(),held=[new Uint8Array(256*1024*1024).fill(1)];
 const after=footprint!();
 expect(after-before).toBeGreaterThan(200*1024*1024);
 expect(memory()).toBeGreaterThanOrEqual(heap());
 expect(held[0]![0]).toBe(1);
 if(process.platform==="darwin"){
  const tool=Bun.spawnSync(["footprint","-p",String(process.pid)],{stdout:"pipe",stderr:"pipe"}),line=new TextDecoder().decode(tool.stdout).split("\n").find(row=>row.includes("Footprint:")),match=/Footprint:\s+([\d.]+)\s+(KB|MB|GB)/u.exec(line??"");
  if(match!==null){const toolBytes=Number(match[1])*({KB:1024,MB:1048576,GB:1073741824}[match[2] as "KB"|"MB"|"GB"]);expect(Math.abs(footprint!()-toolBytes)/toolBytes).toBeLessThan(0.1);}
 }
});

test("a platform without a footprint report falls back to the resident set, and the governor's default measure is the footprint measure",async()=>{
 const fallback=await remoteCacheFootprintMeasureV1("freebsd" as NodeJS.Platform);
 expect(fallback!()).toBeGreaterThan(0);
 const records:RemoteCacheMemoryRecordV1[]=[];
 const governor=await startRemoteCacheMemoryGovernorV1({hostBytes:32*GIB,sampleMilliseconds:20,reclaim:()=>{},report:record=>records.push(record),bounds:{softBytes:1,hardBytes:2,bufferBytes:1,indexBytes:1}});
 await new Promise(done=>setTimeout(done,120));governor.stop();
 expect(records[0]?.stage,"a footprint of any process is above 2 bytes").toBe("hard");
});

test("A cache that stays above its hard bound for the declared seconds is due for a handover, one below it never",()=>{
 const seconds=REMOTE_CACHE_MEMORY_POLICY_V1.recycleAfterSeconds;
 expect(remoteCacheRecycleDueV1(undefined,10**12)).toBe(false);
 expect(remoteCacheRecycleDueV1(1000,1000+seconds*1000-1)).toBe(false);
 expect(remoteCacheRecycleDueV1(1000,1000+seconds*1000)).toBe(true);
 expect(remoteCacheMemoryTextV1("recycle",{seconds,sheds:3}).de).toContain(`${seconds} s`);
});
