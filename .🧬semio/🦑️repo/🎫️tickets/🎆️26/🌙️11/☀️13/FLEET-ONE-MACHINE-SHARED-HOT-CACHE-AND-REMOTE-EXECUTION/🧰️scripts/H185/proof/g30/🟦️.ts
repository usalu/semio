/** ⚖️ Contract: the admission queue of the host has no wait-for cycle. On 240 generated worlds (hosts of 16 and 32 GB, foreign memory, up to three running grants, one to four waiters of any age and priority) equal to the independent Python oracle: a waiter waits only on a running holder, on an admission of this very round or on its own infeasibility (its need above the drained host); a queue on an idle host admits at least one waiter that fits the drained host; a waiter past the starvation bound that can never fit is refused (`never` or `starved`), never left waiting for memory; nothing admitted overcommits the drained host.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../g27/🟦️.ts";
import base from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "../g31/🔣️.json";

type Case={id:number;total:number;foreign:number;running:readonly{reserved:number;observed:number;age:number;at:number}[];waiters:readonly{need:number;priority:"batch"|"interactive";age:number;at:number}[]};
type Verdict={drained:number;fits:number[];mustAdmit:boolean;mayWaitWithoutHolder:number[];starvedRefusal:number[]};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const generated=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {cases:Case[];expected:Verdict[]};})();
const policy=readHostCapacityPolicyV1({...base.policy,memory:{...base.policy.memory,...fixture.memory},wait:{...base.policy.wait,...fixture.wait}} as never),now=1_800_000_000_000;
const run=(item:Case)=>{
 const ledger=item.running.map(row=>({id:`run${String(row.at).padStart(2,"0")}xxxxxxx`,operation:"cargo",jobs:1,cpu:1,reservedMegabytes:row.reserved,admittedAtMs:now-row.age,arrivedAtMs:now-row.age,observedMegabytes:row.observed,pid:1,bootAtMs:0}) as HostGrantV1);
 const queue:HostWaiterV1[]=item.waiters.map(row=>({request:{id:`wait${String(row.at).padStart(2,"0")}xxxxxxx`,operation:"cargo",priority:row.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:row.need,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-row.age,pid:1}));
 const resident=item.running.reduce((sum,row)=>sum+row.observed,0),host:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:16,totalMegabytes:item.total,availableMegabytes:Math.max(0,item.total-item.foreign-resident),pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0} as never;
 return evaluateHostCapacityV1(policy,host,ledger,queue,now);
};
const rowOf=(at:number,evaluation:ReturnType<typeof run>)=>evaluation.decisions.find(row=>row.id===`wait${String(at).padStart(2,"0")}xxxxxxx`)!;

test("the world table is the oracle's: 240 worlds, each with a verdict",()=>{expect(generated.cases.length).toBe(fixture.cases);expect(generated.expected.length).toBe(fixture.cases);});

for(const [at,item] of generated.cases.entries())test(`world ${item.id}: no waiter waits on nothing`,()=>{
 const want=generated.expected[at]!,evaluation=run(item),rows=item.waiters.map(waiter=>rowOf(waiter.at,evaluation)),admitted=rows.filter(row=>row.verdict==="admit");
 if(want.mustAdmit)expect(admitted.length).toBeGreaterThan(0);
 for(const waiter of item.waiters){
  const row=rowOf(waiter.at,evaluation);
  if(row.verdict==="admit")expect(row.reservedMegabytes).toBeLessThanOrEqual(Math.max(waiter.need,0));
  else if(item.running.length===0&&admitted.length===0&&!want.mayWaitWithoutHolder.includes(waiter.at))throw Error(`world ${item.id}: waiter ${waiter.at} (need ${waiter.need}, fits ${want.drained}) waits (${row.reason}) with no running holder and no admission`);
  if(want.starvedRefusal.includes(waiter.at))expect(["never","starved"]).toContain(row.reason);
 }
 expect(admitted.reduce((sum,row)=>sum+row.reservedMegabytes,0)).toBeLessThanOrEqual(Math.max(0,want.drained));
});
