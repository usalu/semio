/** 🔓️ Contract: a running lane-loan borrower never parks the follow-up request of its own process and parks the small requests of other processes for at most `wait.agingMilliseconds`, so a resident borrower that never ends cannot hold every later request for ever (observed 2026-12-14: 3251 s at 0 MB short). A request behind a parked one is decided by memory alone. Every category equals the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`lendHostLaneV1`, `hostLightLaneV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[][];})();
const fullLaneHostPolicyV1={...shipped.hostCapacity,lightLane:{megabytes:2048,maximumRequestMegabytes:1024}};
const now=1_000_000_000,policy=readHostCapacityPolicyV1(fullLaneHostPolicyV1),scaledPolicy=readHostCapacityPolicyV1(shipped.hostCapacity);
type Row=(typeof fixture.cases)[number]&{availableMegabytes?:number;scaled?:boolean;borrower?:{observedMegabytes?:number}};

const decide=(row:Row)=>{
 const borrower={...fixture.borrower,...row.borrower},ledger:HostGrantV1[]=[{id:borrower.id,operation:"command",jobs:1,cpu:1,reservedMegabytes:borrower.reservedMegabytes,admittedAtMs:now-borrower.ageSeconds*1000,observedMegabytes:borrower.observedMegabytes,priority:"batch",pid:borrower.pid,startMs:1,bootAtMs:0,...row.loan?{admission:{reason:"lane-loan",rule:"room" as const,availableMegabytes:0,spareMegabytes:0,ahead:0}}:{}}];
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes??fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},ledger);
 const queue:HostWaiterV1[]=row.waiters.map(entry=>({request:{id:entry.id,operation:entry.operation,priority:entry.priority as "batch"|"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,...("minimumMegabytes" in entry?{minimumMegabytes:entry.minimumMegabytes}:{}),perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-entry.waitedSeconds*1000,pid:entry.pid,startMs:1}));
 return evaluateHostCapacityV1(row.scaled===true?scaledPolicy:policy,host,ledger,queue,now).decisions;
};

test("the shipped policy declares the lane and the aging bound the vectors rely on",()=>{
 expect(shipped.hostCapacity.lightLane.scaleBasisPoints).toBe(625);
 expect(fullLaneHostPolicyV1.lightLane).toEqual({megabytes:2048,maximumRequestMegabytes:1024});
 expect(shipped.hostCapacity.wait.agingMilliseconds).toBe(300_000);
});

test("every waiter is parked, admitted or kept waiting for memory exactly as the independent Python oracle says, and none of them waits for ever",()=>{
 (fixture.cases as Row[]).forEach((row,at)=>{
  const decisions=decide(row);
  row.waiters.forEach((entry,index)=>{
   const decision=decisions.find(candidate=>candidate.id===entry.id)!,want=expected[at]![index]!,label=`${row.name}: ${entry.id}`;
   if(want==="light-lane"){expect(decision.verdict,label).toBe("admit");expect(decision.reason,label).toBe("light-lane");}
   else if(want==="queue-order"){expect(decision.verdict,label).toBe("wait");expect(decision.reason,label).toBe("queue-order");}
   else if(want==="admit"){expect(decision.verdict,label).toBe("admit");expect(decision.reason,label).not.toBe("queue-order");}
   else{expect(decision.verdict,label).toBe("wait");expect(decision.reason,label).toBe("memory");}
  });
 });
});

test("the loan hold is bounded: every request of the vectors is decided by memory once it waited the aging bound",()=>{
 for(const row of fixture.cases as Row[])for(const entry of row.waiters){
  const aged={...row,waiters:row.waiters.map(other=>({...other,waitedSeconds:Math.max(other.waitedSeconds,shipped.hostCapacity.wait.agingMilliseconds/1000)}))};
  expect(decide(aged).filter(decision=>decision.reason==="queue-order"),`${row.name}: ${entry.id}`).toEqual([]);
 }
});
