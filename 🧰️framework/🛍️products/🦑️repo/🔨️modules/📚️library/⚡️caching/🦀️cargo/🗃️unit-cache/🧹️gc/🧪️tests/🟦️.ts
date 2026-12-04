import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {ballastPathV1} from "../🛟️ballast/🟦️.ts";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {outOfSpaceVolumePathV1,relieveUnitCachePressureV1,retryWhenFullV1,startUnitCacheCollectorV1} from "../../🚪️launch/🟦️.ts";
import {tryClaimV1} from "../../🔒️lock/🟦️.ts";
import {applyGcYieldingV1,collectGarbageSingleFlightV1,gcCapacityBytesV1,gcNeedBytesV1,gcOutOfSpaceV1,gcPressureV1,measureUnitImagesV1,measureVolumeV1,planGcV1,watchUnitCachePressureV1,worstImageNeedBytesV1,type GcPressureV1} from "../🟦️.ts";
import {readFillSamplesV1} from "../📈️fill/🟦️.ts";
import {retryAfterOutOfSpaceV1,withUnitPressureRecheckV1} from "../../🚪️launch/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import outOfSpaceFixture from "./🧫️fixtures/out-of-space.json" with {type:"json"};

const rules=UNIT_CACHE_POLICY_V1.gc,GIB=1024**3,base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});
const scratch=()=>mkdtempSync(join(base,"ucp-"));
const ajv=new Ajv({strict:true});ajv.addSchema(schema);
const validator=(name:string)=>ajv.getSchema(`${schema.$id}#/definitions/${name}`)!;

