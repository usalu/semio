import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostWaiterV1,type HostSampleV1} from "../../📏️decision/🟦️.ts";
import base from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/partial.json";
const python=testPythonV1()??Bun.which("python3")??"python3",result=Bun.spawnSync([python,"-I",fileURLToPath(new URL("./🐍️partial.py",import.meta.url))]);
if(result.exitCode!==0)throw Error(result.stderr.toString());
const expected=JSON.parse(result.stdout.toString()) as Record<string,{verdict:string;reserved:number}>,policy=readHostCapacityPolicyV1(base.policy);
for(const item of fixture.cases)test(`in-place graph growth ${item.name} matches independent oracle`,()=>{
 const host={version:1,atMs:1000000,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:fixture.floor+item.spare,pressure:item.pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:100000,attachedImages:null} as HostSampleV1;
 const held={id:"plan00001",operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes:fixture.reserved,observedMegabytes:fixture.held,admittedAtMs:1,priority:"interactive",pid:3,bootAtMs:1,retainReservation:true} as HostGrantV1,other={id:"other0001",operation:"run",jobs:1,cpu:1,reservedMegabytes:fixture.other,observedMegabytes:fixture.other,admittedAtMs:1,pid:4,bootAtMs:1,retainReservation:true} as HostGrantV1;
 const request={id:held.id,operation:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.wanted,minimumMegabytes:fixture.minimum,perJobMegabytes:0,cpuPerJob:1},waiter={request,arrivedAtMs:999000,pid:held.pid,upgrade:true} as HostWaiterV1;
 const decision=evaluateHostCapacityV1(policy,host,[held,other],[waiter],1000000).decisions[0]!;
 expect({verdict:decision.verdict,reserved:decision.reservedMegabytes} as unknown).toEqual(expected[item.name]!);
});
