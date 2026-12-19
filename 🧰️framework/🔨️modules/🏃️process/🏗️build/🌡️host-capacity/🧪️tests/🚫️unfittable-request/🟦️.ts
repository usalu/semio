/** 🚫️ Contract: a request that asks for more than everything this host can give out never waits for ever. A request that can run smaller (a cargo build: its compiler units grow their grant on demand) is admitted with what is free once that covers its reduced start; the independent Python oracle and the Rust gate (`🎫️gate/🚪️selection`) read the same vectors.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import {decideHostCapacityV1,hostFloorMegabytesV1,readHostCapacityPolicyV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),now=1_000_000_000;
const modeled=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {verdict:string;reason:string;reservedMegabytes?:number}[];})();

const decide=(row:typeof fixture.cases[number])=>{
 const host:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:hostFloorMegabytesV1(policy,{totalMegabytes:fixture.totalMegabytes})+row.roomMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:100000,attachedImages:null} as never;
 const waiter:HostWaiterV1={arrivedAtMs:now-1000,pid:500,startMs:1,request:{id:"cargo-1234",operation:"cargo",priority:"batch",...fixture.request,..."minimumMegabytes" in row?{minimumMegabytes:row.minimumMegabytes,floorMegabytes:row.floorMegabytes}:{}}} as never;
 const own=decideHostCapacityV1(policy,host,[],[waiter],now).decisions.find(each=>each.id==="cargo-1234")!;
 return {verdict:own.verdict,reason:own.reason,...own.verdict==="admit"?{reservedMegabytes:own.reservedMegabytes}:{}};
};

test("a request above everything the host can give out is admitted with what is free once that covers its reduced start, and waits otherwise (oracle and implementation agree)",()=>{
 fixture.cases.forEach((row,index)=>{
  expect(modeled[index],row.name).toEqual(row.expected);
  expect(decide(row) as unknown,row.name).toEqual(row.expected);
 });
});
