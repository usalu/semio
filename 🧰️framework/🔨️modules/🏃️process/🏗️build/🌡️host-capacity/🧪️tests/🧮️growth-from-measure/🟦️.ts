/** 🧮️ Contract: the growth of the only running build is admitted as soon as it fits above the floor, with the figures of the refused bitmap test unit. Vectors are shared with the Rust evaluator and derived by an independent Python oracle.
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🐍️.py
 * @see ./🦀️.rs */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import build from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1((build as unknown as {hostCapacity:unknown}).hostCapacity),now=1_000_000_000,holder="holder0000000001";
const admitted=(row:typeof fixture.cases[number])=>{
 const ledger:HostGrantV1[]=[{id:holder,operation:"cargo",jobs:1,cpu:1,reservedMegabytes:fixture.reservedMegabytes,admittedAtMs:now-30_000,observedMegabytes:row.observedMegabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0}];
 const host=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,compressedMegabytes:fixture.compressedMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,ledger);
 const queue:HostWaiterV1[]=[{request:{id:"growth0000000001",operation:"command",label:`unit-growth:${holder}`,priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.growthMegabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-1000,pid:1,startMs:1}];
 return evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.some(row=>row.id==="growth0000000001"&&row.verdict==="admit");
};

test("the decision and the oracle agree with the stored verdicts",()=>{
 const done=Bun.spawnSync([requireTestToolV1("python"),"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);
 expect(done.exitCode).toBe(0);
 const stored=fixture.cases.map(row=>row.admitted);
 expect(JSON.parse(new TextDecoder().decode(done.stdout))).toEqual(stored);
 expect(fixture.cases.map(admitted)).toEqual(stored);
});
