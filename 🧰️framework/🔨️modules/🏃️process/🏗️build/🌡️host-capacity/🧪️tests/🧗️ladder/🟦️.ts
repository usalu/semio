/** 🧗️ Contract: the machine serves four classes in order (critical, interactive, batch, speculative); a speculative request runs only beside what every other class waits for; a heavy request is admitted whole or queued, never beside another heavy grant; a waiting critical or interactive request takes speculative grants back (cancel for memory, pause for cores, youngest first, bounded); a resident service is charged what it holds once its build is over. Every verdict equals the independent Python oracle and follows the schema.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../🧗️ladder/🟦️.ts
 * @see ../../🧗️ladder/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {hostVictimRankV1} from "../../⛓️hold-and-wait/🟦️.ts";
import {chargedHostMegabytesV1,evaluateHostCapacityV1,hostHeavyWaiterV1,hostLadderClassV1,planHostClassPreemptionV1,readHostCapacityPolicyV1,resumeHostClassPauseV1,withUnmanagedHostV1,type HostDecisionV1,type HostGrantV1,type HostLadderClassV1,type HostLadderFactsV1,type HostLadderResumeV1,type HostLadderVerdictV1,type HostReasonV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import ladderSchema from "../../🧗️ladder/🧬️schema/🔣️.json";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json";

const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
/** 🧗️ What one request of a scenario got: admitted with its grant, or the reason it waits. */
type ScenarioV1=Readonly<{verdict:"admit"|"wait";jobs?:number;reservedMegabytes?:number;reason?:HostReasonV1}>;
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {classes:(HostLadderClassV1|null)[];victimRank:number[];preempt:HostLadderVerdictV1[];withoutRule:HostLadderVerdictV1;resume:HostLadderResumeV1[];serving:number[];heavy:boolean[];scenarios:Record<string,ScenarioV1>[]};})();
const {lightLane:_lane,...whole}=(buildPolicy as unknown as {hostCapacity:{wait:{farHeadBasisPoints:number;farHeadMilliseconds:number};lightLane:unknown}}).hostCapacity,{farHeadBasisPoints:_far,farHeadMilliseconds:_farEnd,...strictWait}=whole.wait,shipped={...whole,wait:strictWait},policy=readHostCapacityPolicyV1(shipped),now=1000000000;
const rule=policy.wait.classPreempt!,serving=policy.memory.serving!;
const check=(name:string,value:unknown,label:string)=>expect(validateJsonSchemaSubset({definitions:ladderSchema.definitions,$ref:`#/definitions/${name}`},value),label).toEqual([]);

test("the stored priorities map onto the four classes of the ladder, lent and unknown names onto none",()=>{
 fixture.classes.forEach((row,at)=>{expect(hostLadderClassV1(row.priority)??null,row.priority).toBe(expected.classes[at]!);expect(row.expect).toBe(expected.classes[at]!);});
});

test("the preemption plan equals the independent Python oracle on every case, and its facts and verdict follow the schema",()=>{
 fixture.preempt.forEach((row,at)=>{
  check("Facts",row.facts,row.name);
  const verdict=planHostClassPreemptionV1(rule,row.facts as HostLadderFactsV1);
  expect(verdict,row.name).toEqual(expected.preempt[at]!);
  check("Verdict",verdict,row.name);
 });
 expect(planHostClassPreemptionV1(undefined,fixture.withoutRule.facts as HostLadderFactsV1)).toEqual(expected.withoutRule);
});

test("a stop is only ever chosen for cores and a class below the waiter is the only one touched",()=>{
 for(const row of fixture.preempt){
  const verdict=planHostClassPreemptionV1(rule,row.facts as HostLadderFactsV1);
  if(verdict.kind!=="preempt")continue;
  const shortage=Math.max(0,row.facts.needMegabytes-row.facts.spareMegabytes);
  for(const victim of verdict.victims){
   expect(row.facts.grants.find(grant=>grant.id===victim.id)!.class,row.name).toBe("speculative");
   if(victim.action==="pause")expect(row.facts.grants.find(grant=>grant.id===victim.id)!.pausable,row.name).toBe(true);
  }
  if(shortage>0)expect(verdict.victims.every(victim=>victim.action==="cancel"),row.name).toBe(true);
  expect(verdict.victims.length).toBeLessThanOrEqual(rule.victimLimit);
 }
});

test("a pause ends when its waiter was served and at the limit at the latest, as the oracle says",()=>{
 fixture.resume.forEach((row,at)=>{const verdict=resumeHostClassPauseV1(rule,row.facts);expect(verdict,row.name).toEqual(expected.resume[at]!);check("ResumeVerdict",verdict,row.name);check("ResumeFacts",row.facts,row.name);});
});

