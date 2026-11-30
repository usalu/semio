/** 📉️ Contract: a graph plan that settled below its peak stops booking the reservation it was admitted with. On the live 16 GB gate (6060 MB available, a 7536 MB plan grant whose worker held 3560 MB after a 4939 MB peak) thirteen 2600 MB commands waited over 20 minutes under "-2950 MB spare" because the 3 sigma margin over the whole ramp (3549 MB) kept the charge at the full reservation. The charge now converges to what the plan holds, never under 80 % of its peak and without a deviation term; the charges, headroom and verdicts of every case equal those of the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🔣️.json
 * @see ../../📏️decision/🟦️.ts `elasticHostMegabytesV1` */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import buildPolicy from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../g4/🟦️.ts";
import fixture from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📉️plan-decline/🔣️.json";

type Oracle={name:string;charge:number;unrealizedMegabytes:number;headroomMegabytes:number;probe:"admit"|"wait"}[];
const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",script]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Oracle;})();
const now=1_000_000_000_000,policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
type Case=(typeof fixture)["cases"][number];
const evaluate=(row:Case)=>{
 const plan={id:"plan____",operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes:fixture.plan.reservedMegabytes,observedMegabytes:row.observedMegabytes,admittedAtMs:now-row.ageSeconds*1000,pid:100,bootAtMs:0,label:"graph-plan",priority:"interactive",retainReservation:true,peakMegabytes:fixture.plan.peakMegabytes,deviationMegabytes:fixture.plan.deviationMegabytes,observations:fixture.plan.observations,session:"a3fba9d52db0.d"} as HostGrantV1;
 const host={version:1,atMs:now,platform:"darwin",cores:fixture.cores,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:3,openFiles:6000,openFilesMaximum:122880,attachedImages:0,compressedMegabytes:0,unmanagedMegabytes:row.foreignMegabytes} as HostSampleV1;
 const waiter={arrivedAtMs:now-1200000,pid:1,session:"df77b3d87cd9.a2klx2n0lb3",request:{id:"probe___",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,minimumMegabytes:row.probe,perJobMegabytes:row.probe,cpuPerJob:1,label:"command",retainReservation:true}} as unknown as HostWaiterV1;
 return evaluateHostCapacityV1(policy,host,[plan],[waiter],now);
};

test("every case gives the unrealized memory, the headroom and the verdict of the oracle",()=>{
 expect(expected.length).toBe(fixture.cases.length);
 for(const [at,row] of fixture.cases.entries()){
  const want=expected[at]!,evaluation=evaluate(row);
  expect(want.name).toBe(row.name);
  expect({unrealized:evaluation.unrealizedMegabytes,headroom:evaluation.headroomMegabytes,verdict:evaluation.decisions[0]!.verdict},row.name).toEqual({unrealized:want.unrealizedMegabytes,headroom:want.headroomMegabytes,verdict:want.probe});
 }
});

test("the live plan frees at least 2.9 GB of unrealized memory compared with the full reservation",()=>{
 const settled=evaluate(fixture.cases[0]!),warming=evaluate(fixture.cases[1]!);
 expect(warming.unrealizedMegabytes).toBe(7536-3560);
 expect(settled.unrealizedMegabytes).toBeLessThan(warming.unrealizedMegabytes-2900);
 expect(settled.decisions[0]).toMatchObject({verdict:"admit"});
 expect(warming.decisions[0]).toMatchObject({verdict:"wait"});
});
