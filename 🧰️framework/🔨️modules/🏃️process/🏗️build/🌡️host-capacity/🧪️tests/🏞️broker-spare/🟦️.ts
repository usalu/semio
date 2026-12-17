/** 🏞️ Contract: the broker's spare memory follows what the host can really give. On the live 16 GB gate the broker reported "5254 MB available (floor 2048, spare -361, swap 4.8 GB, compressed 4.5 GB)" and "-1548 MB spare above the 2048 MB floor" under "4337 MB reserved but not yet resident" while `memory_pressure` said 79 % free, so grants starved and builds ran with 1 of 8 jobs. The available memory is the reclaimable memory (kernel-available plus a share of the physical pages the compressor occupies while the pressure is normal, never the swap in use), a ramping grant is charged for what its class is expected to hold one look-ahead from now (its learned ramp), and the measured growth of a graph plan is served before new quiet requests. The logged numbers are replayed with an injected host: nothing here reads the real one. Every figure is checked against the independent Python oracle.
 * @see ./🐍️oracle.py
 * @see ./📋️cases.json
 * @see ../../📡️sampling/🟦️.ts `reduceHostSampleV1`
 * @see ../../📏️decision/🟦️.ts `decideHostCapacityV1` */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import {evaluateHostCapacityV1,hostMeasuredPlanGrowthV1,orderHostWaitersV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {reduceHostSampleV1,type HostCountersV1} from "../../📡️sampling/🟦️.ts";
import fixture from "./📋️cases.json";

type Oracle={samples:number[];ramps:{available:number;unrealized:number;spare:number;spareFull:number}[]};
import {chargeLawsPolicyV1} from "../🪨️unit-peak/🧰️plain.ts";
const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️oracle.py",import.meta.url));
const oracle=(()=>{const done=Bun.spawnSync([python,"-I",script],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Oracle;})();
const MiB=1048576,now=1_000_000_000_000;
const {rampLookaheadMilliseconds:_look,compressedReclaimBasisPoints:_reclaim,...plainMemory}=buildPolicy.hostCapacity.memory as Record<string,unknown>;
const policy=readHostCapacityPolicyV1(chargeLawsPolicyV1(buildPolicy.hostCapacity)),plain=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:plainMemory});
type Row={kernelAvailableMegabytes:number;compressedMegabytes:number|null;swapMegabytes?:number;pressure?:string};
const sample=(row:Row,rules=policy):HostSampleV1=>reduceHostSampleV1(rules,{platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,atMs:now,load:2},{availableBytes:row.kernelAvailableMegabytes*MiB,compressedBytes:row.compressedMegabytes===null?null:row.compressedMegabytes*MiB,constrainedBytes:null,swapUsedBytes:(row.swapMegabytes??0)*MiB,swappedOutBytes:null,pressureLevel:(row.pressure??"normal") as HostCountersV1["pressureLevel"],stallPercent:null,openFiles:6000,openFilesMaximum:122880,attachedImages:null});
const grant=(id:string,row:{reservedMegabytes:number;observedMegabytes:number|null;ageMilliseconds:number;rampMilliseconds?:number},over:Partial<HostGrantV1>={}):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:row.reservedMegabytes,admittedAtMs:now-row.ageMilliseconds,observedMegabytes:row.observedMegabytes,priority:"batch",pid:100,bootAtMs:0,...row.rampMilliseconds===undefined?{}:{rampMilliseconds:row.rampMilliseconds},...over} as HostGrantV1);

test("the shipped policy asks for the reclaimable available memory and the measured ramp",()=>{
 expect(policy.memory.compressedReclaimBasisPoints).toBeGreaterThan(0);
 expect(policy.memory.rampLookaheadMilliseconds).toBeGreaterThan(0);
 expect(plain.memory.compressedReclaimBasisPoints).toBeUndefined();
});

test("the available memory of every logged sample is the one of the oracle",()=>{
 expect(oracle.samples.length).toBe(fixture.samples.length);
 for(const [at,row] of fixture.samples.entries())expect(sample(row).availableMegabytes,row.name).toBe(oracle.samples[at]!);
});

test("the compressor adds no memory without the policy, under raised pressure or without a counter, and the swap in use is never added",()=>{
 const logged=fixture.samples[0]!;
 expect(sample(logged,plain).availableMegabytes).toBe(logged.kernelAvailableMegabytes);
 expect(sample(fixture.samples[2]!).pressure).toBe("warn");
 expect(sample(fixture.samples[3]!).pressure).toBe("warn");
 expect(sample({...logged,swapMegabytes:0}).availableMegabytes).toBe(sample(logged).availableMegabytes);
 expect(sample(logged).availableMegabytes-logged.kernelAvailableMegabytes).toBe(Math.floor(logged.compressedMegabytes!*policy.memory.compressedReclaimBasisPoints!/10000));
});

test("every ramp case charges the unrealized memory, and leaves the spare, of the oracle; the full reservation gave the logged spare",()=>{
 expect(oracle.ramps.length).toBe(fixture.ramps.length);
 for(const [at,row] of fixture.ramps.entries()){
  const want=oracle.ramps[at]!,ledger=row.grants.map((each,index)=>grant("grant"+index+"___",each));
  const after=evaluateHostCapacityV1(policy,sample(row),ledger,[],now),before=evaluateHostCapacityV1(plain,sample(row,plain),ledger,[],now);
  expect({available:sample(row).availableMegabytes,unrealized:after.unrealizedMegabytes,spare:after.headroomMegabytes},row.name).toEqual({available:want.available,unrealized:want.unrealized,spare:want.spare});
  expect(before.headroomMegabytes,row.name).toBe(want.spareFull);
  if("logged" in row)expect(before.headroomMegabytes).toBe((row as {logged:{spareBefore:number}}).logged.spareBefore);
 }
});

