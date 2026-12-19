/** 🧊️ Contract: a retained graph-plan reservation is charged in full to other requests only until its ramp and the bound have passed; afterwards only a share of what the plan holds stays charged, so a plan that waits at the gate (swapped out, stopped for a growth) can no longer block its own growth and every other request for ever, and the unrealized memory and every verdict equal the independent Python model.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,GRAPH_PLAN_RETAIN_BOUND_MILLISECONDS_V1,GRAPH_PLAN_RETAIN_UNREALIZED_BASIS_POINTS_V1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import buildPolicyFull from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
const {lightLane:_lane,...laneless}=buildPolicyFull.hostCapacity,buildPolicy={...buildPolicyFull,hostCapacity:laneless};
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,{unrealized:number;verdict:"admit"|"wait"}>;})();
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);

test("the model's inputs are the shipped numbers",()=>{
 for(const key of ["floorBasisPoints","floorMinimumMegabytes","floorMaximumMegabytes","rampMilliseconds"] as const)expect(fixture.memory[key],key).toBe(buildPolicy.hostCapacity.memory[key]);
 expect(fixture.bound.afterRampMilliseconds).toBe(GRAPH_PLAN_RETAIN_BOUND_MILLISECONDS_V1);expect(fixture.bound.basisPoints).toBe(GRAPH_PLAN_RETAIN_UNREALIZED_BASIS_POINTS_V1);
});

for(const item of fixture.cases)test(`retained plans: ${item.name} equals the oracle`,()=>{
 const host={version:1,atMs:fixture.nowMs,platform:"darwin",cores:10,totalMegabytes:fixture.total,availableMegabytes:item.available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:5000,openFilesMaximum:122880,attachedImages:null} as HostSampleV1;
 const ledger=item.plans.map((plan,index)=>({id:"plan"+index+"abcdefgh",operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes:plan.reserved,admittedAtMs:fixture.nowMs-plan.ageSeconds*1000,observedMegabytes:plan.observed,priority:"interactive",pid:90+index,bootAtMs:1,retainReservation:true}) as HostGrantV1);
 const waiter={request:{id:"request01",operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.request.fixedMegabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:fixture.nowMs-1000,pid:7} as HostWaiterV1;
 const result=evaluateHostCapacityV1(policy,host,ledger,[waiter],fixture.nowMs);
 expect(result.unrealizedMegabytes,item.name).toBe(expected[item.name]!.unrealized);
 expect(result.decisions.find(row=>row.id==="request01")!.verdict,item.name).toBe(expected[item.name]!.verdict);
});
