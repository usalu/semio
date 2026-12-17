/** 🪓️ Law test of the memory safety of the host warden (2026-12-06): the TypeScript law, the independent Python oracle and the stored expectation of every case agree, and the invariants hold on every case: managed work is terminated (never only suspended) at a danger ceiling, suspension never outlasts the brief limit under a guard ceiling, interactive and system services are never victims, the freed memory is bounded by what the cases need.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,type HostWardenDecisionV1,type HostWardenHostV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {applyHostMemorySafetyV1,decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import cases from "./🔣️.json";

const policy=HOST_WARDEN_POLICY_V1;
type CaseV1=(typeof cases.cases)[number];
const run=(entry:CaseV1)=>{
 const subjects=entry.subjects as unknown as readonly HostWardenSubjectV1[],pending=new Map(Object.entries((entry.input as {pending?:Record<string,number>}).pending??{}));
 const safety=decideHostMemorySafetyV1(policy,entry.host as unknown as HostWardenHostV1,subjects,{swapSustained:entry.input.swapSustained,pending,...(entry.input as {quietSeconds?:number}).quietSeconds===undefined?{}:{quietSeconds:(entry.input as {quietSeconds:number}).quietSeconds}}),applied=applyHostMemorySafetyV1(entry.decision as unknown as HostWardenDecisionV1,safety,subjects).decision;
 return JSON.parse(JSON.stringify({safety,applied:{level:applied.level,hold:applied.hold,trigger:applied.trigger,actions:applied.actions}}));
};
const oracle=(()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"--run",fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 if(done.exitCode!==0)throw Error(done.stderr.toString());
 return JSON.parse(done.stdout.toString()) as readonly unknown[];
})();

test("the law equals the independent oracle and the stored expectation, case by case",()=>{
 cases.cases.forEach((entry,index)=>{
  expect(run(entry),entry.name).toEqual(oracle[index] as never);
  expect(oracle[index],`stored expectation of ${entry.name}`).toEqual(entry.expect as never);
 });
});

test("invariant: at a danger ceiling managed work is terminated and nothing is suspended or resumed (a service still resumes)",()=>{
 for(const entry of cases.cases){
  const result=run(entry);
  if(result.safety.depth!==2)continue;
  expect(result.applied.level,entry.name).toBe("danger");
  expect(result.applied.hold).toBe(true);
  expect(result.applied.actions.filter((action:{action:string;id:string})=>action.action==="suspend"&&!result.safety.suspend.includes(action.id)||action.action==="resume"&&!(entry.subjects as readonly {id:string;service?:boolean}[]).find(subject=>subject.id===action.id)?.service),entry.name).toEqual([]);
 }
});

test("invariant: a subject suspended under a guard ceiling is relief and stays paused, whatever its age",()=>{
 const entry=cases.cases[1]!,result=run(entry);
 expect(result.safety.depth).toBe(1);
 expect(result.applied.level).toBe("guard");
 expect(result.applied.actions.some((action:{action:string;id:string})=>action.action==="cancel"&&(action.id==="p1"||action.id==="p2"))).toBe(false);
});

test("invariant: interactive services, system services and the pending are never victims; the stage and infrastructure go last",()=>{
 for(const entry of cases.cases){
  const protectedIds=new Set((entry.subjects as readonly {id:string;megabytes:number;service?:boolean;underService?:boolean;interactiveService?:boolean}[]).filter(subject=>subject.interactiveService===true||subject.service===true&&!(subject.underService===true&&subject.megabytes>=policy.memoryUnderServiceMinimumMegabytes)).map(subject=>subject.id)),ended=run(entry).safety.terminate.map((victim:{id:string})=>victim.id);
  for(const id of ended)expect(protectedIds.has(id),`${entry.name}: ${id}`).toBe(false);
 }
 const last=run(cases.cases[7]!).safety.terminate.map((victim:{id:string})=>victim.id);
 expect(last).toEqual(["p3"]);
 expect(run(cases.cases[8]!).safety.terminate).toEqual([]);
 expect(run(cases.cases[9]!).safety.terminate.length).toBe(policy.memoryTerminateMaximumPerTick);
});

test("the ceilings are defensible: guard below danger, danger leaves the interactive reserve and the measured healthy compressed memory (48 percent) untouched",()=>{
 expect(policy.memoryCompressedGuardBasisPoints).toBeGreaterThan(4800);
 for(const kind of["Compressed","Swap","Backing"] as const)expect(policy[`memory${kind}GuardBasisPoints`]).toBeLessThan(policy[`memory${kind}DangerBasisPoints`]);
 expect(policy.memorySwapDangerBasisPoints).toBeLessThanOrEqual(4000);
 expect(policy.memoryTerminateGraceMilliseconds).toBeLessThan(policy.memoryTerminateGiveUpMilliseconds);
});

test("invariant: a footprint below the victim floor, a run that waits for its admission and a compression our processes did not cause are never ended (a refused unadmitted run is, at the hard swap line whoever owns the swap); the largest consumers go first",()=>{
 const ended=(prefix:string):string[]=>run(cases.cases.find(entry=>entry.name.startsWith(prefix))!).safety.terminate.map((victim:{id:string})=>victim.id);
 expect(ended("danger: the largest build consumers")).toEqual(["p3"]);
 expect(ended("guard: a long suspended subject with a footprint")).toEqual([]);
 expect(ended("danger: a run that holds no admission")).toEqual(["p2"]);
 expect(run(cases.cases.find(entry=>entry.name.startsWith("calm: a compression our own"))!).safety.depth).toBe(0);
 expect(ended("danger: a compression our own processes caused")).toEqual(["p2"]);
 expect(ended("2026-12-10 07:15:")).toEqual(["s8949","s10166","s10587"]);
 expect(ended("2026-12-10 07:14:")).toEqual(["s8949"]);
 expect(ended("stale swap of the size of the memory")).toEqual([]);
 expect(ended("a script whose gate claim is still pending")).toEqual([]);
 for(const entry of cases.cases)for(const victim of run(entry).safety.terminate){
  const subject=(entry.subjects as readonly HostWardenSubjectV1[]).find(candidate=>candidate.id===victim.id)!;
  expect(subject.admission!==undefined&&subject.grantMegabytes===undefined&&subject.unadmitted!=="refused",`${entry.name}: ${victim.id} waits for its admission`).toBe(false);
  expect(Math.max(subject.megabytes,subject.nonresidentMegabytes??0,subject.stoppedFootprintMegabytes??0),`${entry.name}: ${victim.id} footprint`).toBeGreaterThanOrEqual(policy.memoryVictimMinimumMegabytes);
 }
});

test("invariant: the run 9 incident (three roots ended in one tick, one a 260 MB door) ends at most one root, spares the door and suspends a growing subject instead of ending it",()=>{
 const named=(prefix:string)=>run(cases.cases.find(entry=>entry.name.startsWith(prefix))!);
 expect(named("run 9 incident").safety.terminate.map((victim:{id:string})=>victim.id)).toEqual(["p95453"]);
 expect(named("danger: a ceiling with stale swap").safety.terminate.map((victim:{id:string})=>victim.id)).toEqual(["p95453"]);
 expect(named("danger: a ceiling with the compressed memory still growing").safety.terminate.map((victim:{id:string})=>victim.id)).toEqual(["p95453","p97064"]);
 const suspended=named("swap-churn suspends a growing subject");
 expect(suspended.safety.terminate).toEqual([]);
 expect(suspended.safety.suspend).toEqual(["p1"]);
 expect(suspended.applied.actions).toEqual([{action:"suspend",id:"p1",reason:"danger"}]);
 for(const entry of cases.cases)for(const victim of run(entry).safety.terminate)expect((entry.subjects as readonly HostWardenSubjectV1[]).find(subject=>subject.id===victim.id)!.megabytes,`${entry.name}: ${victim.id}`).toBeGreaterThanOrEqual(policy.memoryVictimTinyMegabytes);
 for(const entry of cases.cases){
  const host=entry.host as HostWardenHostV1,worsening=(host.compressedGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute||(host.swapGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute||host.pressure==="critical"&&host.availableMegabytes<Math.floor(host.totalMegabytes*policy.memoryLowAvailableBasisPoints/10000)&&entry.input.swapSustained&&(host.swapOutMegabytesPerSecond??0)>=policy.memoryChurnMegabytesPerSecond&&host.compressedOwnedMegabytes!=null&&host.compressedOwnedMegabytes*10000>=policy.memoryChurnManagedShareBasisPoints*((host.compressedMegabytes??0)+(host.swapUsedMegabytes??0)),result=run(entry).safety;
  if(result.depth===2&&!worsening)expect(result.terminate.length,entry.name).toBeLessThanOrEqual(1);
  expect(result.deficitMegabytes,entry.name).toBeLessThanOrEqual(Math.max(0,(entry.subjects as readonly HostWardenSubjectV1[]).reduce((sum,subject)=>sum+Math.max(subject.megabytes,subject.nonresidentMegabytes??0,subject.stoppedFootprintMegabytes??0),0)));
 }
});

test("critical sustained managed churn terminates enough granted work, including a stopped subject, without pausing",()=>{
 const entry=cases.cases.find(entry=>entry.name.startsWith("critical sustained swap recovers"))!,safety=run(entry).safety;
 expect(safety.terminate.map((row:{id:string})=>row.id)).toEqual(["p1","p2"]);
 expect(safety.suspend).toEqual([]);
 expect(safety.inFlightMegabytes).toBe(500);
});

test("the 03:25 sample starts managed recovery below the admission floor, with safe controls",()=>{
 const named=(name:string)=>run(cases.cases.find(entry=>entry.name===name)!).safety;
 const incident=named("incident 03:25 critical managed churn below admission floor");
 expect(incident.terminate.map((row:{id:string})=>row.id)).toEqual(["p1"]);
 expect(incident.suspend).toEqual([]);
 for(const name of ["incident 03:25 high available is not emergency","incident 03:25 foreign backing is not emergency","incident 03:25 stale swap is not emergency"])expect(named(name).terminate,name).toEqual([]);
});
