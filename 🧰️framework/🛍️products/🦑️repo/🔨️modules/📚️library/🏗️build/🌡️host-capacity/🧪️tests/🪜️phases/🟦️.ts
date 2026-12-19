import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import recovery from "./recovery.json";
import verification from "./verified-execution.json";
import {mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import buildPolicy from "../../../🔣️policy.json";
import {hostFloorMegabytesV1,readHostCapacityPolicyV1,readHostEstimateStoreV1,recordHostPhasesV1,sizeHostRequestV1,updateHostEstimateStoreV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import protocolSchema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json";
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {buildCapacityAskV1,buildRebuildSlotsV1,withBuildCapacityV1} from "../../🟦️.ts";
import {markBuildCapacityPhaseV1} from "../../🚏️marks/🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hq-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const strip=(args:readonly string[])=>args.filter(argument=>!argument.startsWith("--tool")&&!argument.startsWith("--workers"));
const learning=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0,heartbeatMilliseconds:20}});
const args=["run","@x/y:typecheck","--parallel=1"];

test("Phases close the loop: the graph build of some runs teaches the global rebuild class and never the class of the task, so the next request of that class reserves its execution while a run that never marks phases keeps the contaminated size",async()=>{
 const phased=fresh(),plain=fresh(),reservedPhased:number[]=[],reservedPlain:number[]=[],lines:string[]=[];
 const scenario=async(directory:string,marked:boolean,index:number,reserved:number[],level:{value:number})=>{
  const environment:Record<string,string|undefined>={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},rebuild=index%3===0;
  await withBuildCapacityV1(args,environment,async granted=>{
   reserved.push(granted.handle!.reservedMegabytes);
   const mark=async(phase:"plan"|"rebuild"|"execution")=>{if(marked){await markBuildCapacityPhaseV1(phase,environment);await sleep(50);}};
   await mark("plan");level.value=900;await sleep(70);
   if(rebuild){await mark("rebuild");level.value=6500;await sleep(110);await mark("plan");level.value=700;await sleep(70);}
   await mark("execution");level.value=1100;await sleep(110);
  },{directory,policy:learning,strip,plannedByService:false,write:line=>{if(marked)lines.push(line);},sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>level.value});
 };
 const levelA={value:400},levelB={value:400};
 for(let index=0;index<10;index++){levelA.value=400;levelB.value=400;await scenario(phased,true,index,reservedPhased,levelA);await scenario(plain,false,index,reservedPlain,levelB);}
 expect(reservedPhased[0],"the first request of an unknown class reserves its default").toBe(reservedPlain[0]);
 expect(reservedPlain.at(-1)!,"the whole-tree peak carries the graph build into the class of the task").toBeGreaterThan(reservedPhased.at(-1)!*2);
 expect(reservedPhased.at(-1)!,"a covered run needs about its execution peak").toBeLessThan(2600);expect(reservedPhased.at(-1)!).toBeGreaterThanOrEqual(learning.estimates.minimumMegabytes);
 const store=readHostEstimateStoreV1(phased);
 expect(Object.keys(store.classes).filter(key=>key.startsWith("phase:")).sort()).toEqual(["phase:assembly","phase:plan","phase:rebuild"]);
 expect(Object.keys(store.classes).filter(key=>key.startsWith("run")).every(key=>Math.max(...store.classes[key]!.samples.map(row=>row.ratioBasisPoints))<10000),"no sample of the task classes carries the 6500 MB build").toBe(true);
 expect(Math.max(...store.classes["phase:rebuild"]!.samples.map(row=>row.ratioBasisPoints))*1024/10000).toBeGreaterThan(6000);
 expect(lines.length>0).toBe(true);
},120000);

