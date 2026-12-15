/** 🥶️ Contract: a request without a learned duration (a cold start) is not strictly ordered behind a head of the line for ever. It runs ahead on the most specific learned figure of its operation, else on the assumed duration of the policy, running grants without a learned duration are expected to run at least twice their age, and the delay all such requests add to the head is capped per head wait. The live case: a one-file typecheck waited 291 s behind a large request on a machine with spare memory because its class had learned nothing.
 * @see ../🪁️backfill-horizon/🐍️.py
 * @see ../../🪂️horizon/🟦️.ts */
import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,estimateHostRatioV1,emptyHostEstimateStoreV1,formatHostCapacityV1,rampHostRequestV1,readHostCapacityPolicyV1,recordHostOutcomeV1,type HostGrantV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {hostBackfillColdChargeMillisecondsV1} from "../../🪂️horizon/🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};

const shipped=buildPolicy.hostCapacity as {wait:{backfill:{coldDelayMilliseconds:number;assumedDurationMilliseconds:number;unlearnedElapsedBasisPoints:number;horizonMarginBasisPoints:number}}},{assumedDurationMilliseconds:_assumed,unlearnedElapsedBasisPoints:_elapsed,coldDelayMilliseconds:_cold,...strictRule}=shipped.wait.backfill;
const policy=readHostCapacityPolicyV1(shipped as never),strict=readHostCapacityPolicyV1({...shipped,wait:{...shipped.wait,backfill:strictRule}} as never),bound=shipped.wait.backfill.coldDelayMilliseconds,now=1_000_000_000;
const ask=(id:string,megabytes:number,over:Partial<HostRequestV1>={})=>({id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...over}) as HostRequestV1;
const host=(available:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:0}) as HostSampleV1;
const running=(count:number,ageMs:number):HostGrantV1[]=>Array.from({length:count},(_,at)=>({id:`grant${at}xxxxxxxx`,operation:"command",pid:10+at,bootAtMs:0,jobs:1,cpu:1,reservedMegabytes:4096,observedMegabytes:500,admittedAtMs:now-ageMs}) as HostGrantV1);
const line=(requests:readonly HostRequestV1[],headWaitedMs:number):HostWaiterV1[]=>[{pid:30,arrivedAtMs:now-headWaitedMs,request:ask("headxxxxx",8192)},...requests.map((request,at)=>({pid:31+at,arrivedAtMs:now-1000+at,request}))];
const decide=(rules:typeof policy,ledger:HostGrantV1[],queue:HostWaiterV1[])=>evaluateHostCapacityV1(rules,host(10500),ledger,queue,now).decisions;

test("the live case: a small request of a class that learned nothing waits behind a large head under the strict order and runs ahead once the cold start is allowed, charged within the bound",()=>{
 const small=ask("smallxxxx",1024),queue=line([small],100000);
 expect(decide(strict,running(3,120000),queue).find(row=>row.id==="smallxxxx")).toMatchObject({verdict:"wait",reason:"queue-order"});
 const cold=decide(policy,running(3,120000),queue);
 expect(cold.find(row=>row.id==="headxxxxx")).toMatchObject({verdict:"wait"});
 expect(cold.find(row=>row.id==="smallxxxx")).toMatchObject({verdict:"admit",reason:"backfilled"});
 expect(hostBackfillColdChargeMillisecondsV1(shipped.wait.backfill,shipped.wait.backfill.assumedDurationMilliseconds,shipped.wait.backfill.assumedDurationMilliseconds)).toBeLessThanOrEqual(bound);
});

test("the head is delayed by at most the bound: of several cold requests only the ones whose charges fit the bound run ahead, the rest wait for the order of the line",()=>{
 const stream=Array.from({length:6},(_,at)=>ask(`cold${at}xxxxxxx`,512)),admitted=decide(policy,running(3,120000),line(stream,100000)).filter(row=>row.verdict==="admit");
 const start=120000,charge=hostBackfillColdChargeMillisecondsV1(shipped.wait.backfill,shipped.wait.backfill.assumedDurationMilliseconds,start);
 expect(charge).toBeGreaterThan(0);
 expect(admitted.length).toBe(Math.floor(bound/charge));
 expect(admitted.length*charge).toBeLessThanOrEqual(bound);
 const next=decide(policy,[...running(3,120000),...admitted.map((row,at)=>({id:row.id,operation:"command",pid:50+at,bootAtMs:0,jobs:1,cpu:1,reservedMegabytes:512,observedMegabytes:0,admittedAtMs:now-10}) as HostGrantV1)],line(stream.slice(admitted.length),100000));
 expect(next.filter(row=>row.verdict==="admit")).toEqual([]);
});

test("a learned prior of the operation replaces the assumed duration: a request whose class above learned a short run ends before the head starts and is charged nothing",()=>{
 const store=recordHostOutcomeV1(policy,emptyHostEstimateStoreV1(),["command","command:typecheck"],{operation:"command",jobs:1,peakMegabytes:600,defaultMegabytes:1024,activeMilliseconds:8000,peakAtMilliseconds:1000,endedAtMs:now-1000});
 const estimate=estimateHostRatioV1(policy,store,["command","command:typecheck","command:typecheck:file"],now);
 expect(estimate.durationMilliseconds).toBeUndefined();
 expect(estimate.priorDurationMilliseconds).toBeGreaterThan(0);
 const base=ask("smallxxxx",1024),scaled=rampHostRequestV1(base,base,estimate);
 expect(scaled.priorDurationMilliseconds).toBe(estimate.priorDurationMilliseconds);
 expect(decide(policy,running(3,120000),line([scaled],100000)).find(row=>row.id==="smallxxxx")).toMatchObject({verdict:"admit",reason:"backfilled"});
});

test("the cold start is announced in English and German with its bound",()=>{
 for(const language of ["en","de"] as const){
  const text=formatHostCapacityV1(language,"backfilledCold",{operation:"typecheck",jobs:1,reserved:1024,seconds:120,limit:bound/1000});
  expect(text).toContain("typecheck");expect(text).toContain(String(bound/1000));expect(text).not.toContain("{");
 }
});