const service=(row:typeof fixture.serving[number]["grant"]):HostGrantV1=>({id:"service0001",operation:"interactive-service",jobs:1,cpu:1,reservedMegabytes:row.reserved,admittedAtMs:0,observedMegabytes:"observed" in row?row.observed??null:null,pid:1,startMs:1,bootAtMs:0,retainReservation:true,priority:"interactive",...("servingSinceMs" in row)?{servingSinceMs:row.servingSinceMs}:{},...("rebuildBookedAtMs" in row)?{rebuildBookedAtMs:(row as {rebuildBookedAtMs:number}).rebuildBookedAtMs}:{}});
test("a resident service is charged what it holds once its build is over: the ledger charge equals the independent Python oracle",()=>{
 fixture.serving.forEach((row,at)=>{expect(chargedHostMegabytesV1(policy,service(row.grant),row.grant.nowMs),row.name).toBe(expected.serving[at]!);});
 expect(expected.serving[0]).toBe(1125);expect(expected.serving.slice(-2)).toEqual([257,750]);
});

test("the heavy rule equals the independent Python oracle: whole need above the share of the bookable memory",()=>{
 fixture.heavy.forEach((row,at)=>{
  const request={id:"request0001",operation:"operation" in row.request?row.request.operation as string:"build",priority:"priority" in row.request?row.request.priority as "lent":"batch",minimumJobs:1,preferredJobs:row.request.preferredJobs,fixedMegabytes:row.request.fixed,perJobMegabytes:row.request.perJob,cpuPerJob:1,...("label" in row.request)?{label:row.request.label as string}:{}} as HostRequestV1;
  expect(hostHeavyWaiterV1(policy,row.cap,{request,...("upgrade" in row)?{upgrade:true}:{}},"reachable" in row?row.reachable:Infinity),row.name).toBe(expected.heavy[at]!);
 });
});

const play=(row:typeof fixture.scenarios[number])=>{
 const {heavyBasisPoints:_h,...bare}=shipped.wait,tuned=readHostCapacityPolicyV1("withoutHeavy" in row?{...shipped,wait:bare}:shipped);
 const grants=(("grants" in row?row.grants:[]) as readonly {id:string;reserved:number;observed:number;ageSeconds:number;heavy?:boolean}[]);
 const ledger:HostGrantV1[]=grants.map(each=>({id:each.id,operation:"build",jobs:1,cpu:1,reservedMegabytes:each.reserved,admittedAtMs:now-each.ageSeconds*1000,observedMegabytes:each.observed,priority:"interactive",pid:1,startMs:1,bootAtMs:0,...each.heavy===true?{heavy:true}:{}}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.total,availableMegabytes:row.available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue:HostWaiterV1[]=row.waiters.map((each,at)=>({request:{id:each.id,operation:"build",priority:(each.class==="critical"?"top":each.class) as "batch",minimumJobs:("minimumJobs" in each?each.minimumJobs:1) as number,preferredJobs:("preferredJobs" in each?each.preferredJobs:1) as number,fixedMegabytes:each.fixed,perJobMegabytes:("perJob" in each?each.perJob:0) as number,cpuPerJob:1},arrivedAtMs:now-1000+at,pid:1,startMs:1}));
 const evaluation=evaluateHostCapacityV1(tuned,host,ledger,queue,now);
 const outcome=(decision:HostDecisionV1):ScenarioV1=>decision.verdict==="admit"?{verdict:"admit",jobs:decision.jobs,reservedMegabytes:decision.reservedMegabytes}:{verdict:"wait",reason:decision.reason};
 return Object.fromEntries(evaluation.decisions.map(decision=>[decision.id,outcome(decision)]));
};

test("every scenario of the decision (speculative deferral, heavy exclusion, the live stalls) equals the independent Python oracle",()=>{
 fixture.scenarios.forEach((row,at)=>{expect(play(row),row.name).toEqual(expected.scenarios[at]!);});
});

test("the live stalls: a speculative request never starts ahead of work that waits for its memory, and two heavy builds never hold half of the host each",()=>{
 const byName=(prefix:string)=>play(fixture.scenarios.find(row=>row.name.startsWith(prefix))!);
 expect(byName("A:")["spec0000001"]).toMatchObject({verdict:"wait",reason:"queue-order"});
 expect(byName("A:")["inter000001"]).toMatchObject({verdict:"admit"});
 expect(byName("E:")["heavy000001"]).toMatchObject({verdict:"admit",jobs:2});
 expect(byName("E:")["heavy000002"]).toMatchObject({verdict:"wait",reason:"queue-order"});
 expect(byName("F:")["heavy000002"]).toMatchObject({verdict:"wait",reason:"memory"});
 expect(byName("G:")["heavy000002"]).toMatchObject({verdict:"wait",reason:"queue-order"});
 expect(byName("G:")["small000001"]).toMatchObject({verdict:"admit"});
 expect(byName("H:")["heavy000002"]).toMatchObject({verdict:"admit",jobs:2});
 expect(byName("I:")["cargo0000001"]).toMatchObject({verdict:"admit"});
});

test("hold-and-wait takes speculative grants back first, then batch, then every other class, like the oracle",()=>{
 fixture.victimRank.forEach((row,at)=>{
  const grant={priority:(row.priority??undefined) as HostGrantV1["priority"],operation:row.operation};
  expect(hostVictimRankV1(grant),row.operation).toBe(expected.victimRank[at]!);
  expect(expected.victimRank[at],row.operation).toBe(row.expect);
 });
});
