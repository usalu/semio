import {Database} from "bun:sqlite";
import reclaimCases from "./🧫️fixtures/🕰️reclaim.json";
import writerCases from "./🧫️fixtures/🧾️writer-observation.json";
import writableCases from "./🧫️fixtures/💾️writable.json";
import sampleCases from "./🧫️fixtures/📝️sample-bytes.json";
import fullVolumeCases from "./🧫️fixtures/💽️full-volume.json";
import {tryClaimWithBallastV1} from "../../🛟️ballast/🟦️.ts";
import {commandWriteBytesV1} from "../../../../../../🏃️process/🦀️cargo/🚪️launcher/🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import fixture from "./🧫️fixtures/🔣️.json";
import componentSchema from "../🧬️schema/🔣️.json";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import {planGcV1,type GcInputV1} from "../../🟦️.ts";
import {activeScriptProcessWaitsV1,admissionWaitedMillisecondsV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {nativeImageBackingFilenameV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {HEADROOM_POLICY_V1 as policy,admitImageHeadroomV1,createEffectiveMeasureV1,createHonestMeasureV1,headroomWritableBytesV1,headroomSampleBytesV1,headroomImageMountV1,decideHeadroomV1,headroomEstimateV1,headroomFloorBytesV1,headroomOutstandingV1,headroomPriorV1,headroomQuantileV1,headroomTextV1,readHeadroomHistoryV1,readHeadroomLedgerV1,recordHeadroomSampleV1,type HeadroomHistoryV1,type HeadroomInputV1,type HeadroomRowV1} from "../🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const GIB=1024**3,volume=48*GIB,layout=UNIT_CACHE_POLICY_V1.layout;
const ajv=new Ajv({strict:true});ajv.addSchema(componentSchema,"headroom.json");
const python=(rows:readonly unknown[]):unknown[]=>{const run=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧬️schema/🔣️.json")],{stdin:new TextEncoder().encode(JSON.stringify(rows))});expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);return JSON.parse(new TextDecoder().decode(run.stdout));};
const scratch=():string=>mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"h-"));
const noSleep=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise((done,fail)=>{if(signal?.aborted){fail(signal.reason);return;}setTimeout(done,Math.min(milliseconds,4));});

test("an explicit retry minimum is held in the existing headroom ledger",async()=>{
 const root=scratch();
 try{
  const base={root,capacityBytes:volume,classes:["lane"],temperature:"cold" as const,label:"retry",language:"en" as const,report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:40*GIB}),sleep:noSleep};
  const minimumBytes=12*GIB,lease=await admitImageHeadroomV1({...base,minimumBytes});
  expect(lease.reservedBytes).toBeGreaterThanOrEqual(minimumBytes);
  expect(readHeadroomLedgerV1(root).find(row=>row.id===lease.id)?.reservedBytes).toBe(lease.reservedBytes);
  await lease.release();
  await expect(admitImageHeadroomV1({...base,minimumBytes:-1})).rejects.toThrow();
  await expect(admitImageHeadroomV1({...base,minimumBytes,measure:()=>({volumeBytes:volume,freeBytes:0,unmeasured:true})})).rejects.toThrow();
  await expect(admitImageHeadroomV1({...base,minimumBytes,writeRecord:()=>{throw Error("ledger unavailable");}})).rejects.toThrow("ledger unavailable");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the fixture is closed and every vector equals the independent Python oracle",()=>{
 const validate=ajv.compile({$ref:"headroom.json#/definitions/Vectors"});expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 for(const vector of fixture.floors)expect(headroomFloorBytesV1(vector.volumeBytes),vector.name).toBe(vector.expected);
 for(const vector of fixture.priors)expect(headroomPriorV1(vector.classes,vector.temperature as "warm"|"cold") as unknown,vector.name).toEqual(vector.expected);
 for(const vector of fixture.quantiles)expect(headroomQuantileV1(vector.values,vector.basisPoints),vector.name).toBe(vector.expected);
 for(const vector of fixture.estimates)expect(headroomEstimateV1(vector.input.history as HeadroomHistoryV1,vector.input.classes,vector.input.prior,vector.input.volumeBytes) as unknown,vector.name).toEqual(vector.expected);
 for(const vector of fixture.outstanding)expect(headroomOutstandingV1(vector.input.row as HeadroomRowV1,vector.input.nowMs),vector.name).toBe(vector.expected);
 for(const vector of fixture.decisions)expect(decideHeadroomV1(vector.input as HeadroomInputV1) as unknown,vector.name).toEqual(vector.expected);
 expect(python(fixture.priors.map(vector=>({kind:"prior",input:{classes:vector.classes,temperature:vector.temperature}})))).toEqual(fixture.priors.map(vector=>vector.expected));
 expect(python(fixture.floors.map(vector=>({kind:"floor",input:vector.volumeBytes})))).toEqual(fixture.floors.map(vector=>vector.expected));
 expect(python(fixture.quantiles.map(vector=>({kind:"quantile",input:{values:vector.values,basisPoints:vector.basisPoints}})))).toEqual(fixture.quantiles.map(vector=>vector.expected));
 expect(python(fixture.estimates.map(vector=>({kind:"estimate",input:vector.input})))).toEqual(fixture.estimates.map(vector=>vector.expected));
 expect(python(fixture.outstanding.map(vector=>({kind:"outstanding",input:vector.input})))).toEqual(fixture.outstanding.map(vector=>vector.expected));
 expect(python(fixture.decisions.map(vector=>({kind:"decision",input:vector.input})))).toEqual(fixture.decisions.map(vector=>vector.expected));
});

