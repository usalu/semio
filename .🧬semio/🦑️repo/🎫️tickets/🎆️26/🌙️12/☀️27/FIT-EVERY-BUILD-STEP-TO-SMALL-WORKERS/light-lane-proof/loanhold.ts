/** 🔓️ Contract: a running lane-loan borrower never parks the follow-up request of its own process and parks the small requests of other processes for at most `wait.agingMilliseconds`, so a resident borrower that never ends cannot hold every later request for ever (observed 2026-12-14: 3251 s at 0 MB short). A request behind a parked one is decided by memory alone. Every category equals the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`lendHostLaneV1`, `hostLightLaneV1`) */
import {fileURLToPath} from "node:url";
import {testPythonV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/../📏️decision/🟦️.ts";
import shipped from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔓️loan-hold/🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath("file:///Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔓️loan-hold/🐍️.py");
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[][];})();
const fullLaneHostPolicyV1={...shipped.hostCapacity,lightLane:{megabytes:2048,maximumRequestMegabytes:1024}};
const floorBasis=Number(process.env.FLOOR??1500);(shipped as any).hostCapacity.memory.floorBasisPoints=floorBasis;(fullLaneHostPolicyV1 as any).memory=(shipped as any).hostCapacity.memory;
const now=1_000_000_000,policy=readHostCapacityPolicyV1(fullLaneHostPolicyV1),scaledPolicy=readHostCapacityPolicyV1(shipped.hostCapacity);
type Row=(typeof fixture.cases)[number]&{availableMegabytes?:number;scaled?:boolean;borrower?:{observedMegabytes?:number}};

const decide=(row:Row)=>{
 const borrower={...fixture.borrower,...row.borrower},ledger:HostGrantV1[]=[{id:borrower.id,operation:"command",jobs:1,cpu:1,reservedMegabytes:borrower.reservedMegabytes,admittedAtMs:now-borrower.ageSeconds*1000,observedMegabytes:borrower.observedMegabytes,priority:"batch",pid:borrower.pid,startMs:1,bootAtMs:0,...row.loan?{admission:{reason:"lane-loan",rule:"room" as const,availableMegabytes:0,spareMegabytes:0,ahead:0}}:{}}];
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes??fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},ledger);
 const queue:HostWaiterV1[]=row.waiters.map(entry=>({request:{id:entry.id,operation:entry.operation,priority:entry.priority as "batch"|"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,...("minimumMegabytes" in entry?{minimumMegabytes:entry.minimumMegabytes}:{}),perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-entry.waitedSeconds*1000,pid:entry.pid,startMs:1}));
 return evaluateHostCapacityV1(row.scaled===true?scaledPolicy:policy,host,ledger,queue,now).decisions;
};


(fixture.cases as Row[]).forEach((row,at)=>{const d=decide(row);console.log(JSON.stringify([row.name.slice(0,70),row.waiters.map((w:any,i:number)=>{const x=d.find((c:any)=>c.id===w.id)!;return `${expected[at]![i]}|${x.verdict}:${x.reason}`;})]));});
