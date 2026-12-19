/** 🚪️ Contract of the lane wiring at the gate: the gate admits link and final steps one at a time into the high-memory lane while other work runs beside them, waits a second one, never gates a request that runs alone; the ledger and the clock are fakes.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {hostCapacityNotAdmittedV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostRequestV1,type HostSampleV1} from "../../../🟦️.ts";
import ledgerCase from "./ledger.json";
import decisionFixture from "../../../🧪️tests/🧫️fixtures/🔣️.json";
import {decideLaneAdmissionV1,laneOfWorkV1,laneStepV1,type LaneRowV1} from "../🟦️.ts";

const policy=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,budgetBasisPoints:9000},load:{...decisionFixture.policy.load,overrideAfterMilliseconds:decisionFixture.policy.load.overrideAfterMilliseconds},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:32000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=(operation:string,megabytes:number,priority:HostRequestV1["priority"]="batch"):HostRequestV1=>({id:newHostCapacityIdV1(),operation,priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:megabytes});
const options=(directory:string,asked:HostRequestV1,over:Partial<HostCapacityOptionsV1>={}):HostCapacityOptionsV1=>({directory,policy,request:asked,control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0}),...over});
const row=(id:string,operation:string,over:Partial<LaneRowV1>={}):LaneRowV1=>({id,operation,priority:"batch",heldMegabytes:1000,...over});

test("the step of an operation is its link or final word, everything else compiles; interactive priority has its own lane",()=>{
 expect(laneStepV1("cargo-link")).toBe("link");
 expect(laneStepV1("run","final check")).toBe("final");
 expect(laneStepV1("cargo-test")).toBe("compile");
 expect(laneOfWorkV1({operation:"cargo-link",priority:"batch"})).toBe("highMemory");
 expect(laneOfWorkV1({operation:"cargo-link",priority:"interactive"})).toBe("interactive");
 expect(laneOfWorkV1({operation:"cargo-check",priority:"batch"})).toBe("general");
});

test("a second link step waits while one runs, and the wait of a queued link step older than the starve bound drains the general lane (injected clock)",()=>{
 const rows=[row("a","cargo-link"),row("b","cargo-check")],base={rows,waiters:[],requestId:"x",nowMs:200_000,needMegabytes:500,wantedMegabytes:800,budgetMegabytes:20000,waitedMilliseconds:0};
 expect(decideLaneAdmissionV1({...base,operation:"cargo-link",priority:"batch"}).decision).toMatchObject({lane:"highMemory",verdict:"wait",reason:"high-memory-busy"});
 expect(decideLaneAdmissionV1({...base,operation:"cargo-check",priority:"batch"}).decision.verdict).toBe("admit");
 const queued=[{request:{id:"w",operation:"cargo-link",priority:"batch"},arrivedAtMs:200_000-130_000}];
 expect(decideLaneAdmissionV1({...base,waiters:queued,operation:"cargo-check",priority:"batch"}).decision).toMatchObject({verdict:"wait",reason:"starved-high-memory-drain"});
 expect(decideLaneAdmissionV1({...base,waiters:queued,operation:"cargo-test",priority:"interactive"}).decision.verdict).toBe("admit");
});

test("lent and foreign rows hold no lane and nothing running means the ask is alone",()=>{
 const rows=[row("a","cargo-link",{lentSinceMs:1}),row("b","cargo-check",{foreign:{}})];
 const lane=decideLaneAdmissionV1({rows,waiters:[],requestId:"x",nowMs:1,needMegabytes:500,wantedMegabytes:500,budgetMegabytes:20000,waitedMilliseconds:0,operation:"cargo-link",priority:"batch"});
 expect(lane.ask).toMatchObject({runningTotal:0,highMemoryRunning:0,generalHeldMegabytes:0});
});

test("the gate runs a general step beside a link step, waits a second link step at once, and runs a lone link step",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"lane-"));roots.push(directory);
 const bounded={...control(),signal:AbortSignal.timeout(25000)};
 await withHostCapacityV1(options(directory,request("cargo-link",4000),{control:bounded}),async()=>{
  expect(await withHostCapacityV1(options(directory,request("cargo-check",1000),{control:bounded,immediate:true}),async()=>"ran")).toBe("ran");
  const refused=await withHostCapacityV1(options(directory,request("cargo-link",1000),{control:bounded,immediate:true}),async()=>"ran").catch(error=>error);
  expect(hostCapacityNotAdmittedV1(refused)).toBe(true);
 });
 expect(await withHostCapacityV1(options(directory,request("cargo-link",1000),{control:bounded,immediate:true}),async()=>"ran")).toBe("ran");
},30000);

test("the gate source calls the lane decision where a grant is admitted",()=>{
 const source=readFileSync(fileURLToPath(new URL("../../../🎫️gate/🟦️.ts",import.meta.url)),"utf8");
 expect(source).toContain("decideLaneAdmissionV1(");
 expect(source.indexOf("decideLaneAdmissionV1(")).toBeLessThan(source.indexOf("const offeredGrant:"));
});


test("a lane-deferred globally fitting request reports its real wait without an undefined reason",async()=>{
 for(const language of ["en","de"] as const){
  const directory=mkdtempSync(join(tmpdir(),"lane-wait-"));roots.push(directory);let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});let entered!:()=>void;const ready=new Promise<void>(resolve=>{entered=resolve;});
  const first=withHostCapacityV1(options(directory,request("cargo-link",4000)),async()=>{entered();await hold;});await ready;const lines:string[]=[],facts:unknown[]=[];
  const second=withHostCapacityV1(options(directory,request("cargo-link",1000),{environment:{SEMIO_LANGUAGE:language},write:line=>lines.push(line),onWait:fact=>facts.push(fact)}),async()=>"ran");
  const deadline=Date.now()+5000;while(facts.length===0&&Date.now()<deadline)await new Promise(resolve=>setTimeout(resolve,10));
  try{expect(facts.length).toBeGreaterThan(0);expect(facts[0]).toMatchObject({reason:"occupied"});expect(lines.some(line=>line.includes("undefined"))).toBe(false);expect(lines.some(line=>line.includes(language==="en"?"lane":"Spur"))).toBe(true);}finally{release();await first;await second;}
 }
},30000);

test("the shared ledger case preserves execution slots, interactive overflow and the oldest eligible link",()=>{
 const rows=ledgerCase.rows.map(({held,lent,foreign,...work})=>({...work,heldMegabytes:held,...lent?{lentSinceMs:1}:{},...foreign?{foreign:{}}:{}}));
 const result=decideLaneAdmissionV1({...ledgerCase.request,requestId:ledgerCase.request.id,nowMs:ledgerCase.now,rows,
  waiters:ledgerCase.waiters.map(work=>({request:work,arrivedAtMs:work.arrived})),needMegabytes:ledgerCase.need,wantedMegabytes:ledgerCase.wanted,budgetMegabytes:ledgerCase.budget,waitedMilliseconds:0});
 const {reason,roomMegabytes,...ask}=ledgerCase.expected;
 expect(result.ask).toMatchObject(ask);
 expect(result.decision).toMatchObject({reason,roomMegabytes});
});