test("repo capacity status names the phase a grant is in, in English, in German and in the JSON snapshot",async()=>{
 const directory=fresh(),english:string[]=[],german:string[]=[],json:string[]=[],sample=async()=>({host:host(),swappedOutMegabytes:0}),context=(environment:NodeJS.ProcessEnv,write:(line:string)=>void)=>({environment,write,directory,policy:learning,sample});
 await withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{
  const file=join(directory,"grants",readdirSync(join(directory,"grants")).find(name=>name.endsWith(".json"))!);writeFileSync(file,JSON.stringify({...JSON.parse(readFileSync(file,"utf8")),phase:"rebuild"}));
  await runCapacityCommandV1(["status"],context({LANG:"en_US.UTF-8"},line=>english.push(line)));await runCapacityCommandV1(["status"],context({LANG:"de_DE.UTF-8"},line=>german.push(line)));await runCapacityCommandV1(["status","--json"],context({LANG:"en_US.UTF-8"},line=>json.push(line)));
 },{directory,policy:learning,strip,sample,pid:process.pid});
 expect(english).toContain("Memory guard: no warden is running on this machine");
 expect(german).toContain("Speicherwächter: auf diesem Rechner läuft kein Wächter");
 expect(english.some(line=>/pid \d+, since \d+s \[rebuild\]$/u.test(line))).toBe(true);
 expect(german.some(line=>/\[rebuild\]$/u.test(line))).toBe(true);
 expect(JSON.parse(json.join("\n")).grants[0].phase).toBe("rebuild");
});

test("The compute slots of a rebuild follow the learned rebuild size, a forced count is not touched by it, and a missing marks switch costs nothing",async()=>{
 const directory=fresh();
 expect(buildRebuildSlotsV1({},{directory,totalMegabytes:32768,policy:learning})).toBe(3);
 expect(buildRebuildSlotsV1({},{directory,totalMegabytes:16384,policy:learning})).toBe(1);
 expect(buildRebuildSlotsV1({},{directory,totalMegabytes:32768,policy:learning,now:()=>1})).toBe(Math.max(1,Math.min(learning.estimates.maximumRebuildSlots,Math.floor(Math.floor((32768-hostFloorMegabytesV1(learning,{totalMegabytes:32768}))*learning.estimates.rebuildShareBasisPoints/10000)/learning.estimates.rebuildPriorMegabytes))));
 expect(protocolSchema.definitions.Protocol.const.marksEnvironment,"the names the light marks module spells are the schema names").toBe("SEMIO_HOST_CAPACITY_PHASE_MARKS");expect(protocolSchema.definitions.Protocol.const.grantEnvironment).toBe("SEMIO_HOST_CAPACITY_GRANT");
 expect(await markBuildCapacityPhaseV1("plan",{SEMIO_HOST_CAPACITY_GRANT:"aaaaaaaa1",SEMIO_HOST_CAPACITY_PHASE_MARKS:"off",SEMIO_HOST_CAPACITY_DIRECTORY:directory})).toBe(false);
 expect(await markBuildCapacityPhaseV1("plan",{})).toBe(false);
 expect(await markBuildCapacityPhaseV1("plan",{SEMIO_HOST_CAPACITY_GRANT:"aaaaaaaa1",SEMIO_HOST_CAPACITY_DIRECTORY:directory})).toBe(false);
});

test("a client of the host service never reserves for a planner: planner phase classes learned earlier are ignored",async()=>{
 const directory=fresh();
 await updateHostEstimateStoreV1(directory,learning,store=>{let next=store;for(let index=0;index<8;index++)next=recordHostPhasesV1(learning,next,["run"],"run",1024,{jobs:1,peakMegabytes:9000,activeMilliseconds:1000,peakAtMilliseconds:100,endedAtMs:Date.now(),phases:[{phase:"plan",peakMegabytes:9000,startMilliseconds:0,activeMilliseconds:1000,peakAtMilliseconds:100},{phase:"execution",peakMegabytes:900,startMilliseconds:1000,activeMilliseconds:1000,peakAtMilliseconds:1100}],keepPeak:true});return next;});
 expect(readHostEstimateStoreV1(directory).classes["phase:plan"]).toBeDefined();
 const reserved:number[]=[];
 for(const planned of [false,true])await withBuildCapacityV1(args,{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},async granted=>{reserved.push(granted.handle!.reservedMegabytes);},{directory,policy:learning,strip,plannedByService:planned,sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>800});
 expect(reserved[0]!,"an invocation that plans itself inherits the learned plan floor").toBeGreaterThan(reserved[1]!);
});

