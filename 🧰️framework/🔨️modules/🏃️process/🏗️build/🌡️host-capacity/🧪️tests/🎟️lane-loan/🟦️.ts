/** 🎟️ Contract: the idle light lane is lent to the head whose least need fits only with the lane (reason `lane-loan`), a small request waits (`queue-order`) behind a running borrower, a policy without a lane decides as before. The idle lane is also given back to the lent class (work of another machine; a 16 GB host: floor 3276, lane 1024, action 2048) without parking anyone. The borrower, the waiting small requests and the admitted lent actions equal the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`lendHostLaneV1`, `lendHostLaneToLentV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {borrower:string|null;queueOrder:string[];lentAdmits:string[]}[];})();
const now=1000000000,hostCapacity=shipped.hostCapacity as unknown as {memory:object;wait:object};
const policyOf=(lane:boolean,topology?:{floorBasisPoints:number;lane:{megabytes:number;maximumRequestMegabytes:number}})=>{
 const {lightLane:_,...rest}=hostCapacity as typeof hostCapacity&{lightLane?:unknown};
 return readHostCapacityPolicyV1({...rest,memory:{...hostCapacity.memory,floorBasisPoints:topology?.floorBasisPoints??fixture.floorBasisPoints},wait:{...hostCapacity.wait,headOfLineMilliseconds:fixture.headOfLineSeconds*1000},...lane?{lightLane:topology?.lane??fixture.lane}:{}});
};

const setup=(row:(typeof fixture)["cases"][number])=>{
 const ledger:HostGrantV1[]=row.grants.map((grant,at)=>({id:`grant${at}xxxxxxxx`,operation:"operation" in grant?grant.operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:grant.reservedMegabytes,priority:"batch",pid:1000,startMs:1,bootAtMs:0,...("loan" in grant&&grant.loan?{admission:{reason:"lane-loan",rule:"room" as const,availableMegabytes:0,spareMegabytes:0,ahead:0}}:{})}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:"topology" in row?row.topology.totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue:HostWaiterV1[]=row.waiters.map((entry,at)=>({request:{id:entry.id,operation:"operation" in entry?entry.operation:"command",priority:("lent" in entry&&entry.lent?"lent":"batch") as "lent"|"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1,startMs:1}));
 return{ledger,host,queue};
};

test("the idle lane is lent and a running borrower holds the lane exactly as the independent Python oracle says",()=>{
 fixture.cases.forEach((row,index)=>{
  const {ledger,host,queue}=setup(row),decisions=evaluateHostCapacityV1(policyOf(row.lane,"topology" in row?row.topology:undefined),host,ledger,queue,now).decisions;
  const borrowers=decisions.filter(decision=>decision.reason==="lane-loan");
  expect(borrowers.map(decision=>decision.id),row.name).toEqual(expected[index]!.borrower===null?[]:[expected[index]!.borrower]);
  expect(borrowers.every(decision=>decision.verdict==="admit"&&decision.trace?.rule!==undefined),row.name).toBe(true);
  const lent=new Set(queue.filter(waiter=>waiter.request.priority==="lent").map(waiter=>waiter.request.id));
  expect(decisions.filter(decision=>decision.verdict==="admit"&&lent.has(decision.id)).map(decision=>decision.id).sort(),row.name).toEqual([...expected[index]!.lentAdmits].sort());
  expect(decisions.filter(decision=>decision.reason==="queue-order"&&!lent.has(decision.id)).map(decision=>decision.id).sort(),row.name).toEqual([...expected[index]!.queueOrder].sort());
 });
});

test("a service loan retains the same ordinary memory charge",()=>{
 const row=fixture.cases.find(entry=>entry.name==="an existing resident service loan does not park a small waiter")!;
 const {ledger,host,queue}=setup(row),plain=ledger.map(({admission,...grant})=>grant);
 const loan=evaluateHostCapacityV1(policyOf(true),host,ledger,queue,now),ordinary=evaluateHostCapacityV1(policyOf(true),host,plain,queue,now);
 expect(loan.headroomMegabytes).toBe(ordinary.headroomMegabytes);
 expect(loan.decisions).toEqual(ordinary.decisions);
});
