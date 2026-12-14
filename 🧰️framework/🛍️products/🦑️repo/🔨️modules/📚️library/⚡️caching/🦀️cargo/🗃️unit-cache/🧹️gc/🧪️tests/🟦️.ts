import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {outOfSpaceVolumePathV1,relieveUnitCachePressureV1,retryWhenFullV1,startUnitCacheCollectorV1} from "../../🚪️launch/🟦️.ts";
import {applyGcYieldingV1,gcCapacityBytesV1,gcCollectBelowFreeBytesV1,gcNeedBytesV1,gcOutOfSpaceV1,gcPressureV1,measureUnitImagesV1,measureVolumeV1,planGcV1,worstImageNeedBytesV1,type GcPressureV1} from "../🟦️.ts";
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
def below(volume):
    share=volume-int(volume*r["highWaterShare"]);room=volume-int(volume*r["lowWaterShare"])
    return max(share,min(r["collectAboveFreeBytes"],room-r["watchMinimumGapBytes"]))
def need(volume,free):
    used=max(0,volume-free)
    return used-int(volume*r["lowWaterShare"]) if free<below(volume) else 0
def decide(i):
    age=float("inf") if i["lastLaunchMs"] is None else i["nowMs"]-i["lastLaunchMs"]
    used=i["volumeBytes"]-i["freeBytes"]
    if used<=int(i["volumeBytes"]*r["lowWaterShare"]):
        return "maintain" if age>=r["maintenanceIntervalMilliseconds"] else "enough"
    if i["freeBytes"]>=below(i["volumeBytes"]):
        return "throttled" if age<r["collectorIntervalMilliseconds"] else "watch"
    if i["freeBytes"]<i["emergencyBytes"]: return "collect-now"
    return "throttled" if age<r["collectorIntervalMilliseconds"] else "launch"
print(json.dumps([{"need":need(i["volumeBytes"],i["freeBytes"]),"decision":decide(i)} for i in v["inputs"]]))
`;

function sqliteDecision(input:typeof fixture.pressureVectors[number]["input"]):{need:number;decision:GcPressureV1}{
 const db=new Database(":memory:");
 try{
  const row=db.query(`
   with i as (select ?1 as volume,?2 as free,?3 as emergency,?4 as now,?5 as last,?6+0.0 as high,?7+0.0 as low,?8 as collector,?9 as maintenance,?10 as above,?11 as gap),
   u as (select *,max(0,volume-free) as used,cast(volume*high as integer) as highBytes,cast(volume*low as integer) as lowBytes,max(volume-cast(volume*high as integer),min(above,volume-cast(volume*low as integer)-gap)) as belowBytes,case when last is null then null else now-last end as age from i)
   select case when free<belowBytes then used-lowBytes else 0 end as need,
          case when used<=lowBytes then case when age is null or age>=maintenance then 'maintain' else 'enough' end
               when free>=belowBytes then case when age is not null and age<collector then 'throttled' else 'watch' end
               when free<emergency then 'collect-now'
               when age is not null and age<collector then 'throttled' else 'launch' end as decision from u`).get(input.volumeBytes,input.freeBytes,input.emergencyBytes,input.nowMs,input.lastLaunchMs,rules.highWaterShare,rules.lowWaterShare,rules.collectorIntervalMilliseconds,rules.maintenanceIntervalMilliseconds,rules.collectAboveFreeBytes,rules.watchMinimumGapBytes) as {need:number;decision:GcPressureV1};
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
  const split=()=>({shards:2,capacityBytes:2*GIB,usedBytes:0,allocatedBytes:0,slackBytes:0,freeBytes:2*GIB}) as unknown as NonNullable<ReturnType<NonNullable<Parameters<typeof gcCapacityBytesV1>[2]>>>,plain=()=>undefined;
  expect(measureVolumeV1(root,GIB,split).imageNeedBytes).toBe(worstImageNeedBytesV1(root));
  expect(gcCapacityBytesV1(root,GIB,split),"a split root is at least as large as its images").toBe(2*GIB);expect(gcCapacityBytesV1(root,1000*GIB,split)).toBe(1000*GIB);
  expect(measureVolumeV1(root,GIB,split).volumeBytes,"the home image alone does not clip the volume").toBe(2*GIB);expect(gcCapacityBytesV1(join(directory,"plain"),123,plain)).toBe(123);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("full-volume diagnostics select the issued write mount and await its terminal guidance",async()=>{
 const oracle=pythonOracle(`import json,sys
v=json.load(sys.stdin)
print(json.dumps([r["writeRoot"] if r["writeRoot"] is not None else r["root"] for r in v["cases"]]))`,outOfSpaceFixture);
 expect(outOfSpaceFixture.cases.map(row=>outOfSpaceVolumePathV1(row.root,row.writeRoot??undefined))).toEqual((oracle) as never);
 const events:string[]=[];let calls=0;
 await retryWhenFullV1(async()=>{events.push("run");return {full:++calls<=2};},{collect:async()=>{events.push("collect");},stillFull:async()=>{await Promise.resolve();events.push("guidance");}});
 events.push("returned");expect(events).toEqual(["run","collect","run","guidance","returned"]);
});

test("the collection starts above the free space a command needs, so the image evicts itself before any gate refuses (40 GiB: 8 GiB; larger and tiny images: the share)",()=>{
 const floor=rules.collectAboveFreeBytes;
 expect(floor).toBe(8*GIB);
 const observed=32*GIB-1024**2,room=observed-Math.floor(observed*rules.lowWaterShare);
 expect(gcCollectBelowFreeBytesV1(observed)).toBe(room-rules.watchMinimumGapBytes);
 expect(gcCollectBelowFreeBytesV1(observed)).toBeGreaterThan(6*GIB);
 expect(gcCollectBelowFreeBytesV1(40*GIB)).toBe(8*GIB);
 expect(gcNeedBytesV1(40*GIB,8.5*GIB)).toBe(0);
 expect(gcNeedBytesV1(40*GIB,5.2*GIB)).toBe(40*GIB-5.2*GIB-30*GIB);
 expect(gcPressureV1({volumeBytes:40*GIB,freeBytes:7*GIB,emergencyBytes:4*GIB,nowMs:1e9,lastLaunchMs:null})).toBe("launch");
 expect(gcPressureV1({volumeBytes:40*GIB,freeBytes:9*GIB,emergencyBytes:4*GIB,nowMs:1e9,lastLaunchMs:null})).toBe("watch");
 expect(gcCollectBelowFreeBytesV1(228*GIB)).toBe(228*GIB-Math.floor(228*GIB*rules.highWaterShare));
 expect(gcCollectBelowFreeBytesV1(96*GIB)).toBe(12*GIB);
 expect(gcCollectBelowFreeBytesV1(4096)).toBe(512);
});