test("verified task execution discards the old planner floor and still reserves measured execution memory",async()=>{
 const database=new Database(":memory:");
 const observed:number[]=[];
 try{
  for(const execution of verification.executionMegabytes){
   const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},now=Date.now();
   const oracle=database.query("select max(?1,?2) as selfPlanned, ?2 as verified").get(verification.planMegabytes,execution) as {selfPlanned:number;verified:number};
   const ask=buildCapacityAskV1(args,environment,learning)!;
   const baseline=sizeHostRequestV1(learning,{id:"fixture01",...ask})!;
   await updateHostEstimateStoreV1(directory,learning,store=>{
    for(let index=0;index<verification.observations;index++)store=recordHostPhasesV1(learning,store,ask.lineage,ask.operation,baseline.fixedMegabytes+baseline.perJobMegabytes,{jobs:1,peakMegabytes:oracle.selfPlanned,activeMilliseconds:2000,peakAtMilliseconds:100,endedAtMs:now,phases:[{phase:"plan",peakMegabytes:oracle.selfPlanned,startMilliseconds:0,activeMilliseconds:1000,peakAtMilliseconds:100},{phase:"execution",peakMegabytes:oracle.verified,startMilliseconds:1000,activeMilliseconds:1000,peakAtMilliseconds:1100}],keepPeak:true});
    return store;
   });
   const plannerHistory=readHostEstimateStoreV1(directory).classes["phase:plan"],ports={directory,policy:learning,strip,now:()=>now,sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>execution,write:()=>undefined};
   const capture=(verifiedTaskExecution:boolean)=>withBuildCapacityV1(args,environment,async granted=>{
    expect(granted.handle?.bypassed).toBe(false);
    expect(granted.handle?.jobs).toBe(1);
    return granted.handle!.reservedMegabytes;
   },{...ports,verifiedTaskExecution});
   const first=await capture(false) as number,second=await capture(true) as number;
   expect(first).toBeGreaterThan(second);
   expect(second).toBeGreaterThan(512);
   expect(readHostEstimateStoreV1(directory).classes["phase:plan"]).toEqual(plannerHistory);
   observed.push(second);
  }
 }finally{database.close();}
 expect(observed[1]!).toBeGreaterThan(observed[0]!);
});

test("a dry run that plans itself executes nothing: it reserves the fixed part only",async()=>{
 const directory=fresh(),reserved:number[]=[];
 for(const extra of [[],["--dry-run"]])await withBuildCapacityV1([...args,...extra],{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},async granted=>{reserved.push(granted.handle!.reservedMegabytes);await sleep(120);},{directory,policy:learning,strip,plannedByService:false,sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>600});
 expect(reserved[1]!).toBeLessThan(reserved[0]!);expect(reserved[1]!).toBeLessThanOrEqual(4096);
});

test("a dry run that the host service plans reserves nothing; the same dry run that plans itself does",async()=>{
 const directory=fresh(),dry=[...args,"--dry-run"],granted:(boolean)[]=[];
 for(const planned of [false,true])await withBuildCapacityV1(dry,{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},async capacity=>{granted.push(capacity.handle!==undefined);},{directory,policy:learning,strip,plannedByService:planned,sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>800});
 expect(granted).toEqual([true,false]);
});


test("authored native recovery keeps its execution grant without reserving for graph work",async()=>{
 const now=Date.now(),db=new Database(":memory:");
 try{
  const reference=db.query(`SELECT value->>'args' AS args FROM json_each(?) WHERE json_extract(value,'$.args[0]')='run' AND json_extract(value,'$.args[1]') IN ('repo-mcp:install','repo-mcp:build') AND json_array_length(value->'args')=3`).all(JSON.stringify(recovery));
  expect(reference).toEqual(recovery.filter(row=>row.graphless).map(row=>({args:JSON.stringify(row.args)})));
 }finally{db.close();}
 for(const row of recovery){
  const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory};
  await updateHostEstimateStoreV1(directory,learning,store=>{
   let next=store;
   for(let index=0;index<8;index++)next=recordHostPhasesV1(learning,next,["run"],"run",1024,{jobs:1,peakMegabytes:9000,activeMilliseconds:1000,peakAtMilliseconds:100,endedAtMs:now,phases:[{phase:"plan",peakMegabytes:9000,startMilliseconds:0,activeMilliseconds:1000,peakAtMilliseconds:100}]});
   return next;
  });
  const ports={directory,policy:learning,strip,now:()=>now,sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>800,write:()=>undefined};
  const capture=async (repositoryRoot?:string)=>withBuildCapacityV1(row.args,environment,async granted=>{
   expect(granted.handle?.jobs).toBe(1);
   expect(granted.handle?.bypassed).toBe(false);
   return granted.handle!.reservedMegabytes;
  },{...ports,repositoryRoot});
  const unbound=await capture(),bound=await capture(process.cwd());
  expect(bound<unbound,row.args.join(" ")).toBe(row.graphless);
 }
});