function pythonOracle(program:string,input:unknown):unknown{
 const run=spawnSync(testPythonV1()??"python3",["-I","-c",program],{input:JSON.stringify(input),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);
}

const pythonPressure=`
import json,sys
v=json.load(sys.stdin);r=v["rules"]
def need(volume,free):
    used=max(0,volume-free)
    return used-int(volume*r["lowWaterShare"]) if used>int(volume*r["highWaterShare"]) else 0
def decide(i):
    age=float("inf") if i["lastLaunchMs"] is None else i["nowMs"]-i["lastLaunchMs"]
    used=i["volumeBytes"]-i["freeBytes"]
    if used<=int(i["volumeBytes"]*r["lowWaterShare"]):
        return "maintain" if age>=r["maintenanceIntervalMilliseconds"] else "enough"
    if used<=int(i["volumeBytes"]*r["highWaterShare"]):
        return "throttled" if age<r["collectorIntervalMilliseconds"] else "watch"
    if i["freeBytes"]<i["emergencyBytes"]: return "collect-now"
    return "throttled" if age<r["collectorIntervalMilliseconds"] else "launch"
print(json.dumps([{"need":need(i["volumeBytes"],i["freeBytes"]),"decision":decide(i)} for i in v["inputs"]]))
`;

function sqliteDecision(input:typeof fixture.pressureVectors[number]["input"]):{need:number;decision:GcPressureV1}{
 const db=new Database(":memory:");
 try{
  const row=db.query(`
   with i as (select ?1 as volume,?2 as free,?3 as emergency,?4 as now,?5 as last,?6+0.0 as high,?7+0.0 as low,?8 as collector,?9 as maintenance),
   u as (select *,max(0,volume-free) as used,cast(volume*high as integer) as highBytes,cast(volume*low as integer) as lowBytes,case when last is null then null else now-last end as age from i)
   select case when used>highBytes then used-lowBytes else 0 end as need,
          case when used<=lowBytes then case when age is null or age>=maintenance then 'maintain' else 'enough' end
               when used<=highBytes then case when age is not null and age<collector then 'throttled' else 'watch' end
               when free<emergency then 'collect-now'
               when age is not null and age<collector then 'throttled' else 'launch' end as decision from u`).get(input.volumeBytes,input.freeBytes,input.emergencyBytes,input.nowMs,input.lastLaunchMs,rules.highWaterShare,rules.lowWaterShare,rules.collectorIntervalMilliseconds,rules.maintenanceIntervalMilliseconds) as {need:number;decision:GcPressureV1};
  return row;
 }finally{db.close();}
}

function seeded(seed:number){let state=seed>>>0;return()=>{state=(Math.imul(state,1664525)+1013904223)>>>0;return state/4294967296;};}

test("the water marks are ordered, leave one compile of room above the high-water mark, and the pressure vectors validate against the schema",()=>{
 expect(rules.lowWaterShare).toBeLessThan(rules.highWaterShare);expect(rules.highWaterShare).toBeLessThan(1);expect(rules.lowWaterShare).toBeGreaterThan(0);
 expect(rules.collectorIntervalMilliseconds).toBeLessThanOrEqual(rules.maintenanceIntervalMilliseconds);
 for(const row of fixture.pressureVectors)expect(validator("PressureVector")(row),row.name).toBe(true);
 for(const row of fixture.outOfSpaceVectors)expect(validator("OutOfSpaceVector")(row)).toBe(true);
});

test("pressure decisions equal the vectors, a Python oracle and a SQLite oracle on seeded random states",()=>{
 const random=seeded(20261022),inputs=fixture.pressureVectors.map(row=>row.input);
 for(let round=0;round<400;round++){
  const volumeBytes=1000+Math.floor(random()*(60*GIB)),freeBytes=Math.floor(random()*volumeBytes*(random()<0.5?0.3:1)),now=2_000_000_000;
  inputs.push({volumeBytes,freeBytes,emergencyBytes:Math.floor(random()*8*GIB),nowMs:now,lastLaunchMs:random()<0.2?null:now-Math.floor(random()*1_500_000)});
 }
 const python=pythonOracle(pythonPressure,{rules,inputs}) as Array<{need:number;decision:GcPressureV1}>;
 inputs.forEach((input,index)=>{
  const decision=gcPressureV1(input),need=gcNeedBytesV1(input.volumeBytes,input.freeBytes);
  expect({need,decision},"python "+index).toEqual(python[index]!);
  expect({need,decision},"sqlite "+index).toEqual(sqliteDecision(input));
  if(index<fixture.pressureVectors.length)expect(decision,fixture.pressureVectors[index]!.name).toBe(fixture.pressureVectors[index]!.decision as GcPressureV1);
 });
});

test("a collection frees exactly down to the low-water mark when enough is collectable, and never when the image is at or below the high-water mark",()=>{
 const volume=1000,lanes=Array.from({length:10},(_,index)=>({id:"l"+index,bytes:20,incrementalBytes:0,lastUsedMs:1000+index,live:false}));
 const input=(free:number)=>({capacityBytes:100000,volumeBytes:volume,freeBytes:free,nowMs:2000,lanes});
 expect(planGcV1(input(200))).toEqual({removeLanes:[],removeIncremental:[]});
 for(const free of[199,150,100,50]){
  const plan=planGcV1(input(free)),freed=plan.removeLanes.length*20,need=gcNeedBytesV1(volume,free);
  expect(freed,"free "+free).toBeGreaterThanOrEqual(need);expect(freed-need,"free "+free).toBeLessThan(20);
 }
});

test("pressure never removes the retained lane that lives in its own image: its bytes are what filled the image, so a removal only restarts the same build empty, while every other idle lane still goes first and a retained lane of the home image still goes last",()=>{
 const lane=(id:string,lastUsedMs:number,extra:Record<string,unknown>={})=>({id,bytes:20,incrementalBytes:0,lastUsedMs,live:false,...extra});
 const cases=[
  {name:"sole own retained lane",lanes:[lane("pf943c0",1000,{retained:true,own:true})],free:50},
  {name:"own retained lane and an older idle lane",lanes:[lane("pa",100),lane("pf943c0",1000,{retained:true,own:true})],free:100},
  {name:"retained lane of the home image still goes last",lanes:[lane("pa",100),lane("pb",1000,{retained:true})],free:100},
  {name:"own lane that is not retained goes as any other",lanes:[lane("pa",100,{own:true}),lane("pb",1000,{retained:true,own:true})],free:100}
 ].map(row=>({...row,input:{capacityBytes:1000000,volumeBytes:1000,freeBytes:row.free,nowMs:2000,lanes:row.lanes}}));
 const python=pythonOracle(`
import json,sys
v=json.load(sys.stdin)
out=[]
for case in v["cases"]:
 lanes=sorted([l for l in case["lanes"] if not l["live"]],key=lambda l:(l["lastUsedMs"],l["id"]))
 volume,free=case["volumeBytes"],case["freeBytes"]
 used=volume-free
 need=used-int(volume*v["low"]) if used>int(volume*v["high"]) else 0
 order=[l for l in lanes if not l.get("retained")]+[l for l in lanes if l.get("retained") and not l.get("own")]
 removed=[];freed=0
 for l in order:
  if freed>=need:break
  removed.append(l["id"]);freed+=l["bytes"]
 out.append(sorted(removed))
print(json.dumps(out))
`,{low:rules.lowWaterShare,high:rules.highWaterShare,cases:cases.map(row=>({...row.input,lanes:row.lanes}))}) as string[][];
 cases.forEach((row,index)=>{const plan=planGcV1(row.input);expect(plan.removeLanes,row.name).toEqual(python[index]!);});
 expect(planGcV1(cases[0]!.input).removeLanes).toEqual([]);
 expect(planGcV1(cases[1]!.input).removeLanes).toEqual(["pa"]);
 expect(planGcV1(cases[2]!.input).removeLanes).toContain("pa");
});

test("compiler output is classified as out of space by the operating system's error number or message, never by an unrelated error",()=>{
 const python=pythonOracle(`
import json,re,sys
v=json.load(sys.stdin)
print(json.dumps([any(re.search(p,t) for p in v["patterns"]) for t in v["texts"]]))
`,{patterns:rules.outOfSpacePatterns,texts:fixture.outOfSpaceVectors.map(row=>row.text)}) as boolean[];
 fixture.outOfSpaceVectors.forEach((row,index)=>{expect(gcOutOfSpaceV1(row.text),row.text).toBe(row.outOfSpace);expect(python[index],"python "+row.text).toBe(row.outOfSpace);});
 expect(rules.outOfSpaceRetries).toBe(1);
});

test("a second collector finds the claim taken and reports running; a free claim is released after the collection",async()=>{
 const root=scratch();
 try{
  const held=tryClaimV1(join(root,UNIT_CACHE_POLICY_V1.layout.locks),rules.collectorClaim)!;
  expect(await collectGarbageSingleFlightV1(root,1000)).toEqual({running:true});
  held.release();
  const result=await collectGarbageSingleFlightV1(root,1000);expect(result.running).toBe(false);
  const again=tryClaimV1(join(root,UNIT_CACHE_POLICY_V1.layout.locks),rules.collectorClaim);expect(again).toBeDefined();again!.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a long collection reports progress, can be cancelled between items, and keeps the items it did not reach",async()=>{
 const root=scratch(),lanes=Array.from({length:6},(_,index)=>"l"+index);
 try{
  const seen:number[]=[],controller=new AbortController();
  await expect(applyGcYieldingV1(root,{removeLanes:lanes,removeIncremental:[]},Date.now(),{signal:controller.signal,progress:(done,total)=>{seen.push(done);expect(total).toBe(6);if(done===2)controller.abort(new Error("cancelled"));}})).rejects.toThrow("cancelled");
  expect(seen).toEqual([1,2]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("pressure relief launches nothing below the high-water mark, one background collector above it, throttles the next one, and collects inline below one compile's headroom",async()=>{
 const root=scratch(),reports:string[]=[],started:string[]=[],volume=48*GIB;
 try{
  const relieve=(free:number,language:"en"|"de",nowMs:number)=>relieveUnitCachePressureV1({root,capacityBytes:44*GIB,emergencyBytes:4*GIB,environment:{},language,report:line=>reports.push(line),nowMs,measure:()=>({volumeBytes:volume,freeBytes:free}),start:options=>{started.push(options.root);writeFileSync(join(options.root,"gc.stamp"),String(nowMs));return{state:"started"};}});
  const now=Date.now();
  expect(await relieve(30*GIB,"en",now)).toBe("maintain");expect(started.length).toBe(1);expect(reports).toEqual([]);
  expect(await relieve(30*GIB,"en",now+1000)).toBe("enough");expect(started.length).toBe(1);
  expect(await relieve(8*GIB,"en",now+1500)).toBe("throttled");expect(started.length).toBe(1);
  expect(await relieve(8*GIB,"en",now+rules.collectorIntervalMilliseconds+1500)).toBe("watch");expect(started.length).toBe(2);expect(reports).toEqual([]);
  expect(await relieve(5*GIB,"en",now+1600)).toBe("throttled");expect(started.length).toBe(2);
  expect(await relieve(5*GIB,"de",now+2*rules.collectorIntervalMilliseconds+2000)).toBe("launch");expect(started.length).toBe(3);
  expect(reports.length).toBe(1);expect(reports[0]).toContain("Hochwassermarke");expect(reports[0]).toContain("90 %");
  expect(await relieve(2*GIB,"en",now+2*rules.collectorIntervalMilliseconds+3000)).toBe("collect-now");expect(started.length).toBe(3);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the real background collector starts detached, takes the claim, collects and logs its result",async()=>{
 const root=scratch();
 try{
  mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
  const result=startUnitCacheCollectorV1({root,capacityBytes:1000,environment:process.env});expect(result).toEqual({state:"started"});
  expect(existsSync(join(root,"gc.stamp"))).toBe(true);
  const log=join(root,"gc.log");let text="";
  for(let attempt=0;attempt<200&&!text.includes("\"running\"");attempt++){await new Promise(done=>setTimeout(done,50));try{text=readFileSync(log,"utf8");}catch{}}
  expect(JSON.parse(text.trim().split("\n").pop()!)).toMatchObject({running:false,applied:{lanes:0,incremental:0}});
  expect(startUnitCacheCollectorV1({root:join(root,"missing","\0bad"),capacityBytes:1000,environment:{}})).toMatchObject({state:"failed"});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a command that ran out of space is repeated exactly once after the cleanup, and only then is the image reported as still full",async()=>{
 for(const[name,outcomes,runs,collected,reported]of[["succeeds",[false],1,0,0],["recovers",[true,false],2,1,0],["stays full",[true,true],2,1,1],["fails otherwise",[false],1,0,0]] as const){
  let run=0,collect=0,full=0;
  const last=await retryWhenFullV1(async()=>({full:outcomes[Math.min(run++,outcomes.length-1)]!,run}),{collect:async()=>{collect++;},stillFull:()=>{full++;}});
  expect({name,runs:run,collected:collect,reported:full,full:last.full}).toEqual({name,runs,collected,reported,full:outcomes[outcomes.length-1]});
 }
 let calls=0;await retryWhenFullV1(async()=>({full:++calls>0}),{collect:async()=>{},stillFull:()=>{}},3);expect(calls).toBe(4);
});

const gib=GIB,volume=48*GIB;
function clock(){let time=1_000_000;return{now:()=>time,sleep:async(milliseconds:number)=>{time+=milliseconds;}};}

test("the watching collector collects whenever the image falls below its floor, only watches between floor and target, ends after the quiet period, the stalled rounds or its lifetime, and leaves a fill sample per poll",async()=>{
 const root=scratch();mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
 try{
  const time=clock();let free=30*gib,collected=0;const measure=()=>({volumeBytes:volume,freeBytes:free}),collect=(async()=>{collected++;free+=8*gib;return{running:false as const,plan:{removeLanes:[],removeIncremental:[],removeObjects:[]},applied:{lanes:0,incremental:0,objects:0,sessions:0,units:3}};}) as never;
  const quiet=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure,collect});
  expect(quiet).toMatchObject({state:"done",reason:"quiet",collections:0});expect(quiet.state==="done"&&quiet.rounds).toBe(Math.floor(rules.watchQuietMilliseconds/rules.watchSenseMilliseconds)+1);
  free=5*gib;const relieved=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure,collect});
  expect(relieved).toMatchObject({state:"done",reason:"quiet",collections:1});expect(collected).toBe(1);expect(relieved.state==="done"&&relieved.freedBytes).toBe(8*gib);
  free=9*gib;const alert=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure,collect:(async()=>({running:false as const,plan:{removeLanes:[],removeIncremental:[],removeObjects:[]},applied:{lanes:0,incremental:0,objects:0,sessions:0,units:0}})) as never});
  expect(alert).toMatchObject({state:"done",reason:"expired",collections:Math.floor(rules.watchMaximumMilliseconds/rules.maintenanceIntervalMilliseconds)+1});expect(alert.state==="done"&&alert.rounds).toBeGreaterThan(100);
  free=2*gib;const stalled=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure,collect:(async()=>({running:false as const,plan:{removeLanes:[],removeIncremental:[],removeObjects:[]},applied:{lanes:0,incremental:0,objects:0,sessions:0,units:0}})) as never});
  expect(stalled).toMatchObject({state:"done",reason:"stalled",collections:rules.watchStalledRounds});
  expect(readFillSamplesV1(root).length).toBeGreaterThan(100);const scans=readFillSamplesV1(root).filter(row=>row.profiles!==undefined);expect(scans.length).toBeGreaterThan(2);expect(scans.some((row,index)=>index>0&&row.atMs-scans[index-1]!.atMs>=rules.watchScanMilliseconds),"a long watch scans the profiles again after the scan interval").toBe(true);expect(scans.filter(row=>row.atMs>1_000_000+rules.watchQuietMilliseconds*2).length).toBeGreaterThan(0);expect(readFillSamplesV1(root).every(row=>row.volumeBytes===volume)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the watching collector senses a burst within one sense interval, retries a fruitless collection only after the poll interval, and samples the fill at the poll interval",async()=>{
 const root=scratch();mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
 try{
  const time=clock(),dropAt=1_000_000+20_000;let free=30*GIB;const collectedAt:number[]=[],measure=()=>({volumeBytes:volume,freeBytes:time.now()>=dropAt?free:30*GIB});
  const collect=(async()=>{collectedAt.push(time.now());return{running:false as const,plan:{removeLanes:[],removeIncremental:[],removeObjects:[]},applied:{lanes:0,incremental:0,objects:0,sessions:0,units:collectedAt.length<3?0:2}};}) as never;
  free=2*GIB;const done=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure:()=>{const row=measure();if(collectedAt.length>=3)free=30*GIB;return row;},collect});
  expect(collectedAt[0]!-dropAt,"the burst is met within one sense interval").toBeLessThanOrEqual(rules.watchSenseMilliseconds);
  expect(collectedAt[1]!-collectedAt[0]!,"a fruitless collection is not repeated every second").toBeGreaterThanOrEqual(rules.watchPollMilliseconds);
  expect(collectedAt[2]!-collectedAt[1]!).toBeGreaterThanOrEqual(rules.watchPollMilliseconds);
  expect(done).toMatchObject({state:"done",reason:"quiet",collections:3});
  const samples=readFillSamplesV1(root);expect(samples.length).toBeGreaterThan(1);expect(samples.every((row,index)=>index===0||row.atMs-samples[index-1]!.atMs>=rules.watchPollMilliseconds)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("one watcher owns a cache root, a cancellation ends it cleanly and frees the claim, and the first poll after cancellation is never skipped",async()=>{
 const root=scratch();mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
 try{
  const time=clock(),controller=new AbortController(),measure=()=>({volumeBytes:volume,freeBytes:9*gib});let polls=0;
  const first=watchUnitCachePressureV1(root,volume,{now:time.now,measure,signal:controller.signal,sleep:async()=>{if(++polls===3)controller.abort(new Error("cancelled"));time.sleep(rules.watchPollMilliseconds);}});
  expect(await first).toMatchObject({state:"done",reason:"cancelled",rounds:3});
  const claim=tryClaimV1(join(root,UNIT_CACHE_POLICY_V1.layout.locks),rules.watchClaim);expect(claim).toBeDefined();
  expect(await watchUnitCachePressureV1(root,volume,{now:time.now,measure,sleep:time.sleep})).toEqual({state:"running"});claim!.release();
  expect((await watchUnitCachePressureV1(root,volume,{now:time.now,measure:()=>({volumeBytes:volume,freeBytes:40*gib}),sleep:time.sleep})).state).toBe("done");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a long compile re-checks the image on a timer and stops checking when it ends, and an out-of-space failure collects once and runs the build again",async()=>{
 let checks=0,tick:(()=>void)|undefined,stopped=0,interval=0;const timer=(callback:()=>void,milliseconds:number)=>{tick=callback;interval=milliseconds;return()=>{stopped++;tick=undefined;};};
 const result=await withUnitPressureRecheckV1(async()=>{checks++;throw Error("a failing check never fails the compile");},async()=>{for(let index=0;index<3;index++)tick!();await Promise.resolve();return "built";},20,timer);
 expect(result).toBe("built");expect(interval).toBe(20);expect(checks).toBe(3);expect(stopped,"the timer stops when the compile ends").toBe(1);expect(tick).toBeUndefined();
 stopped=0;await expect(withUnitPressureRecheckV1(async()=>undefined,async()=>{throw Error("compile failed");},20,timer)).rejects.toThrow("compile failed");expect(stopped,"and when it fails").toBe(1);
 const root=scratch(),store=join(root,"m");mkdirSync(join(store,"u",UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
 try{
  let runs=0;const lines:string[]=[];
  const value=await retryAfterOutOfSpaceV1({store,language:"en",report:line=>lines.push(line)},async()=>{if(++runs===1)throw Object.assign(Error("rustc failed: No space left on device (os error 28)"),{});return "ok";});
  expect(value).toBe("ok");expect(runs).toBe(2);expect(lines.length).toBe(1);expect(lines[0]).toContain("ran out of space");
  await expect(retryAfterOutOfSpaceV1({store,language:"en",report:()=>undefined},async()=>{throw Error("type error");})).rejects.toThrow("type error");
  let twice=0;const waits:number[]=[];await expect(retryAfterOutOfSpaceV1({store,language:"de",report:()=>undefined,sleep:async ms=>{waits.push(ms);}},async()=>{twice++;throw Error("ENOSPC: no space");})).rejects.toMatchObject({name:"NativeImageFullErrorV1",code:"ENOSPC"});expect(twice).toBe(4);expect(waits).toEqual([0,2000,8000]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a cache root whose volume can be read reports its facts, one that cannot is flagged unmeasured and counts as empty so that no collection starts on a guess",()=>{
 const root=mkdtempSync(join(tmpdir(),"unit-volume-"));
 try{
  const real=measureVolumeV1(root,1000),independent=JSON.parse(spawnSync(testPythonV1()!,["-I","-c","import json,os,sys\ns=os.statvfs(sys.argv[1])\nprint(json.dumps([s.f_blocks*s.f_frsize,s.f_bavail*s.f_frsize]))",root],{encoding:"utf8"}).stdout) as [number,number];
  expect(real.unmeasured).toBeUndefined();expect(Math.abs(real.volumeBytes-independent[0])/independent[0]).toBeLessThan(0.01);expect(real.freeBytes).toBeLessThanOrEqual(real.volumeBytes);
  expect(measureVolumeV1(join(root,"missing"),4096)).toEqual({volumeBytes:4096,freeBytes:4096,unmeasured:true});
  expect(gcNeedBytesV1(4096,4096)).toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a split cache root is measured image by image: a path belongs to the longest mount point that leads it, a plain root is one image, and a full image alone makes the volume needy",()=>{
 const directory=scratch();
 try{
  const root=join(directory,"m","u");mkdirSync(join(root,"l/pa/prototype"),{recursive:true});mkdirSync(join(directory,"m/b/p"),{recursive:true});
  expect(measureUnitImagesV1(root),"no ledger, no split").toBeUndefined();expect(worstImageNeedBytesV1(root)).toBe(0);
  mkdirSync(join(directory,"s/pa"),{recursive:true});writeFileSync(join(directory,"s/pa/fixed.dmg"),"x");writeFileSync(join(directory,"fixed.dmg"),"x");
  writeFileSync(join(directory,"shards.jsonl"),JSON.stringify({type:"born",id:"pa",key:"pa",root:0,path:"u/l/pa",capacityBytes:2*GIB,atMs:1})+"\n");
  const images=measureUnitImagesV1(root)!;expect(images).toBeDefined();
  expect(images.of(join(root,"l/pa/prototype/build/serde/x"))).toBe("pa");expect(images.of(join(root,"l/pa"))).toBe("pa");expect(images.of(join(root,"l/pab/build"))).toBe("home");expect(images.of(join(directory,"m/b/p/prototype"))).toBe("home");
  expect(images.needBytes("pa")).toBeGreaterThanOrEqual(0);expect(images.budgetBytes!("pa")).toBeGreaterThan(0);expect(typeof images.satisfied("pa")).toBe("boolean");expect(images.needBytes("gone")).toBe(0);
  expect(measureVolumeV1(root,GIB).imageNeedBytes).toBe(worstImageNeedBytesV1(root));
  expect(gcCapacityBytesV1(root,GIB),"a split root is at least as large as its images").toBeGreaterThanOrEqual(2*GIB);expect(gcCapacityBytesV1(root,1000*GIB)).toBe(1000*GIB);
  expect(measureVolumeV1(root,GIB).volumeBytes,"the home image alone does not clip the volume").toBeGreaterThanOrEqual(2*GIB);expect(gcCapacityBytesV1(join(directory,"plain"),123)).toBe(123);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the watching collector reacts to the host watermarks: below the hard one it collects for the host's shortfall though its image is roomy, at the critical one it gives the ballast back, and it shrinks idle images once per poll; above them it does nothing",async()=>{
 const root=scratch();mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});
 try{
  const time=clock();let host=60*gib,collected=0,shrunk=0;const atCollect:boolean[]=[];const measure=()=>({volumeBytes:volume,freeBytes:30*gib}),shrink=async()=>{shrunk++;},collect=(async()=>{collected++;atCollect.push(existsSync(ballastPathV1(root)));host+=30*gib;return{running:false as const,plan:{removeLanes:[],removeIncremental:[],removeObjects:[]},applied:{lanes:0,incremental:0,objects:0,sessions:0,units:3}};}) as never;
  const calm=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure,collect,host:()=>host,shrink});expect(calm).toMatchObject({state:"done",reason:"quiet",collections:0});expect(shrunk).toBe(0);
  writeFileSync(ballastPathV1(root),Buffer.alloc(1048576));host=15*gib;const hard=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure,collect,host:()=>host,shrink});expect(hard).toMatchObject({state:"done",collections:1});expect(collected).toBe(1);expect(shrunk).toBeGreaterThan(0);
  writeFileSync(ballastPathV1(root),Buffer.alloc(1048576));host=3*gib;const critical=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure,collect,host:()=>host,shrink});expect(critical).toMatchObject({state:"done",collections:1});expect(collected).toBe(2);expect(atCollect,"the ballast was given back before the collection at the critical watermark").toEqual([true,false]);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("full-volume diagnostics select the issued write mount and await its terminal guidance",async()=>{
 const oracle=pythonOracle(`import json,sys
v=json.load(sys.stdin)
print(json.dumps([r["writeRoot"] if r["writeRoot"] is not None else r["root"] for r in v["cases"]]))`,outOfSpaceFixture);
 expect(outOfSpaceFixture.cases.map(row=>outOfSpaceVolumePathV1(row.root,row.writeRoot??undefined))).toEqual(oracle);
 const events:string[]=[];let calls=0;
 await retryWhenFullV1(async()=>{events.push("run");return {full:++calls<=2};},{collect:async()=>{events.push("collect");},stillFull:async()=>{await Promise.resolve();events.push("guidance");}});
 events.push("returned");expect(events).toEqual(["run","collect","run","guidance","returned"]);
});

test("compiler image recovery keeps watching after physical gains or retired outputs",async()=>{
 const contract=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures/recovery-progress.schema.json"),"utf8"));
 expect(ajv.compile(contract)(contract.const)).toBe(true);
 using db=new Database(":memory:");
 for(const row of contract.const as readonly {id:string;gainedMiB:number;targets:number;retired:number;otherCollector:boolean;expected:string}[]){
  const root=scratch(),time=clock();let rounds=0,freeBytes=2*GIB;
  const oracle=db.query("select case when ?1>0 or ?2+?3>0 then 'quiet' else 'stalled' end reason").get(row.gainedMiB,row.targets,row.retired) as {reason:string};
  const collect:typeof collectGarbageSingleFlightV1=async()=>{
   rounds++;
   const progress=rounds===rules.watchStalledRounds;
   if(progress)freeBytes+=row.gainedMiB*1024**2;
   if(rounds>rules.watchStalledRounds)freeBytes=30*GIB;
   if(progress&&row.otherCollector)return{running:true};
   return{running:false,plan:{removeLanes:[],removeIncremental:[]},applied:{lanes:0,incremental:0,sessions:0,units:0,targets:progress?row.targets:0,retired:progress?row.retired:0}};
  };
  try{
   const result=await watchUnitCachePressureV1(root,volume,{now:time.now,sleep:time.sleep,measure:()=>({volumeBytes:volume,freeBytes}),collect,profiles:async()=>({}),host:()=>Infinity});
   expect(result,row.id).toMatchObject({state:"done",reason:oracle.reason,collections:rules.watchStalledRounds+(row.expected==="quiet"?1:0)});
   expect(oracle.reason,row.id).toBe(row.expected);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
