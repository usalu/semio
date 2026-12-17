/** 🚧️ Contract: a measured growth of a graph plan holds back new non-quiet work whenever it fits what the host could ever give tracked work (total minus the floor minus the unmanaged resident footprint: Claude, fseventsd, the replica), whatever the memory free at this moment and whatever the running grants alone could cover; growth that can never fit gets the typed verdict `growth-exceeds-host` instead of waiting for ever while small work is admitted past it.
 * @see ./🐍️oracle.py
 * @see ./📋️cases.json
 * @see ../../📏️decision/🟦️.ts `decideHostCapacityV1` */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import {evaluateHostCapacityV1,hostGrowthReachMegabytesV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {reduceHostSampleV1,type HostCountersV1} from "../../📡️sampling/🟦️.ts";
import fixture from "./📋️cases.json";

const MiB=1048576,now=1_000_000_000_000,policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️oracle.py",import.meta.url));
const oracle=(()=>{const done=Bun.spawnSync([python,"-I",script],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {reach:number;verdicts:Record<string,string>}[];})();
type Case=(typeof fixture.cases)[number];
const host=(row:Case):HostSampleV1=>({...reduceHostSampleV1(policy,{platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,atMs:now,load:2},{availableBytes:row.availableMegabytes*MiB,compressedBytes:0,constrainedBytes:null,swapUsedBytes:0,swappedOutBytes:null,pressureLevel:"normal" as HostCountersV1["pressureLevel"],stallPercent:null,openFiles:6000,openFilesMaximum:122880,attachedImages:null}),unmanagedMegabytes:row.unmanagedMegabytes});
const grant=(id:string,row:{operation:string;reservedMegabytes:number;observedMegabytes:number;pid:number},over:Record<string,unknown>={}):HostGrantV1=>({id,jobs:1,cpu:1,admittedAtMs:now-900000,bootAtMs:0,...row,...over} as unknown as HostGrantV1);
const request=(id:string,operation:string,megabytes:number,over:Record<string,unknown>={})=>({id,operation,priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,label:operation,...over});
const run=(row:Case)=>{
 const ledger=row.grants.map(each=>grant(each.id,each,each.id==="plan____"?{retainReservation:true,label:"graph-plan",priority:"interactive"}:{}));
 const waiters=[{arrivedAtMs:now-row.growthWaitedMilliseconds,pid:100,upgrade:true,request:request("plan____","graph-plan",row.growthMegabytes,{retainReservation:true})},{arrivedAtMs:now-row.smallWaitedMilliseconds,pid:300,request:request("small___",row.smallOperation,row.smallMegabytes,{retainReservation:true,minimumMegabytes:512,priority:row.smallPriority})}] as unknown as HostWaiterV1[];
 const evaluation=evaluateHostCapacityV1(policy,host(row),ledger,waiters,now);
 return {reach:hostGrowthReachMegabytesV1(policy,{totalMegabytes:fixture.totalMegabytes,unmanagedMegabytes:row.unmanagedMegabytes}),verdicts:Object.fromEntries(evaluation.decisions.map(each=>[each.id,each.verdict==="admit"?"admit":"wait:"+each.reason]))};
};

test("every case equals the independent oracle and the authored expectation",()=>{
 expect(oracle.length).toBe(fixture.cases.length);
 for(const [at,row] of fixture.cases.entries()){
  expect(run(row),row.name).toEqual(oracle[at]!);
  expect(oracle[at]!.verdicts,`authored expectation of ${row.name}`).toEqual(row.expect);
 }
});

test("the typed verdict ends the wait of a growth that can never fit with a bilingual error, and never force-runs it",()=>{
 const row=fixture.cases[2]!,evaluation=evaluateHostCapacityV1(policy,host(row),row.grants.map(each=>grant(each.id,each,each.id==="plan____"?{retainReservation:true,label:"graph-plan",priority:"interactive"}:{})),[{arrivedAtMs:now-row.growthWaitedMilliseconds,pid:100,upgrade:true,request:request("plan____","graph-plan",row.growthMegabytes,{retainReservation:true})}] as unknown as HostWaiterV1[],now);
 expect(evaluation.decisions[0]).toMatchObject({verdict:"wait",reason:"growth-exceeds-host",jobs:0});
 expect(hostGrowthReachMegabytesV1(policy,{totalMegabytes:fixture.totalMegabytes,unmanagedMegabytes:row.unmanagedMegabytes})).toBeLessThan(row.growthMegabytes);
});