test("the logged host is no longer starved: -1548 MB spare becomes room for a 1.5 GB request",()=>{
 const row=fixture.ramps[0]!,ledger=[grant("grant0___",row.grants[0]!)];
 const request={id:"build___",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:1536,cpuPerJob:1,label:"command"};
 const waiter={arrivedAtMs:now-1000,pid:7,request} as unknown as HostWaiterV1;
 expect(evaluateHostCapacityV1(plain,sample(row,plain),ledger,[waiter],now).decisions[0]).toMatchObject({verdict:"wait",reason:"memory"});
 expect(evaluateHostCapacityV1(policy,sample(row),ledger,[waiter],now).decisions[0]).toMatchObject({verdict:"admit"});
});

test("the ramp charge grows with the age of the grant and reaches the full reservation within the look-ahead of its ramp end",()=>{
 const row={reservedMegabytes:4000,observedMegabytes:null,rampMilliseconds:60000};
 const charge=(age:number)=>evaluateHostCapacityV1(policy,sample(fixture.ramps[0]!),[grant("grant0___",{...row,ageMilliseconds:age})],[],now).unrealizedMegabytes;
 const series=[0,10000,20000,29999,30000,59999,60000].map(charge);
 expect(series).toEqual([2000,2667,3334,4000,4000,4000,0]);
 for(let at=1;at<series.length-1;at++)expect(series[at]!).toBeGreaterThanOrEqual(series[at-1]!);
});

const plan=fixture.priority.plan,other=fixture.priority.other;
const request=(id:string,operation:string,megabytes:number,over:Record<string,unknown>={})=>({id,operation,priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,label:operation,...over});
const growth=(wants=plan.wantsMegabytes):HostWaiterV1=>({arrivedAtMs:now-127000,pid:100,upgrade:true,request:request("plan____","graph-plan",wants,{retainReservation:true})} as unknown as HostWaiterV1);
const quiet=(id="quiet___"):HostWaiterV1=>({arrivedAtMs:now-1000,pid:200,request:request(id,"run",fixture.priority.quietMegabytes,{priority:"interactive",quiet:true})} as unknown as HostWaiterV1);
const world=(observed:number|null):HostGrantV1[]=>[grant("plan____",{...plan,observedMegabytes:observed},{operation:"graph-plan",retainReservation:true,label:"graph-plan",priority:"interactive"} as Partial<HostGrantV1>),grant("other___",other,{pid:300})];
const host=():HostSampleV1=>sample({kernelAvailableMegabytes:fixture.priority.availableMegabytes,compressedMegabytes:0});
const verdicts=(ledger:HostGrantV1[],waiters:HostWaiterV1[])=>Object.fromEntries(evaluateHostCapacityV1(policy,host(),ledger,waiters,now).decisions.map(row=>[row.id,row.verdict+(row.verdict==="wait"?":"+row.reason:"")]));

test("a measured plan growth is told apart from a first request and from an unmeasured plan",()=>{
 expect(hostMeasuredPlanGrowthV1(world(plan.observedMegabytes),growth())).toBe(true);
 expect(hostMeasuredPlanGrowthV1(world(null),growth())).toBe(false);
 expect(hostMeasuredPlanGrowthV1(world(plan.observedMegabytes),quiet())).toBe(false);
 expect(hostMeasuredPlanGrowthV1(world(plan.observedMegabytes),{...growth(),upgrade:undefined})).toBe(false);
});

test("the measured growth of a graph plan is served ahead of a new quiet request of a higher class",()=>{
 const order=(ledger:HostGrantV1[])=>orderHostWaitersV1([quiet(),growth()],ledger).map(row=>row.request.id);
 expect(order(world(plan.observedMegabytes))).toEqual(["plan____","quiet___"]);
 expect(order(world(null))).toEqual(["quiet___","plan____"]);
});

test("while a measured plan growth waits for memory that can drain, no new quiet request takes it; an unmeasured plan holds nobody back",()=>{
 expect(verdicts(world(plan.observedMegabytes),[growth(),quiet()])).toEqual({plan____:"wait:memory",quiet___:"wait:queue-order"});
 expect(verdicts(world(null),[growth(),quiet()]).quiet___).toBe("admit");
});

test("the quiet request runs as soon as the growth is served, and a quiet grant that grows itself is never held back by it",()=>{
 expect(verdicts(world(plan.observedMegabytes),[growth(2900),quiet()])).toEqual({plan____:"admit",quiet___:"admit"});
 const own={arrivedAtMs:now-5000,pid:200,upgrade:true,request:request("quiet___","run",1024,{priority:"interactive"})} as unknown as HostWaiterV1;
 expect(verdicts([...world(plan.observedMegabytes),grant("quiet___",{reservedMegabytes:512,observedMegabytes:100,ageMilliseconds:900000},{quiet:true,pid:200})],[growth(),own]).quiet___).not.toBe("wait:queue-order");
});
