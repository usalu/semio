/** 🚉️ Contract: every land gate is sized by the one need function from its own learned class, with its own cold default: a typecheck of two scripts asks for its default (2048 MB), not the 4096 MB of a cargo check, a cargo-heavy landing teaches only the cargo gate, and a typecheck that measured less is admitted at less.
 * @see ../../📐️estimates/🟦️.ts (`sizeGateRequestV1`) */
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {BUILD_HOST_CAPACITY_POLICY_V1 as policy} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import {prepareTestFileCapacityV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🛂️capacity/🟦️.ts";
import {sizeHostRequestV1} from "../../📏️decision/🟦️.ts";
import {estimateHostRatioV1,hostClassBoundV1,hostGateLineageV1,rampHostRequestV1,recordHostOutcomeV1,scaleHostRequestV1,sizeGateRequestV1,sizeHostNeedV1,updateHostEstimateStoreV1,type HostEstimateStoreV1} from "../../📐️estimates/🟦️.ts";

const now=1_800_000_000_000,capacity=12000,base={id:"gate-need-1",operation:"exec",priority:"batch" as const,label:"gate"},empty:HostEstimateStoreV1={version:1,classes:{}};
const learn=(store:HostEstimateStoreV1,gate:"typecheck"|"tests"|"cargo",peak:number,times:number)=>Array.from({length:times}).reduce<HostEstimateStoreV1>((held,_,index)=>recordHostOutcomeV1(policy,held,hostGateLineageV1(gate),{operation:"exec",jobs:1,peakMegabytes:peak,defaultMegabytes:policy.gates[gate].megabytes,activeMilliseconds:30000,peakAtMilliseconds:20000,endedAtMs:now-index*1000,keepPeak:true}),store);

test("the cold default of each gate is authored per gate and the typecheck is not the 4096 MB of the cargo check",()=>{
 expect(policy.gates).toEqual((buildPolicy as any).hostCapacity.gates);
 expect(policy.gates.typecheck.megabytes).toBe(2048);expect(policy.gates.tests.megabytes).toBe(1536);expect(policy.gates.cargo.megabytes).toBe(4096);
 for(const gate of ["typecheck","tests","cargo"] as const)expect(sizeGateRequestV1(policy,empty,gate,base,capacity,now).fixedMegabytes).toBe(policy.gates[gate].megabytes);
});

test("a gate that measured less is admitted at less, and the other gates stay at their defaults (a cargo-heavy landing never teaches the typecheck)",()=>{
 const taught=learn(learn(empty,"typecheck",900,5),"cargo",9000,5);
 const typecheck=sizeGateRequestV1(policy,taught,"typecheck",base,capacity,now).fixedMegabytes;
 expect(typecheck).toBeLessThan(policy.gates.typecheck.megabytes);expect(typecheck).toBeGreaterThanOrEqual(policy.estimates.minimumMegabytes);
 expect(sizeGateRequestV1(policy,taught,"tests",base,capacity,now).fixedMegabytes).toBe(policy.gates.tests.megabytes);
 expect(sizeGateRequestV1(policy,learn(empty,"cargo",9000,5),"typecheck",base,capacity,now).fixedMegabytes).toBe(policy.gates.typecheck.megabytes);
});

test("a gate that measured more is asked for what it needs, at most the share of the capacity the policy allows",()=>{
 const heavy=sizeGateRequestV1(policy,learn(empty,"typecheck",4000,5),"typecheck",base,capacity,now).fixedMegabytes;
 expect(heavy).toBeGreaterThan(policy.gates.typecheck.megabytes);expect(heavy).toBeLessThanOrEqual(Math.floor(capacity*policy.estimates.maximumShareBasisPoints/10000));
});

test("the test-file gate books through the one need function: its declared size while its suite is unmeasured, the measured peak of that suite alone afterwards",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"gate-need-")),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory} as NodeJS.ProcessEnv;
 try{
  const cold=prepareTestFileCapacityV1("plain",environment,undefined,{policy,directory,now:()=>now,totalMegabytes:16384})!;
  expect(cold.request.fixedMegabytes).toBe(policy.operations.find(row=>row.name==="test-file")!.fixedMegabytes);
  const taught=Array.from({length:4}).reduce<HostEstimateStoreV1>((held,_,index)=>recordHostOutcomeV1(policy,held,["test-file","test-file:plain"],{operation:"test-file",jobs:1,peakMegabytes:3000,defaultMegabytes:cold.request.fixedMegabytes,activeMilliseconds:1000,peakAtMilliseconds:500,endedAtMs:now-index,keepPeak:true}),empty);
  const other=Array.from({length:4}).reduce<HostEstimateStoreV1>((held,_,index)=>recordHostOutcomeV1(policy,held,["test-file","test-file:other"],{operation:"test-file",jobs:1,peakMegabytes:9000,defaultMegabytes:cold.request.fixedMegabytes,activeMilliseconds:1000,peakAtMilliseconds:500,endedAtMs:now-index,keepPeak:true}),taught);
  await updateHostEstimateStoreV1(directory,policy,()=>other,{now:()=>now});
  expect(prepareTestFileCapacityV1("plain",environment,undefined,{policy,directory,now:()=>now,totalMegabytes:16384})!.request.fixedMegabytes).toBeGreaterThanOrEqual(3000);
  expect(prepareTestFileCapacityV1("plain",environment,undefined,{policy,directory,now:()=>now,totalMegabytes:16384})!.request.fixedMegabytes).toBeLessThan(9000);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the cargo gate keeps its declared per-job request and is scaled by its own learned class, the typecheck class never moves it",()=>{
 const declared=sizeHostRequestV1(policy,{id:"gate-need-1",operation:"cargo"})!;
 const cargoClass=["cargo","check"],heavy=Array.from({length:5}).reduce<HostEstimateStoreV1>((held,_,index)=>recordHostOutcomeV1(policy,held,cargoClass,{operation:"cargo",jobs:1,peakMegabytes:8000,defaultMegabytes:policy.gates.cargo.megabytes,activeMilliseconds:30000,peakAtMilliseconds:20000,endedAtMs:now-index,keepPeak:true}),learn(empty,"typecheck",900,5));
 expect(sizeGateRequestV1(policy,heavy,"cargo",base,capacity,now,{declared,lineage:cargoClass}).fixedMegabytes).toBeGreaterThan(sizeGateRequestV1(policy,empty,"cargo",base,capacity,now,{declared,lineage:cargoClass}).fixedMegabytes);
 expect(sizeGateRequestV1(policy,learn(empty,"typecheck",900,5),"cargo",base,capacity,now,{declared}).fixedMegabytes).toBe(sizeGateRequestV1(policy,empty,"cargo",base,capacity,now,{declared}).fixedMegabytes);
});

