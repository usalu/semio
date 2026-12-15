/** 🌱️ Contract: the gate grants no further graph plan to a holder while a plan of that holder holds 90 percent or more of its reservation (it is growing), plans of other holders are not blocked, and every verdict equals the independent Python model.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,"admit"|"wait">;})();
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);

for(const item of fixture.cases)test(`gate: ${item.name} equals the oracle`,()=>{
 const grant={id:"heldplan1",operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes:item.held.reserved,admittedAtMs:fixture.nowMs-200000,observedMegabytes:item.held.observed,priority:"interactive",pid:item.held.pid,bootAtMs:1,retainReservation:true} as HostGrantV1;
 const waiter={request:{id:"newplan01",operation:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:2000,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:2000},arrivedAtMs:fixture.nowMs-1000,pid:item.holder} as HostWaiterV1;
 const result=evaluateHostCapacityV1(policy,fixture.host as HostSampleV1,[grant],[waiter],fixture.nowMs);
 expect(result.decisions.find(row=>row.id==="newplan01")!.verdict,item.name).toBe(expected[item.name]!);
});
