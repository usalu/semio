/** 🚧️ Contract: a head of the line whose least need exceeds what the host can give out even after every run of ours ended never holds the line, so the smaller requests behind it are admitted when they fit; a head that can be served keeps its line. The vectors are shared with the Rust evaluator and derived by an independent Python oracle.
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
const request=(id:string,megabytes:number)=>({id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});

const play=(row:typeof fixture.cases[number],waitedSeconds:number)=>{
 const waited=waitedSeconds*1000,ledger:HostGrantV1[]=row.holder==="present"?[{id:holder,operation:"command",jobs:1,cpu:1,reservedMegabytes:fixture.holderReservedMegabytes,admittedAtMs:now-3_600_000,observedMegabytes:fixture.holderReservedMegabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0}]:[];
 const base:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:0,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null};
 const host=withUnmanagedHostV1({...base,availableMegabytes:hostFloorMegabytesV1(policy,base)+row.roomMegabytes},ledger);
 const queue:HostWaiterV1[]=[{request:request("head",row.headMegabytes),arrivedAtMs:now-waited,pid:1,startMs:1,...row.unreachableSeconds===null||row.unreachableSeconds===undefined?{}:{unreachableSinceMs:now-row.unreachableSeconds*1000}},...row.smalls.map(small=>({request:request(small.id,small.megabytes),arrivedAtMs:now-waited+1000,pid:1,startMs:1}))];
 return evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit"&&decision.id!=="head").map(decision=>decision.id).sort();
};

test("the oracle agrees with the stored vectors",()=>{
 fixture.cases.forEach((row,index)=>expect(expected[index]!.map(ids=>[...ids].sort()),row.name).toEqual(fixture.waitedSeconds.map(()=>[...row.admitted].sort())));
});

test("the TypeScript evaluator never lets a head that no host state can serve hold the line, like the shared vectors",()=>{
 for(const row of fixture.cases)for(const waited of fixture.waitedSeconds)expect(play(row,waited),`${row.name} after ${waited} s`).toEqual([...row.admitted].sort());
});
