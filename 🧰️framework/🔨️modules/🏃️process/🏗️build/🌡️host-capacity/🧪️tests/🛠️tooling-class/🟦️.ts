import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostClassRuleV1,hostPriorityOrderV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,...fixture.policy}}),NOW=1_800_000_000_000;
const host=(total:number,available:number,grants:readonly HostGrantV1[]):HostSampleV1=>withUnmanagedHostV1({version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:null,openFiles:1000,openFilesMaximum:200000,attachedImages:null} as HostSampleV1,grants);
const grant=(megabytes:number,index:number):HostGrantV1=>({id:`grant-${index}`,operation:"build",jobs:1,cpu:0,reservedMegabytes:megabytes,admittedAtMs:NOW-3_600_000,observedMegabytes:megabytes,priority:"interactive",pid:100,startMs:1+index,bootAtMs:0});
const waiter=(id:string,priority:HostWaiterV1["request"]["priority"],megabytes:number,arrivedAtMs:number):HostWaiterV1=>({request:{id,operation:"test",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,queuedSinceMs:arrivedAtMs},arrivedAtMs,pid:1,startMs:1});
const outcome=(row:{verdict:string;reason:string}):string=>row.verdict==="admit"?"admit":row.reason;

test("the tooling class is served before batch, outranks the line, holds back the fleet like a build and a build never outranks it",()=>{
 expect(hostClassRuleV1("tooling")).toEqual({holdsBack:["speculative","lent"],raisesBarrier:true,headsLine:true,outranksLine:true});
 expect(hostClassRuleV1("batch").outranksLine).toBeUndefined();
 expect(hostPriorityOrderV1("tooling")).toBeLessThan(hostPriorityOrderV1("batch"));
 expect(hostPriorityOrderV1("tooling")).toBeLessThan(hostPriorityOrderV1("interactive"));
});

test("every case equals the Python oracle: an aged head of the line of any class and size never queues the later tooling request, which waits for memory only",()=>{
 const counts=new Map<string,number>();
 for(const row of fixture.cases){
  const ledger=row.grants.map(grant),old=NOW-400_000;
  const queue=[waiter("head",row.headClass as "batch",row.head,old),waiter("tooling","tooling",row.need,NOW-1000)];
  const decisions=evaluateHostCapacityV1(policy,host(row.totalMegabytes,row.availableMegabytes,ledger),ledger,queue,NOW).decisions;
  const got=outcome(decisions.find(each=>each.id==="tooling")!);
  expect(got,JSON.stringify(row)).toBe(row.tooling==="memory"&&got==="never"?"never":row.tooling);
  counts.set(got,(counts.get(got)??0)+1);
 }
 expect(counts.get("admit")??0).toBeGreaterThan(50);
 expect(counts.get("memory")??0).toBeGreaterThan(50);
 expect(counts.get("queue-order")??0).toBe(0);
});

test("a younger head of the line of an ordinary class still queues an equal later request that fits now, so the exemption is the class and nothing else (the fleet policy backfills it, see the host capacity backfill suites)",()=>{
 const ledger=[grant(3000,0)],sample=host(16384,9000,ledger);
 const later=(priority:"batch"|"tooling")=>evaluateHostCapacityV1(policy,sample,ledger,[waiter("head","batch",8637,NOW-30_000),waiter("later",priority,2048,NOW-1000)],NOW).decisions.find(row=>row.id==="later")!;
 expect(outcome(later("batch"))).toBe("queue-order");
 expect(outcome(later("tooling"))).toBe("admit");
});

test("the stored vectors are exactly what the independent Python oracle writes from the class table of the schema",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"--check"],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});
