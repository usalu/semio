/** ⚖️ Contract: a growth booking of a running grant is held behind an aged head of the line that the room cannot carry, unless the grant it belongs to started before the head arrived or the growth still fits beside the head. The vectors are shared with the Rust evaluator and derived by an independent Python oracle.
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🐍️.py
 * @see ./🦀️.rs */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostFloorMegabytesV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1_000_000_000,holder="holder0000000001";
const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[][][];})();
const request=(id:string,megabytes:number,label?:string)=>({id,operation:"command",...label===undefined?{}:{label},priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});

const play=(row:typeof fixture.cases[number],waitedSeconds:number)=>{
 const waited=waitedSeconds*1000,ledger:HostGrantV1[]=[{id:holder,operation:"command",jobs:1,cpu:1,reservedMegabytes:fixture.holderReservedMegabytes,admittedAtMs:row.holder==="older"?now-3_600_000:now-waited+500,observedMegabytes:fixture.holderReservedMegabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0}];
 const base:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:0,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null};
 const host=withUnmanagedHostV1({...base,availableMegabytes:hostFloorMegabytesV1(policy,base)+row.roomMegabytes},ledger);
 const queue:HostWaiterV1[]=[{request:{...request("head",fixture.headMegabytes),...(row as {headMarkedTop?:boolean}).headMarkedTop===true?{priority:"top" as const}:{}},arrivedAtMs:now-waited,pid:1,startMs:1},...row.growths.map(growth=>({request:request(growth.id,growth.megabytes,`unit-growth:${holder}`),arrivedAtMs:now-waited+1000,pid:1,startMs:1}))];
 return evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit"&&decision.id!=="head").map(decision=>decision.id).sort();
};

test("the oracle agrees with the stored vectors",()=>{
 fixture.cases.forEach((row,index)=>expect(expected[index]!.map(ids=>[...ids].sort()),row.name).toEqual(fixture.waitedSeconds.map(()=>[...row.admitted].sort())));
});

test("the TypeScript evaluator keeps the head's room against growths like the shared vectors at every wait of the window",()=>{
 for(const row of fixture.cases)for(const waited of fixture.waitedSeconds)expect(play(row,waited),`${row.name} after ${waited} s`).toEqual([...row.admitted].sort());
});