test("seeded random ledgers, histories and images give the same decisions, estimates and holds in TypeScript and in the Python oracle, and a fitting verdict never exceeds the free space",()=>{
 let seed=20261029;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%limit;};
 const decisions:HeadroomInputV1[]=[],estimates:{volumeBytes:number;classes:string[];prior:{bytes:number;rampMilliseconds:number};history:HeadroomHistoryV1}[]=[],holds:{row:HeadroomRowV1;nowMs:number}[]=[];
 for(let index=0;index<400;index++){
  const rows:HeadroomRowV1[]=Array.from({length:next(7)},(_,at)=>{const waiting=next(3)===0,reserved=next(40)*GIB/4+next(1000),ramp=30000+next(1700000),admitted=1_000_000-next(2_000_000);return{id:"r"+at,state:waiting?"waiting":"running",reservedBytes:reserved,rampMilliseconds:ramp,arrivedMs:next(10)*500,admittedMs:waiting?null:Math.max(0,admitted)};});
  decisions.push({freeBytes:next(48*4)*GIB/4+next(5),volumeBytes:[volume,16*GIB,160*GIB,1000][next(4)]!,nowMs:1_000_000,request:{id:"q"+next(3),reservedBytes:next(30)*GIB/4,arrivedMs:next(10)*500},rows,reclaimed:next(2)===1});
  for(const row of rows)holds.push({row,nowMs:next(3_000_000)});
  const sample=()=>({bytes:next(30)*GIB/4+next(1000),wallMs:next(2_000_000),atMs:next(1000)}),classes:Record<string,{bytes:number;wallMs:number;atMs:number}[]>={};
  for(const name of ["a#cold","b#cold","c#cold"])if(next(3))classes[name]=Array.from({length:next(40)},sample);
  estimates.push({volumeBytes:[volume,16*GIB,1000][next(3)]!,classes:["a#cold","b#cold","c#cold"],prior:{bytes:next(40)*GIB/4,rampMilliseconds:1+next(3_000_000)},history:{version:1,classes}});
 }
 const expectedDecisions=python(decisions.map(input=>({kind:"decision",input})));
 decisions.forEach((input,at)=>{const decision=decideHeadroomV1(input);expect(decision as unknown,JSON.stringify(input).slice(0,200)).toEqual(expectedDecisions[at]);if(decision.reason==="fits")expect(input.request.reservedBytes+decision.floorBytes+decision.heldBytes+decision.aheadBytes).toBeLessThanOrEqual(input.freeBytes);});
 const expectedEstimates=python(estimates.map(input=>({kind:"estimate",input})));
 estimates.forEach((input,at)=>expect(headroomEstimateV1(input.history,input.classes,input.prior,input.volumeBytes) as unknown,JSON.stringify(input).slice(0,200)).toEqual(expectedEstimates[at]));
 const expectedHolds=python(holds.map(input=>({kind:"outstanding",input})));
 holds.forEach((input,at)=>{const held=headroomOutstandingV1(input.row,input.nowMs);expect(held).toBe(expectedHolds[at] as number);expect(held).toBeLessThanOrEqual(input.row.reservedBytes);});
});

