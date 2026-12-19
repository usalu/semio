/** ⚖️ Contract: fair admission. A request that waited `wait.headOfLineMilliseconds` (never longer than `wait.agingMilliseconds`, so no wait is left unprotected between aging and the head) holds the line until it starts: a newer request, a growth of a running grant included, that would take the room the head needs is held behind it, so the 3072 MB command of 2026-12-09 (smaller runs and cargo growths of 228 to 1028 MB were admitted ahead of it for 37 minutes) can never starve; a newer request that fits beside the head still runs.
 * @see ../../📏️decision/🟦️.ts (`decideHostCapacityV1`, `hostGrowthOfV1`)
 * @see ../../🧬️schema/🔣️.json (`wait.headOfLineMilliseconds`) */
import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,hostFloorMegabytesV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";

const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1_000_000_000,total=16384,holder="holder0000000001";
const request=(id:string,megabytes:number,label?:string)=>({id,operation:"command",...label===undefined?{}:{label},priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const held=(admittedAtMs:number):HostGrantV1[]=>[{id:holder,operation:"command",jobs:1,cpu:1,reservedMegabytes:1500,admittedAtMs,observedMegabytes:1500,priority:"batch",pid:1,startMs:1,bootAtMs:0}];

const other=(admittedAtMs:number):HostGrantV1[]=>[{id:"other0000000001",operation:"command",jobs:1,cpu:1,reservedMegabytes:600,admittedAtMs,observedMegabytes:600,priority:"batch",pid:1,startMs:1,bootAtMs:0}];
const admitted=(waitedMilliseconds:number,room:number,newcomers:HostWaiterV1[],parentOlder=false,beside=false)=>{
 const ledger=[...held(parentOlder?now-3_600_000:now-waitedMilliseconds+500),...beside?other(now-waitedMilliseconds+500):[]];
 const base:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:0,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null};
 const floor=hostFloorMegabytesV1(policy,base),host=withUnmanagedHostV1({...base,availableMegabytes:floor+room},ledger);
 const head:HostWaiterV1={request:request("head",3072),arrivedAtMs:now-waitedMilliseconds,pid:1,startMs:1};
 return evaluateHostCapacityV1(policy,host,ledger,[head,...newcomers],now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id);
};
const newer=(waited:number,id:string,megabytes:number,label?:string):HostWaiterV1=>({request:request(id,megabytes,label),arrivedAtMs:now-waited+1000,pid:1,startMs:1});

test("the shipped schema bound: the head of the line forms no later than the aging bound, so no wait is unprotected between aging and the head",()=>{
 const wait=(shipped as unknown as {hostCapacity:{wait:{agingMilliseconds:number;headOfLineMilliseconds?:number}}}).hostCapacity.wait;
 expect(wait.headOfLineMilliseconds).toBeDefined();
 expect(wait.headOfLineMilliseconds!).toBeLessThanOrEqual(wait.agingMilliseconds);
});

test("no smaller run and no growth of a running grant is admitted ahead of an aged head that the room cannot carry yet",()=>{
 const from=policy.wait.agingMilliseconds+1000,until=policy.wait.starvedMilliseconds!-1000;
 expect(until).toBeGreaterThan(from);
 for(const waited of [from,(from+until)/2,until]){
  const queue=[newer(waited,"run0000000000001",733),newer(waited,"growth0000000001",1028,`unit-growth:${holder}`),newer(waited,"growth0000000002",228,`unit-growth:${holder}`)];
  expect(admitted(waited,2655,queue,false,true),`after ${waited} ms`).toEqual([]);
 }
});

test("a newer request that fits beside the head still runs, so the room is never idled",()=>{
 const waited=policy.wait.agingMilliseconds+60_000;
 expect(admitted(waited,3072+800,[newer(waited,"run0000000000001",733)])).toContain("run0000000000001");
 expect(admitted(waited,3072+1100,[newer(waited,"growth0000000001",1028,`unit-growth:${holder}`)])).toContain("growth0000000001");
});

test("the growth of a grant that ran before the head arrived still runs: the head waits for that grant to end, never for its growth to be refused",()=>{
 const waited=policy.wait.agingMilliseconds+60_000;
 expect(admitted(waited,2655,[newer(waited,"growth0000000001",1028,`unit-growth:${holder}`)],true)).toContain("growth0000000001");
});

test("the head itself is admitted as soon as the room carries it",()=>{
 const waited=policy.wait.agingMilliseconds+60_000;
 expect(admitted(waited,3072,[newer(waited,"run0000000000001",733)])).toEqual(["head"]);
});
