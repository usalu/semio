/** ⛓️ Contract: a wait-for cycle of one shared build directory is broken from the charges of its blocked holders. A parent grant that holds the locks waits for the memory of its own growth; the other grants of the directory book their reservation (and measured unit peak) at a few hundred MB observed, cannot run before the parent ends, and held the spare memory negative while the host had 17 GB. While a growth of a live parent waited `wait.deadlockMilliseconds`, every blocked grant outside the family of the parent is booked at what it holds, so the growth runs, the parent ends, the locks return and the holders get their booking back at the next round.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🦀️.rs
 * @see ../../📏️decision/🟦️.ts (`lendIdleToStalledGrowthV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,formatHostCapacityV1,hostGrowthLabelV1,hostWaitForCyclesV1,lendIdleToStalledGrowthV1,readHostCapacityPolicyV1,stalledHostGrowthsV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {pinnedBuildPolicyV1 as pinned,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import growth from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🌱️growth/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const oracle=(()=>{const done=Bun.spawnSync([python,"-I",script],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {lent:string[]}[];})();
const policy=readHostCapacityPolicyV1(pinned.hostCapacity),now=fixture.nowMs;
type Row=(typeof fixture.cases)[number];
const world=(row:Row)=>{
 const ledger:HostGrantV1[]=[{id:"parent",operation:"cargo",jobs:1,cpu:1,reservedMegabytes:row.parent.reserved,observedMegabytes:row.parent.observed,admittedAtMs:now-1_900_000,priority:"interactive",pid:10,bootAtMs:0,...row.parent.lowSeconds===null?{}:{lowSinceMs:now-row.parent.lowSeconds*1000},startMs:1},...row.holders.map((holder,at)=>({id:`holder${at}xxxx`,operation:"cargo",jobs:1,cpu:1,reservedMegabytes:holder.reserved,observedMegabytes:holder.observed,unitPeakMegabytes:holder.unitPeak,admittedAtMs:now-1_900_000,pid:20+at,bootAtMs:0,...holder.lowSeconds===null?{}:{lowSinceMs:now-holder.lowSeconds*1000}}) as HostGrantV1)];
 const waiters:HostWaiterV1[]=[{pid:99,arrivedAtMs:now-row.waitedSeconds*1000,request:{id:"growthxx",operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:(row as {growthMegabytes?:number}).growthMegabytes??fixture.growthMegabytes,perJobMegabytes:0,cpuPerJob:1,...row.growth?{label:hostGrowthLabelV1("parent")}:{}},startMs:1}];
 const host:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:null};
 return {ledger,waiters,host:withUnmanagedHostV1(host,ledger)};
};

for(const [at,row] of fixture.cases.entries())test(`growth loan: ${row.name}`,()=>{
 const {ledger,waiters,host}=world(row),view=lendIdleToStalledGrowthV1(policy,ledger,waiters,now);
 const lent=view===undefined?[]:ledger.flatMap((grant,index)=>view[index]!.reservedMegabytes<grant.reservedMegabytes?[grant.id]:[]);
 expect(lent).toEqual(row.expected.lent);
 expect(oracle[at]!.lent).toEqual(row.expected.lent);
 for(const [index,grant] of ledger.entries())if(lent.includes(grant.id))expect(view![index]!.reservedMegabytes).toBe(Math.ceil(grant.observedMegabytes!));
 const cycles=hostWaitForCyclesV1(policy,ledger,waiters,now);
 expect(cycles.flatMap(cycle=>cycle.blocked.map(grant=>grant.id)),"the detector names the blocked holders it breaks").toEqual(row.expected.lent);
 expect(cycles.length).toBe(row.expected.lent.length===0?0:1);
 expect(stalledHostGrowthsV1(policy,ledger,waiters,now).length>0).toBe(row.growth&&row.waitedSeconds*1000>=policy.wait.deadlockMilliseconds!);
 expect(evaluateHostCapacityV1(policy,host,ledger,waiters,now).decisions.find(each=>each.id==="growthxx")!.verdict).toBe(row.expected.verdict as "admit"|"wait");
});

test("the lend alone decides the verdict of a growth whose holders are blocked but not yet idle",()=>{
 const row=fixture.cases.at(-1)!,{ledger,waiters,host}=world(row),{deadlockMilliseconds:_window,...wait}=pinned.hostCapacity.wait,off=readHostCapacityPolicyV1({...pinned.hostCapacity,wait} as never);
 expect(evaluateHostCapacityV1(policy,host,ledger,waiters,now).decisions[0]!.verdict).toBe("admit");
 expect(evaluateHostCapacityV1(off,host,ledger,waiters,now).decisions[0]!.verdict).toBe("wait");
});

test("without the deadlock window nothing is lent and the stalled growth waits for ever, as before the rule",()=>{
 const {ledger,waiters,host}=world(fixture.cases[0]!),{deadlockMilliseconds:_window,...wait}=pinned.hostCapacity.wait,off=readHostCapacityPolicyV1({...pinned.hostCapacity,wait} as never);
 expect(lendIdleToStalledGrowthV1(off,ledger,waiters,now)).toBeUndefined();
 expect(evaluateHostCapacityV1(off,host,ledger,waiters,now).decisions[0]!.verdict,"the idle holders release their reservation by `memory.idle`").toBe("admit");
 const {idle:_idle,...memory}=pinned.hostCapacity.memory,bare=readHostCapacityPolicyV1({...pinned.hostCapacity,memory,wait} as never);
 expect(evaluateHostCapacityV1(bare,host,ledger,waiters,now).decisions[0]!.verdict,"neither the window nor the idle release: it waits for ever").toBe("wait");
});

test("the deadlock detector of `repo capacity status` names the cycle, what the blocked holders hold and what they are charged, in both languages",()=>{
 const {ledger,waiters}=world(fixture.cases[0]!),[cycle]=hostWaitForCyclesV1(policy,ledger,waiters,now);
 expect(cycle).toMatchObject({waiter:"growthxx",parent:"parent",waitedMilliseconds:300_000,needMegabytes:fixture.growthMegabytes,blockedObservedMegabytes:8*300,blockedChargedMegabytes:8*2000});
 const values={waiter:cycle!.waiter,parent:cycle!.parent,seconds:300,need:cycle!.needMegabytes,blocked:8,charged:cycle!.blockedChargedMegabytes,observed:cycle!.blockedObservedMegabytes,ids:"holder"};
 expect(formatHostCapacityV1("en","deadlockCycle",values)).toBe("[capacity]   deadlock: growth growthxx of parent waited 300s for 4974 MB while 8 grant(s) wait on the locks of parent and are charged 16000 MB for the 2400 MB they hold (blocked: holder); the ledger books them at what they hold so the growth can run");
 expect(formatHostCapacityV1("de","deadlockCycle",values)).toContain("Verklemmung: Wachstum growthxx von parent wartet seit 300 s auf 4974 MB");
});

test("a unit growth never waits longer than the deadlock window plus one decision round and five minutes, so a rustc that waits for memory cannot hold the build locks of its cargo for ever",()=>{
 const wait=growth.definitions.Growth.const.waitMilliseconds;
 expect(wait).toBeGreaterThan(pinned.hostCapacity.wait.deadlockMilliseconds!);
 expect(wait).toBeLessThanOrEqual(300_000);
});

for(const [at,row] of fixture.rivals.entries())test(`growth loan between waiting runs: ${row.name}`,()=>{
 const ledger:HostGrantV1[]=row.runs.map((run,index)=>({id:run.id,operation:"cargo",jobs:1,cpu:1,reservedMegabytes:run.reserved,observedMegabytes:run.observed,admittedAtMs:now-1_900_000,priority:"batch",pid:10+index,bootAtMs:0,startMs:1,...run.lowSeconds===null?{}:{lowSinceMs:now-run.lowSeconds*1000}} as never));
 const waiters:HostWaiterV1[]=row.runs.map((run,index)=>({pid:90+index,startMs:1,arrivedAtMs:now-run.waitedSeconds*1000,request:{id:`growth-${run.id}`,operation:"cargo-growth",priority:run.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:run.growthMegabytes,perJobMegabytes:0,cpuPerJob:1,label:hostGrowthLabelV1(run.id)}} as never));
 const view=lendIdleToStalledGrowthV1(policy,ledger,waiters,now);
 const lent=view===undefined?[]:ledger.flatMap((grant,index)=>view[index]!.reservedMegabytes<grant.reservedMegabytes?[grant.id]:[]);
 expect(lent).toEqual(row.expected.lent);
 expect(oracle[fixture.cases.length+at]!.lent).toEqual(row.expected.lent);
});