test("the run path is sized by the same need function: the phased estimate, the growth ratio, the floors and the ramp base give what scaling then ramping the declared request gives, and a learned class asks for less than the cold one",()=>{
 const declared=sizeHostRequestV1(policy,{id:"gate-need-1",operation:"cargo"})!,lineage=["cargo","check"],taught=Array.from({length:6}).reduce<HostEstimateStoreV1>((held,_,index)=>recordHostOutcomeV1(policy,held,lineage,{operation:"cargo",jobs:1,peakMegabytes:700,defaultMegabytes:policy.gates.cargo.megabytes,activeMilliseconds:30000,peakAtMilliseconds:20000,endedAtMs:now-index,keepPeak:true}),empty);
 const estimate=estimateHostRatioV1(policy,taught,lineage,now),measured=hostClassBoundV1(policy,taught,lineage,now).source==="measured";
 for(const growth of [estimate.ratioBasisPoints,Math.floor(estimate.ratioBasisPoints/2)]){
  const direct=rampHostRequestV1(declared,scaleHostRequestV1(policy,declared,growth,capacity,300,200),estimate,measured);
  expect(sizeHostNeedV1(policy,taught,declared,lineage,capacity,now,{estimate,ratioBasisPoints:growth,floorMegabytes:300,planFloorMegabytes:200,rampFrom:declared})).toEqual(direct);
 }
 expect(sizeHostNeedV1(policy,taught,declared,lineage,capacity,now).fixedMegabytes+sizeHostNeedV1(policy,taught,declared,lineage,capacity,now).perJobMegabytes).toBeLessThan(sizeHostNeedV1(policy,empty,declared,lineage,capacity,now).fixedMegabytes+sizeHostNeedV1(policy,empty,declared,lineage,capacity,now).perJobMegabytes);
});
