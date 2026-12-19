/** 🧱️ Contract (incident 2026-12-16, an explicit 2048 MB `repo run` waited over 25 minutes at `door.capacity` while `repo cache gc` and `repo dependencies ensure` were respawned ahead of it): a waiter that foreign memory keeps from draining reserves the next room for good once it is aged, so a later background request (the interactive class of `repo dependencies ensure`; the small requests of the light lane never draw on the room of heavy ones) that fits beside the foreign pressure never overtakes it; a young waiter still lets it pass, and an idle host admits the aged waiter itself.
 * @see ../../📏️decision/🟦️.ts (`evaluateHostCapacityV1`) */
import {expect,test} from "bun:test";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),origin=100_000_000,floor=2048;
const request=(id:string,megabytes:number,background=false)=>({id,operation:background?"maintenance":"command",priority:background?"interactive":"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const host=(availableMegabytes:number)=>({version:1,atMs:origin,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1}) as never;
const grant=(megabytes:number)=>[{id:"held",operation:"command",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs:origin-600_000,arrivedAtMs:origin-600_000,observedMegabytes:megabytes,priority:"batch",pid:1,bootAtMs:0}] as never;
const decide=(waitedSeconds:number,held:readonly unknown[],availableMegabytes:number)=>{
 const queue=[{request:request("heavy",2048),arrivedAtMs:origin-waitedSeconds*1000,pid:2},{request:request("ensure",1839,true),arrivedAtMs:origin-1000,pid:4}] as never;
 return Object.fromEntries(evaluateHostCapacityV1(policy,host(availableMegabytes),held as never,queue,origin).decisions.map(row=>[row.id,row.verdict]));
};

test("a heavy waiter foreign memory keeps from draining is not overtaken once it aged",()=>{
 for(const waited of [policy.wait.agingMilliseconds/1000+1,400,1200,policy.wait.starvedMilliseconds!/1000-1])expect(decide(waited,grant(400),floor+1900),String(waited)).toEqual({heavy:"wait",ensure:"wait"});
});

test("a head the host cannot reach even if everything of ours ended reserves nothing, so it never idles the host: the gate reshapes it instead",()=>{
 for(const waited of [400,policy.wait.starvedMilliseconds!/1000-1,policy.wait.starvedMilliseconds!/1000])expect(decide(waited,grant(100),floor+1900).ensure,String(waited)).toBe("admit");
});

test("a small request still passes a waiter that foreign memory holds back while it is younger than the bypass time",()=>{
 expect(decide(policy.wait.bypassMilliseconds/1000-1,grant(400),floor+1900).ensure).toBe("admit");
});

test("on a host where nothing of ours runs the aged heavy waiter is admitted itself and nothing overtakes it",()=>{
 expect(decide(400,[],floor+1400)).toEqual({heavy:"admit",ensure:"wait"});
});

test("a later batch request of an explicit command is not held by it",()=>{
 const queue=[{request:request("heavy",2048),arrivedAtMs:origin-400_000,pid:2},{request:request("explicit",450),arrivedAtMs:origin-5000,pid:3}] as never;
 const verdicts=Object.fromEntries(evaluateHostCapacityV1(policy,host(floor+1400),grant(400),queue,origin).decisions.map(row=>[row.id,row.verdict]));
 expect(verdicts).toEqual({heavy:"wait",explicit:"admit"});
});