test("a command is admitted at once when the image has room, holds a record while it runs, and learns what it wrote so that the next command of its class reserves that",async()=>{
 const root=scratch();
 try{
  const reports:string[]=[],free=20*GIB,measure=()=>({volumeBytes:volume,freeBytes:free}),base={root,capacityBytes:volume,classes:["cargo/check","cargo/check/host","cargo/check/host/abc"],temperature:"cold" as const,label:"abc",language:"en" as const,report:(line:string)=>{reports.push(line);},measure,sleep:noSleep};
  const first=await admitImageHeadroomV1(base);
  expect(first.reservedBytes).toBe(policy.prior.cold.bytes);expect(reports).toEqual([]);
  const ledger=readHeadroomLedgerV1(root);expect(ledger.map(row=>[row.id,row.state,row.reservedBytes])).toEqual([[first.id,"running",policy.prior.cold.bytes]]);
  await first.release(()=>2*GIB);expect(readHeadroomLedgerV1(root)).toEqual([]);
  const second=await admitImageHeadroomV1(base);await second.release(()=>2*GIB);
  const third=await admitImageHeadroomV1(base);
  const learned=headroomEstimateV1(readHeadroomHistoryV1(join(root,layout.headroom)),base.classes.map(name=>name+"#cold"),policy.prior.cold,volume);
  expect(learned.samples).toBe(2);expect(third.reservedBytes).toBe(Math.floor(2*GIB*(10000+policy.estimate.marginBasisPoints)/10000));expect(third.reservedBytes).toBe(learned.reservedBytes);
  await third.release();
  const warm=await admitImageHeadroomV1({...base,temperature:"warm"});expect(warm.reservedBytes).toBe(policy.prior.warm.bytes);await warm.release();
  const history=readHeadroomHistoryV1(join(root,layout.headroom));expect(Object.keys(history.classes).sort()).toEqual(base.classes.map(name=>name+"#cold").sort());expect(history.classes["cargo/check#cold"]!.map(row=>row.bytes)).toEqual([2*GIB,2*GIB]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("whole-image growth uses occupied bytes only under uninterrupted admission",async()=>{
 using sql=new Database(":memory:");
 const oracle=sql.query("select max(?1, case when ?2 then 0 else coalesce(?4-?3,0) end, 0) bytes, ?5-?6 hostDelta");
 for(const row of writerCases.cases){
  const root=scratch();
  const options={root,capacityBytes:volume,temperature:"warm" as const,classes:["component/test"],label:"test",language:"en" as const,report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:40*GIB}),sleep:noSleep};
  try{
   const lease=await admitImageHeadroomV1({...options,id:"outer"});
   if(row.nested){
    const nested=await admitImageHeadroomV1({...options,id:"inner"});await nested.release();
   }
   const stillAlone=readHeadroomLedgerV1(root).every(record=>record.id===lease.id);
   expect(lease.imageWriteUncontended()).toBe(!row.nested);
   await lease.release(()=>commandWriteBytesV1(row.lane*GIB,row.before===null?null:row.before*GIB,row.after*GIB,lease.imageWriteUncontended()));
   expect(stillAlone).toBe(true);
   const actual=readHeadroomHistoryV1(join(root,layout.headroom)).classes["component/test#warm"]?.[0]?.bytes;
   expect(oracle.get(row.lane,+row.nested,row.before,row.after,row.hostBefore,row.hostAfter)).toEqual({bytes:row.expected,hostDelta:6});
   expect(actual,row.name).toBe(row.expected*GIB);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a component build reserves its own larger prior, bounded by the share of the image, while a cargo command keeps the general one",async()=>{
 const root=scratch();
 try{
  const base={root,capacityBytes:volume,temperature:"cold" as const,label:"c",language:"en" as const,report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:40*GIB}),sleep:noSleep};
  const component=await admitImageHeadroomV1({...base,classes:["component","component/abc"]});
  const prior=(policy.classPriors as readonly {prefix:string;cold:{bytes:number}}[]).find(row=>row.prefix==="component")!.cold.bytes;expect(prior,"the component prior follows the learned wasm check history (p90 5.2 GiB), not the old 8 GiB guess").toBeLessThan(6*1024**3);expect(component.reservedBytes).toBe(Math.min(prior,Math.floor(volume*policy.maximumShareBasisPoints/10000)));await component.release();
  const cargo=await admitImageHeadroomV1({...base,classes:["cargo/check"]});expect(cargo.reservedBytes).toBe(policy.prior.cold.bytes);await cargo.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a command that does not fit waits for the running one, is told so in both languages, and starts the moment the reservation ends",async()=>{
 const root=scratch();
 try{
  const prior=policy.prior.cold.bytes,floor=headroomFloorBytesV1(volume),free=floor+prior+prior/2;const reports:string[]=[],measure=()=>({volumeBytes:volume,freeBytes:free}),reclaims:number[]=[];
  const base={root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold" as const,language:"en" as const,report:(line:string)=>{reports.push(line);},measure,sleep:noSleep,reclaim:async(demand:number)=>{reclaims.push(demand);return true;}};
  const running=await admitImageHeadroomV1({...base,label:"first",reclaim:async()=>false});
  expect(running.reservedBytes).toBe(prior);
  let admitted=false;const waiter=admitImageHeadroomV1({...base,label:"second"}).then(lease=>{admitted=true;return lease;});
  await Bun.sleep(80);expect(admitted).toBe(false);
  const rows=readHeadroomLedgerV1(root);expect(rows.map(row=>row.state).sort()).toEqual(["running","waiting"]);
  expect(reports[0]).toContain("waiting 0s for compiler image headroom");expect(reports[0]).toContain((prior/GIB).toFixed(1)+" GiB");expect(headroomTextV1("waiting",{seconds:1,need:1,free:1,held:1,running:1,ahead:1,floor:1},"de")).toContain("warte seit 1s");
  expect(reclaims.length).toBeGreaterThan(0);expect(reclaims[0]!).toBeLessThanOrEqual(prior/2);expect(reclaims[0]!).toBeGreaterThan(prior/2-8*1024*1024);
  await running.release();
  const lease=await waiter;expect(admitted).toBe(true);expect(reports.some(line=>line.includes("admitted after"))).toBe(true);
  expect(readHeadroomLedgerV1(root).map(row=>row.state)).toEqual(["running"]);await lease.release();expect(readdirSync(join(root,layout.headroom)).filter(name=>name.endsWith(".json"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("waiting commands are served in arrival order and a cancellation withdraws a waiting command without touching the others",async()=>{
 const root=scratch();
 try{
  const prior=policy.prior.cold.bytes,free=headroomFloorBytesV1(volume)+prior*3/2,measure=()=>({volumeBytes:volume,freeBytes:free}),reports:string[]=[];
  let clock=1_000_000;const now=()=>clock++;
  const base={root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold" as const,language:"en" as const,report:(line:string)=>{reports.push(line);},measure,sleep:noSleep,reclaim:async()=>false,now};
  const holder=await admitImageHeadroomV1({...base,label:"holder",id:"holder"});
  const order:string[]=[];
  const first=admitImageHeadroomV1({...base,label:"b",id:"bb"}).then(lease=>{order.push("bb");return lease;});await Bun.sleep(30);
  const controller=new AbortController(),second=admitImageHeadroomV1({...base,label:"c",id:"cc",signal:controller.signal}).then(lease=>{order.push("cc");return lease;},error=>{order.push("cancelled");throw error;});await Bun.sleep(30);
  const third=admitImageHeadroomV1({...base,label:"d",id:"dd"}).then(lease=>{order.push("dd");return lease;});await Bun.sleep(30);
  expect(readHeadroomLedgerV1(root).filter(row=>row.state==="waiting").map(row=>row.id).sort()).toEqual(["bb","cc","dd"]);
  controller.abort(new Error("cancelled by the caller"));await expect(second).rejects.toThrow("cancelled by the caller");
  expect(existsSync(join(root,layout.headroom,"cc.json"))).toBe(false);expect(readHeadroomLedgerV1(root).filter(row=>row.state==="waiting").map(row=>row.id).sort()).toEqual(["bb","dd"]);
  await holder.release();const firstLease=await first;expect(order).toEqual(["cancelled","bb"]);
  await firstLease.release();const thirdLease=await third;expect(order).toEqual(["cancelled","bb","dd"]);await thirdLease.release();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the only command left goes on after one completed cleanup found nothing more, and says so",async()=>{
 const root=scratch();
 try{
  const reports:string[]=[],demands:number[]=[];
  const lease=await admitImageHeadroomV1({root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold",label:"alone",language:"de",report:line=>{reports.push(line);},measure:()=>({volumeBytes:volume,freeBytes:1*GIB}),sleep:noSleep,reclaim:async(demand)=>{demands.push(demand);return true;}});
  expect(demands).toEqual([policy.prior.cold.bytes+headroomFloorBytesV1(volume)-1*GIB]);expect(reports.some(line=>line.includes("kein anderer Befehl läuft"))).toBe(true);await lease.release();
  const refused=admitImageHeadroomV1({root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold",label:"blocked",language:"en",report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:1*GIB}),sleep:noSleep,reclaim:async()=>false,signal:AbortSignal.timeout(150)});
  expect(await refused.then(()=>"admitted",()=>"refused")).toBe("refused");expect(readHeadroomLedgerV1(root)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a silent waiter, a record of a dead process and an unmeasurable image never hold anyone back",async()=>{
 const root=scratch(),directory=join(root,layout.headroom);mkdirSync(directory,{recursive:true});
 try{
  const record=(id:string,pid:number)=>JSON.stringify({version:1,pid,startMs:pid===process.pid?ownProcessIdentityV1().startMs:Date.now(),label:id,id,state:id==="silent"?"waiting":"running",reservedBytes:40*GIB,rampMilliseconds:1800000,arrivedMs:1,admittedMs:Date.now()});
  writeFileSync(join(directory,"silent.json"),record("silent",process.pid));const old=new Date(Date.now()-policy.staleMilliseconds-5000);utimesSync(join(directory,"silent.json"),old,old);
  const dead=Bun.spawnSync(["true"]).pid;writeFileSync(join(directory,"dead.json"),record("dead",dead));
  writeFileSync(join(directory,"broken.json"),"{");writeFileSync(join(directory,"live.json"),record("live",process.pid));
  expect(readHeadroomLedgerV1(root).map(row=>row.id)).toEqual(["live"]);
  const ancient=new Date(Date.now()-policy.abandonedMilliseconds-5000);utimesSync(join(directory,"silent.json"),ancient,ancient);readHeadroomLedgerV1(root);expect(existsSync(join(directory,"silent.json"))).toBe(false);
  rmSync(join(directory,"live.json"));
  const lease=await admitImageHeadroomV1({root,capacityBytes:volume,classes:["x"],temperature:"cold",label:"x",language:"en",report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:volume,unmeasured:true}),sleep:noSleep});
  expect(lease.id).toBe("-");expect(lease.reservedBytes).toBe(0);await lease.release(()=>1);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("history keeps the newest samples per class, drops the least recently measured classes beyond the maximum, and a damaged file is an empty history",()=>{
 const root=scratch(),directory=join(root,layout.headroom);mkdirSync(directory,{recursive:true});
 try{
  expect(readHeadroomHistoryV1(directory).classes).toEqual({});
  writeFileSync(join(directory,policy.historyFile),"nonsense");expect(readHeadroomHistoryV1(directory).classes).toEqual({});
  writeFileSync(join(directory,policy.historyFile),JSON.stringify({version:1,classes:{good:[{bytes:1,wallMs:2,atMs:3},{bytes:"x"},null],bad:"no"}}));expect(readHeadroomHistoryV1(directory).classes).toEqual({good:[{bytes:1,wallMs:2,atMs:3}]});
  let history:HeadroomHistoryV1={version:1,classes:{}};
  for(let index=0;index<policy.estimate.maximumSamples+5;index++)history=recordHeadroomSampleV1(history,["a","b"],{bytes:index,wallMs:index,atMs:index});
  expect(history.classes.a!.length).toBe(policy.estimate.maximumSamples);expect(history.classes.a![0]!.bytes).toBe(5);expect(history.classes.b!.at(-1)!.bytes).toBe(policy.estimate.maximumSamples+4);
  const names=Array.from({length:policy.estimate.maximumClasses+3},(_,index)=>"class"+String(index).padStart(4,"0"));let wide:HeadroomHistoryV1={version:1,classes:{}};
  names.forEach((name,index)=>{wide=recordHeadroomSampleV1(wide,[name],{bytes:1,wallMs:1,atMs:100+index});});
  expect(Object.keys(wide.classes).length).toBe(policy.estimate.maximumClasses);expect(wide.classes[names[0]!]).toBeUndefined();expect(wide.classes[names.at(-1)!]).toBeDefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a running command frees on demand within the monitor interval once the image falls below the floor, and stops watching when it ends",async()=>{
 const root=scratch();
 try{
  let free=20*GIB;const demands:number[]=[];
  const lease=await admitImageHeadroomV1({root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold",label:"monitored",language:"en",report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:free}),sleep:noSleep,reclaim:async(demand)=>{demands.push(demand);return true;}});
  await Bun.sleep(policy.monitorMilliseconds+400);expect(demands).toEqual([]);
  free=1*GIB;await Bun.sleep(policy.monitorMilliseconds+400);expect(demands.length).toBeGreaterThan(0);expect(demands[0]).toBe(2*headroomFloorBytesV1(volume)-1*GIB);
  await lease.release();const seen=demands.length;await Bun.sleep(policy.monitorMilliseconds+400);expect(demands.length).toBe(seen);
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);

test("a demand frees the oldest idle lanes beyond the water marks and never a live lane",()=>{
 const lane=(id:string,bytes:number,lastUsedMs:number,live=false)=>({id,bytes,incrementalBytes:0,lastUsedMs,live}),relaxed={laneIdleMilliseconds:10**9,laneShare:1,incrementalShare:1};
 const input:GcInputV1={capacityBytes:100,volumeBytes:100,freeBytes:60,nowMs:1_000_000,lanes:[lane("p1",10,100_000),lane("p2",10,200_000),lane("p3",10,300_000),lane("live",30,50_000,true),lane("p4",10,900_000)]};
 expect(planGcV1(input,relaxed)).toEqual({removeLanes:[],removeIncremental:[]});
 expect(planGcV1({...input,demandBytes:25},relaxed)).toEqual({removeLanes:["p1","p2","p3"],removeIncremental:[]});
 expect(planGcV1({...input,demandBytes:70},relaxed).removeLanes).toEqual(["p1","p2","p3","p4"]);
 expect(planGcV1({...input,demandBytes:10**6},relaxed).removeLanes).not.toContain("live");
});

test("a live independent writer remains a blocker past its ramp while file bytes keep growing",async()=>{
 const root=scratch(),volumeBytes=96*GIB,clock=1_000_000,stop=join(root,"stop"),writes=join(root,"writes");
 const entry=pathToFileURL(join(import.meta.dir,"../🟦️.ts")).href;
 const worker=Bun.spawn([process.execPath,"-e",`
   import {appendFileSync,existsSync} from "node:fs";
   import {admitImageHeadroomV1} from ${JSON.stringify(entry)};
   const {root,stop,writes,volume,clock}=${JSON.stringify({root,stop,writes,volume:volumeBytes,clock})};
   const now=()=>clock;
   const writer=await admitImageHeadroomV1({root,capacityBytes:volume,classes:["component"],temperature:"cold",label:"writer",language:"en",id:"writer",report:()=>{},now,measure:()=>({volumeBytes:volume,freeBytes:volume})});
   try{
     const until=Date.now()+8000;
     while(!existsSync(stop)&&Date.now()<until){appendFileSync(writes,"w");await Bun.sleep(4);}
   }finally{await writer.release();}
 `],{stderr:"pipe"});
 const stopWaiting=new AbortController();
 let attempt:Promise<Awaited<ReturnType<typeof admitImageHeadroomV1>>>|undefined;
 try{
  const until=Date.now()+3000;
  while(!existsSync(writes)&&worker.exitCode===null&&Date.now()<until)await Bun.sleep(4);
  expect(existsSync(writes),await (worker.exitCode===null?Promise.resolve(""):new Response(worker.stderr).text())).toBe(true);
  const before=statSync(writes).size,reports:string[]=[],writerRecord=join(root,layout.headroom,"writer.json");
  const beforeHeartbeat=statSync(writerRecord).mtimeMs;
  let admitted=false;
  attempt=admitImageHeadroomV1({
   root,capacityBytes:volumeBytes,classes:["component"],temperature:"cold",label:"request",language:"en",id:"request",
   now:()=>clock+10_000_000,measure:()=>({volumeBytes,freeBytes:Math.floor(6.2*GIB)}),sleep:noSleep,reclaim:async()=>true,
   signal:stopWaiting.signal,report:line=>reports.push(line),
  }).then(lease=>{admitted=true;return lease;});
  void attempt.catch(()=>undefined);
  const heartbeatDeadline=Date.now()+policy.heartbeatMilliseconds+1000;
  while(statSync(writerRecord).mtimeMs<=beforeHeartbeat&&Date.now()<heartbeatDeadline)await Bun.sleep(10);
  expect(statSync(writes).size).toBeGreaterThan(before);
  expect(statSync(writerRecord).mtimeMs).toBeGreaterThan(beforeHeartbeat);
  expect(readHeadroomLedgerV1(root).map(row=>[row.id,row.state]).sort()).toEqual([["request","waiting"],["writer","running"]]);
  expect(admitted).toBe(false);
  writeFileSync(stop,"");
  expect(await worker.exited).toBe(0);
  const lease=await attempt;
  expect(reports.at(-1)).toBe(headroomTextV1("alone",{free:"6.2",need:(lease.reservedBytes/GIB).toFixed(1)}, "en"));
  await lease.release();
 }finally{
  stopWaiting.abort();
  writeFileSync(stop,"");
  if(attempt)await attempt.then(lease=>lease.release(),()=>undefined);
  await worker.exited;
  rmSync(root,{recursive:true,force:true});
 }
 },12000);

test("an idle parent holding a live reservation blocks an underfunded nested request until release",async()=>{
 const root=scratch(),controller=new AbortController();
 let clock=1_000_000,free=volume;
 const base={
  root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold" as const,language:"en" as const,
  report:()=>{},now:()=>clock,measure:()=>({volumeBytes:volume,freeBytes:free}),sleep:noSleep,reclaim:async()=>true,
 };
 const parent=await admitImageHeadroomV1({...base,id:"parent",label:"parent"});
 clock+=10_000_000;
 free=GIB;
 const child=admitImageHeadroomV1({...base,id:"child",label:"child",signal:controller.signal});
 void child.catch(()=>undefined);
 try{
  await Bun.sleep(30);
  expect(readHeadroomLedgerV1(root).map(row=>[row.id,row.state]).sort()).toEqual([["child","waiting"],["parent","running"]]);
  await parent.release();
  await (await child).release();
  expect(readHeadroomLedgerV1(root)).toEqual([]);
 }finally{
  controller.abort();
  await parent.release();
  await child.then(lease=>lease.release(),()=>undefined);
  rmSync(root,{recursive:true,force:true});
 }
});

test("a release learns under the temperature of the lane the command actually ran in",async()=>{
 const root=scratch();
 try{
  const base={root,capacityBytes:volume,classes:["cargo/check"],temperature:"warm" as const,label:"abc",language:"en" as const,report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:20*GIB}),sleep:noSleep},lease=await admitImageHeadroomV1(base);
  await lease.release(()=>GIB,"cold");
  expect(Object.keys(readHeadroomHistoryV1(join(root,"h")).classes)).toEqual(["cargo/check#cold"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a command that waits in the queue is a declared wait for the whole wait, cleanup included, so the watchdog never reaps it and its deadline does not run",async()=>{
 const root=scratch();
 try{
  const seen:{waits:number;admission:boolean}[]=[],started=admissionWaitedMillisecondsV1();
  expect(activeScriptProcessWaitsV1()).toBe(0);
  const lease=await admitImageHeadroomV1({root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold",label:"queued",language:"en",report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:GIB}),sleep:noSleep,reclaim:async()=>{await new Promise(done=>setTimeout(done,20));seen.push({waits:activeScriptProcessWaitsV1(),admission:admissionWaitedMillisecondsV1()>started});return true;}});
  expect(seen.length).toBeGreaterThan(0);for(const row of seen){expect(row.waits).toBeGreaterThan(0);expect(row.admission).toBe(true);}
  expect(activeScriptProcessWaitsV1()).toBe(0);const settled=admissionWaitedMillisecondsV1();await new Promise(done=>setTimeout(done,10));expect(admissionWaitedMillisecondsV1()).toBe(settled);
  await lease.release();
  const refused=admitImageHeadroomV1({root,capacityBytes:volume,classes:["cargo/check"],temperature:"cold",label:"blocked",language:"en",report:()=>{},measure:()=>({volumeBytes:volume,freeBytes:GIB}),sleep:noSleep,reclaim:async()=>false,signal:AbortSignal.timeout(100)});
  await expect(refused).rejects.toBeDefined();expect(activeScriptProcessWaitsV1()).toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the gate sees the space an image can really take: a stale volume figure is raised to the container free bytes capped by the host, probed once per window, never above the volume",()=>{
 const root=scratch(),directory=join(root,"b","r"),mount=join(directory,"m"),inside=join(mount,"u");
 try{
  mkdirSync(inside,{recursive:true});writeFileSync(join(directory,nativeImageBackingFilenameV1()),"");
  expect(headroomImageMountV1(inside)).toEqual({mount,directory});expect(headroomImageMountV1(root)).toBeUndefined();
  let clock=0,stale=22.6*GIB,probes=0;const asked:string[]=[],measure=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:stale}),{now:()=>clock,container:path=>{probes++;asked.push(path);return 60*GIB;},host:path=>{asked.push(path);return 50*GIB;}});
  expect(measure(inside,96*GIB).freeBytes).toBe(50*GIB);expect(asked).toEqual([mount,directory]);
  stale=20*GIB;clock=1000;expect(measure(inside,96*GIB).freeBytes).toBe(47.4*GIB);expect(probes).toBe(1);
  clock=10*60*1000;stale=58*GIB;expect(measure(inside,96*GIB).freeBytes).toBe(58*GIB);expect(probes).toBe(2);
  const huge=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:1*GIB}),{now:()=>0,container:()=>200*GIB,host:()=>undefined});expect(huge(inside,96*GIB).freeBytes).toBe(96*GIB);
  const honest=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:30*GIB}),{now:()=>0,container:()=>30.1*GIB,host:()=>50*GIB});expect(honest(inside,96*GIB).freeBytes).toBe(30*GIB);
  const loose=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:5*GIB}),{now:()=>0,container:()=>{throw Error("no image");},host:()=>1});expect(()=>loose(root,96*GIB)).not.toThrow();expect(loose(root,96*GIB).freeBytes).toBe(5*GIB);
  const blind=createEffectiveMeasureV1(()=>({volumeBytes:96*GIB,freeBytes:96*GIB,unmeasured:true}),{container:()=>1});expect(blind(inside,96*GIB).unmeasured).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("waiting headroom polls for admission while pacing full collections from their completion", async () => {
 const sql = new Database(":memory:");
 try {
  for (const row of reclaimCases) {
   const root = scratch(), starts: number[] = [];
   let elapsed = 0, freed = 0;
   const low = headroomFloorBytesV1(volume) + policy.prior.cold.bytes;
   const base = {root, capacityBytes:volume, classes:["cargo/check"], temperature:"cold" as const, language:"en" as const, report:()=>{}, now:()=>1_000_000 + elapsed};
   const holder = await admitImageHeadroomV1({...base, label:"holder", measure:()=>({volumeBytes:volume,freeBytes:volume})});
   try {
    const waiter = await admitImageHeadroomV1({...base, label:"waiter",
     measure:()=>({volumeBytes:volume, freeBytes:elapsed >= row.releaseMs ? volume : low + freed}),
     sleep:async()=>{elapsed += 1000;},
     reclaim:async()=>{starts.push(elapsed); elapsed += 3000; freed += row.gainBytes; return true;}
    });
    try {
     const oracle = sql.query<{start:number},[number,number]>(`WITH RECURSIVE scans(start) AS (
      VALUES(0) UNION ALL SELECT start+3000+?1 FROM scans WHERE start+3000+?1 < ?2
     ) SELECT start FROM scans`).all(row.gainBytes ? policy.reclaimIntervalMilliseconds : UNIT_CACHE_POLICY_V1.gc.watchPollMilliseconds, row.releaseMs);
     expect(oracle.map(entry=>entry.start), row.name).toEqual(row.starts);
     expect(starts, row.name).toEqual(row.starts);
     expect(elapsed, row.name).toBe(row.releaseMs);
    } finally {await waiter.release();}
   } finally {await holder.release(); rmSync(root,{recursive:true,force:true});}
  }
 } finally {sql.close();}
});

test("full-volume admission retries registration and the exact claim opening before it runs",async()=>{
 for(const row of fullVolumeCases){
  const root=scratch(),arrivedMs=1000;let at=arrivedMs,free=0,faulted=false,reclaims=0;
  try{
   const lock=join(root,layout.locks,policy.claim+".lock"),records:string[]=[],custody:boolean[]=[],reports:string[]=[];
   const fault=(path:string,syscall:string)=>Object.assign(new Error("full image"),{code:"ENOSPC",syscall,path});
   const result=await admitImageHeadroomV1({root,id:"waiter",capacityBytes:volume,classes:["cargo/check"],temperature:"warm",label:"volume",language:"en",report:line=>reports.push(line),
    now:()=>at,measure:()=>({volumeBytes:volume,freeBytes:free}),sleep:async ms=>{at+=ms;},
    reclaim:async()=>{reclaims++;at+=20;free=20*GIB;return true;},
    claim:(directory:string,name:string)=>{if(row.failure==="claim"&&!faulted){faulted=true;throw fault(lock,"open");}return tryClaimWithBallastV1(directory,name);},
    writeRecord:(path:string,text:string)=>{const state=JSON.parse(text);if(row.failure==="registration"&&state.state==="waiting"&&!faulted){faulted=true;throw fault(path,"open");}if(state.state==="running")custody.push(python([{kind:"exclusiveFileClaim",input:lock}])[0]===true);records.push(state.state);expect(state.arrivedMs).toBe(arrivedMs);writeFileSync(path,text);}
   });
   expect({id:result.id,records,custody,reclaims,reported:reports.some(line=>line.includes("compiler image"))}).toEqual(row.expected);
   await result.release();expect(readHeadroomLedgerV1(root)).toEqual([]);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("full-volume admission propagates callback failures and bounds repeated claim deferrals",async()=>{
 const root=scratch(),lock=join(root,layout.locks,policy.claim+".lock");let calls=0,at=0;
 const fault=(path:string,syscall:string)=>Object.assign(new Error("full image"),{code:"ENOSPC",syscall,path});
 const options={root,id:"waiter",capacityBytes:volume,classes:["cargo/check"],temperature:"warm" as const,label:"volume",language:"en" as const,report:()=>{},
  now:()=>at,measure:()=>({volumeBytes:volume,freeBytes:20*GIB}),sleep:async(ms:number)=>{at+=ms;},reclaim:async()=>false};
 try{
  const full=fault(lock,"open");
  await expect(admitImageHeadroomV1({...options,claim:()=>{calls++;throw full;}})).rejects.toBe(full);
  expect(calls).toBe(policy.claimAttempts);expect(readHeadroomLedgerV1(root)).toEqual([]);
  calls=0;const registration=fault(join(root,layout.headroom,"waiter.json"),"open");
  await expect(admitImageHeadroomV1({...options,writeRecord:()=>{calls++;throw registration;}})).rejects.toBe(registration);
  expect(calls).toBeGreaterThanOrEqual(policy.claimAttempts);expect(calls).toBeLessThanOrEqual(policy.claimAttempts+1);
  expect(readHeadroomLedgerV1(root)).toEqual([]);
  const foreign=fault(lock+"-other","open");
  await expect(admitImageHeadroomV1({...options,claim:()=>{throw foreign;}})).rejects.toBe(foreign);
  const callback=fault(lock,"open");
  await expect(admitImageHeadroomV1({...options,writeRecord:(path:string,text:string)=>{if(JSON.parse(text).state==="running")throw callback;writeFileSync(path,text);}})).rejects.toBe(callback);
  expect(readHeadroomLedgerV1(root)).toEqual([]);
  const controller=new AbortController(),cancelled=new Error("cancelled");
  await expect(admitImageHeadroomV1({...options,signal:controller.signal,claim:()=>{throw full;},sleep:async()=>{controller.abort(cancelled);}})).rejects.toBe(cancelled);
  expect(readHeadroomLedgerV1(root)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

/** 🕰️ A live image writer keeps its admission even when its heartbeat stalls. */
test("live running headroom survives heartbeat aging",()=>{
 const rows=JSON.parse(require("node:fs").readFileSync(new URL("./🧫️fixtures/🕰️row-age.json",import.meta.url),"utf8")),schema=JSON.parse(require("node:fs").readFileSync(new URL("./🧫️fixtures/🕰️row-age.schema.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 using db=new Database(":memory:");const deadPid=Bun.spawnSync([process.execPath,"-e",""]).pid,oracle=db.query("select (?1 and ?2 and (?3 = 1 or ?4 <= ?5)) as visible, (not (?1 and ?2 and ?3 = 1) and (?4 > ?6 or (?4 > ?5 and not ?2))) as removed");
 for(const row of rows){
  const root=scratch(),directory=join(root,layout.headroom),path=join(directory,"owner.json"),now=Date.now(),identity=ownProcessIdentityV1();mkdirSync(directory,{recursive:true});
  try{
   writeFileSync(path,JSON.stringify({version:1,pid:row.live?identity.pid:deadPid,startMs:identity.startMs,label:row.id,id:row.id,state:row.state,reservedBytes:row.valid?1000:"invalid",rampMilliseconds:60000,arrivedMs:now-row.age,admittedMs:row.state==="running"?now-row.age:null}));const old=new Date(now-row.age);utimesSync(path,old,old);
   const expected=oracle.get(+row.valid,+row.live,+(row.state==="running"),row.age,policy.staleMilliseconds,policy.abandonedMilliseconds) as {visible:number;removed:number};
   expect(!!expected.visible,row.id).toBe(row.visible);expect(!!expected.removed,row.id).toBe(row.removed);
   const actual=readHeadroomLedgerV1(root,now);expect(actual.some(value=>value.id===row.id),row.id).toBe(row.visible);expect(!existsSync(path),row.id).toBe(row.removed);
   if(row.live&&row.valid&&row.state==="running"&&row.age>policy.staleMilliseconds){const decision=decideHeadroomV1({freeBytes:2*GIB,volumeBytes:volume,nowMs:now,request:{id:"other",reservedBytes:4*GIB,arrivedMs:now},rows:actual,reclaimed:true});expect(decision.running,row.id).toBe(1);expect(decision.verdict,row.id).toBe("wait");}
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("the bytes a command can write are the image's own free space, capped by the host only for the growth of a sparse file",()=>{
 expect(ajv.validate({$ref:"headroom.json#/definitions/WritableCases"},writableCases),JSON.stringify(ajv.errors)).toBe(true);
 const oracle=python(writableCases.map(row=>({kind:"writable",input:row.input})));
 writableCases.forEach((row,at)=>{expect(headroomWritableBytesV1(row.input),row.name).toBe(row.expected);expect(oracle[at],row.name).toBe(row.expected);});
});

test("a fixed, preallocated image is measured by its own free space whatever the host has left, a sparse one by the host for its growth",()=>{
 const root=scratch(),image=join(root,"r"),inside=join(image,"m","u");mkdirSync(inside,{recursive:true});writeFileSync(join(image,nativeImageBackingFilenameV1()),"");
 try{
  const base=()=>({volumeBytes:71*GIB,freeBytes:37*GIB}),host=(free:number)=>({host:()=>free});
  expect(headroomImageMountV1(inside),"the fixture is a mounted image").toBeDefined();
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>71*GIB})(inside,71*GIB).freeBytes,"fixed").toBe(37*GIB);
  expect(createHonestMeasureV1(base,{...host(23*GIB),allocated:()=>48*GIB})(inside,71*GIB).freeBytes,"sparse with spare blocks").toBe(37*GIB);
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>34*GIB})(inside,71*GIB).freeBytes,"sparse, 10 GiB of host for the growth").toBe(10*GIB);
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>undefined})(inside,71*GIB).freeBytes,"unknown allocation").toBe(10*GIB);
  expect(createHonestMeasureV1(base,{...host(10*GIB),allocated:()=>71*GIB})(root,71*GIB).freeBytes,"not an image").toBe(37*GIB);
  expect(createHonestMeasureV1(()=>({volumeBytes:71*GIB,freeBytes:71*GIB,unmeasured:true}),host(0))(inside,71*GIB).unmeasured).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a command learns the image growth only while no unmeasured writer can have filled the image",()=>{
 expect(ajv.validate({$ref:"headroom.json#/definitions/SampleCases"},sampleCases),JSON.stringify(ajv.errors)).toBe(true);
 const oracle=python(sampleCases.map(row=>({kind:"sample",input:row.input})));
 sampleCases.forEach((row,at)=>{expect(headroomSampleBytesV1(row.input),row.name).toBe(row.expected);expect(oracle[at],row.name).toBe(row.expected);expect(commandWriteBytesV1(row.input.laneGrownBytes,row.input.usedBeforeBytes,row.input.usedAfterBytes,row.input.exclusive,row.input.wallMs),row.name).toBe(row.expected);});
});
