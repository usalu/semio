/** 🪁️ Contract: a request that fits the spare memory runs ahead of a head of the line that does not fit yet when it cannot delay the head: it has a learned duration that, with the margin, ends before the running grants of learned duration have freed what the head lacks, and what runs ahead of the head stays within a share of the memory the host could give out. The live stall (a 4000 MB head with 3704 MB spare reserving for 900 s while 768 MB test files wait) admits the test files and not a later 4000 MB request; the pure delay test and the whole decision equal an independent Python oracle, the head is admitted when the grant that frees it ends, a policy without the horizon keeps the strict reservation, and the learned duration reaches the request from the estimates and the grant row from the request.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../🪂️horizon/🟦️.ts
 * @see ../../🪂️horizon/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {estimateHostPhasesV1,estimateHostRatioV1,evaluateHostCapacityV1,formatHostCapacityV1,isHostCapacityV1,rampHostRequestV1,readHostCapacityPolicyV1,recordHostOutcomeV1,emptyHostEstimateStoreV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {hostBackfillV1,type HostBackfillFactsV1} from "../../🪂️horizon/🟦️.ts";
import horizonSchema from "../../🪂️horizon/🧬️schema/🔣️.json";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json";

type Scenario=typeof fixture.scenarios[number]&{backfillMaximumBasisPoints?:number;withoutHorizon?:boolean;released?:number;availableMegabytes?:number;grants?:typeof fixture.grants};
const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {unit:{admit:boolean;reason:string;headStartMilliseconds:number|null}[];scenarios:{ahead:number[];head:boolean}[]};})();
const {lightLane:_lane,...whole}=(buildPolicy as unknown as {hostCapacity:{wait:{backfill:never;farHeadBasisPoints:number;farHeadMilliseconds:number};lightLane:unknown}}).hostCapacity,{farHeadBasisPoints:_far,farHeadMilliseconds:_farEnd,...strictWait}=whole.wait,shipped={...whole,wait:strictWait},policy=readHostCapacityPolicyV1(shipped),rule=policy.wait.backfill!,now=1000000000;
const request=(id:string,megabytes:number,durationSeconds?:number)=>({id,operation:"test-file",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...durationSeconds===undefined?{}:{durationMilliseconds:durationSeconds*1000}});

const play=(row:Scenario)=>{
 const {backfill:_,...bare}=shipped.wait,tuned=readHostCapacityPolicyV1({...shipped,wait:row.withoutHorizon===true?bare:{...bare,backfill:{...rule,...row.backfillMaximumBasisPoints===undefined?{}:{maximumBasisPoints:row.backfillMaximumBasisPoints}}}} as never);
 const all=row.grants??fixture.grants,grants=all.filter((_,at)=>at!==row.released),available=(row.availableMegabytes??fixture.availableMegabytes)+(row.released===undefined?0:all[row.released]!.observed);
 const ledger:HostGrantV1[]=grants.map((each,at)=>({id:`grant${at}xxxxxxxx`,operation:"build",jobs:1,cpu:1,reservedMegabytes:each.reserved,admittedAtMs:now-each.ageSeconds*1000,observedMegabytes:each.observed,pid:1,startMs:1,bootAtMs:0,durationMilliseconds:each.durationSeconds*1000}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const arrived=now-row.headWaitedSeconds*1000,stream=row.stream as readonly {megabytes:number;durationSeconds?:number}[];
 const queue:HostWaiterV1[]=[{request:{...request("head",fixture.headMegabytes),operation:"build"},arrivedAtMs:arrived,pid:1,startMs:1},...stream.map((each,at)=>({request:request(`later${at}xxxxxx`,each.megabytes,each.durationSeconds),arrivedAtMs:arrived+at+1,pid:1,startMs:1}))];
 const evaluation=evaluateHostCapacityV1(tuned,host,ledger,queue,now),admitted=evaluation.decisions.filter(decision=>decision.verdict==="admit");
 return {evaluation,ahead:stream.flatMap((_,at)=>admitted.some(decision=>decision.id===`later${at}xxxxxx`)?[at]:[]),head:admitted.some(decision=>decision.id==="head")};
};

test("the delay test equals the independent Python oracle on every unit case, and its facts and verdict follow the schema",()=>{
 fixture.unit.forEach((row,index)=>{
  expect(validateJsonSchemaSubset({definitions:horizonSchema.definitions,$ref:"#/definitions/Facts"},row.facts),row.name).toEqual([]);
  const {assumedDurationMilliseconds:_assumed,unlearnedElapsedBasisPoints:_elapsed,coldDelayMilliseconds:_cold,...cool}=rule,verdict=hostBackfillV1((row as {withoutCold?:boolean}).withoutCold===true?cool:rule,row.facts as HostBackfillFactsV1);
  expect<object>(verdict,row.name).toEqual(expected.unit[index]!);
  expect(validateJsonSchemaSubset({definitions:horizonSchema.definitions,$ref:"#/definitions/Verdict"},verdict),row.name).toEqual([]);
 });
});

test("the requests that run ahead of the head, and the head itself, equal the independent Python oracle in every scenario",()=>{
 fixture.scenarios.forEach((row,index)=>{const played=play(row as Scenario);expect({ahead:played.ahead,head:played.head},row.name).toEqual(expected.scenarios[index]!);});
});

test("the live stall: the 768 MB test file is admitted ahead of the 4000 MB head that waited 900 s with 3704 MB spare, as backfilled, and a later 4000 MB request is not",()=>{
 const played=play(fixture.scenarios[0] as Scenario),byId=(id:string)=>played.evaluation.decisions.find(decision=>decision.id===id)!;
 expect(played.evaluation.headroomMegabytes).toBeLessThanOrEqual(3704);
 expect(byId("head")).toMatchObject({verdict:"wait",reason:"memory"});
 expect(byId("later0xxxxxx")).toMatchObject({verdict:"admit",reason:"backfilled",jobs:1,reservedMegabytes:768});
 expect(byId("later1xxxxxx")).toMatchObject({verdict:"wait"});
 expect(byId("later2xxxxxx")).toMatchObject({verdict:"admit",reason:"backfilled"});
});

test("the strict reservation held before: without the horizon the same request waits behind the head, and a request the horizon refuses waits for the order of the line",()=>{
 const strict=play(fixture.scenarios.find(row=>(row as Scenario).withoutHorizon)! as Scenario);
 expect(strict.evaluation.decisions.find(decision=>decision.id==="later0xxxxxx")).toMatchObject({verdict:"wait",reason:"queue-order"});
 const long=play(fixture.scenarios[1] as Scenario);
 expect(long.evaluation.decisions.find(decision=>decision.id==="later0xxxxxx")).toMatchObject({verdict:"wait",reason:"queue-order"});
});

test("the head is never delayed: once the grant that frees it ended it is admitted at once, and everything that ran ahead has ended by then",()=>{
 const released=play(fixture.scenarios.find(row=>(row as Scenario).released!==undefined)! as Scenario);
 expect(released.head).toBe(true);
 const verdict=hostBackfillV1(rule,fixture.unit[0]!.facts as HostBackfillFactsV1);
 const longest=Math.max(...fixture.scenarios[0]!.stream.map(each=>"durationSeconds" in each?each.durationSeconds!*1000:0));
 expect(longest*(10000+rule.horizonMarginBasisPoints)).toBeLessThanOrEqual(verdict.headStartMilliseconds!*10000);
});

test("the learned duration travels from the measured runs of the most specific class to the request and from the request to the grant row, and the policy and rows follow the schema",()=>{
 const lineage=["test-file","test-file:unit"];
 const record=(store:ReturnType<typeof emptyHostEstimateStoreV1>,active:number,at:number)=>recordHostOutcomeV1(policy,store,lineage,{operation:"test-file",jobs:1,peakMegabytes:600,defaultMegabytes:768,activeMilliseconds:active,peakAtMilliseconds:1000,endedAtMs:at});
 let store=emptyHostEstimateStoreV1();
 for(const [index,active] of [40000,50000].entries())store=record(store,active,now-index*1000);
 expect(estimateHostRatioV1(policy,store,lineage,now).durationMilliseconds,"two measured runs are fewer than minimumSamples").toBeUndefined();
 for(const [index,active] of [60000,70000,80000].entries())store=record(store,active,now-(index+2)*1000);
 const estimate=estimateHostRatioV1(policy,store,lineage,now);
 expect(estimate.durationMilliseconds).toBeGreaterThanOrEqual(60000);expect(estimate.durationMilliseconds).toBeLessThanOrEqual(80000);
 const base=request("learned00xxxx",768);
 expect(estimateHostPhasesV1(policy,store,lineage,base,now).durationMilliseconds,"the phased estimate the gate sizes requests by keeps it").toBe(estimate.durationMilliseconds);
 expect(rampHostRequestV1(base,base,estimate).durationMilliseconds).toBe(estimate.durationMilliseconds);
 expect(rampHostRequestV1(base,base,{...estimate,durationMilliseconds:undefined}).durationMilliseconds).toBeUndefined();
 expect(estimateHostRatioV1(policy,store,["test-file","test-file:other"],now).durationMilliseconds,"a class that measured nothing borrows no duration from the class above").toBeUndefined();
 expect(isHostCapacityV1("Grant",{id:"grant0xxxxxxxx",operation:"test-file",jobs:1,cpu:1,reservedMegabytes:768,admittedAtMs:now,observedMegabytes:null,pid:1,startMs:1,bootAtMs:0,durationMilliseconds:60000})).toBe(true);
 expect(isHostCapacityV1("Request",request("valid00xxxxxx",768,60))).toBe(true);
 expect(isHostCapacityV1("Request",{...request("valid00xxxxxx",768),durationMilliseconds:-1})).toBe(false);
 expect(()=>readHostCapacityPolicyV1({...shipped,wait:{...shipped.wait,backfill:{...rule,maximumBasisPoints:10001}}} as never)).toThrow();
});

test("the progress line of a backfilled request is told in English and German with its placeholders",()=>{
 for(const language of ["en","de"] as const){
  const line=formatHostCapacityV1(language,"backfilled",{operation:"test-file",jobs:1,reserved:768,seconds:60,spare:3704});
  expect(line).toContain("768");expect(line).toContain("test-file");expect(line).toContain("3704");expect(line).not.toMatch(/\{[a-z]+\}/u);
 }
 expect(formatHostCapacityV1("en","backfilled",{operation:"x",jobs:1,reserved:1,seconds:1,spare:1})).not.toBe(formatHostCapacityV1("de","backfilled",{operation:"x",jobs:1,reserved:1,seconds:1,spare:1}));
});
