/** 🪢️ Contract: a request that can only wait for the grant of an ancestor (the enclosing command that waits for it) is refused with a bilingual error instead of queueing for ever. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {formatHostCapacityErrorV1,hostAncestorDeadlockV1,hostAncestorOverrideV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";
import fixtureSchema from "./🧬️schema/🔣️.json";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const policy=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,budgetBasisPoints:fixture.policy.budgetBasisPoints},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:16000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10});
const control=(signal:AbortSignal=new AbortController().signal)=>({signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=(megabytes:number,label:string):HostRequestV1=>({id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:megabytes,label});
const options=(directory:string,asked:HostRequestV1,over:Partial<HostCapacityOptionsV1>={}):HostCapacityOptionsV1=>({directory,policy,request:asked,control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0}),...over});

test("the fixture follows its schema",()=>{expect(validateJsonSchemaSubset(fixtureSchema,fixture)).toEqual([]);});

for(const row of fixture.cases)test(`Law: ${row.name}`,()=>{
 expect(hostAncestorDeadlockV1(policy,{totalMegabytes:row.totalMegabytes,floorMegabytes:row.floorMegabytes,minimumMegabytes:row.minimumMegabytes,ancestors:row.ancestors,ancestorMegabytes:row.ancestorMegabytes})).toEqual({deadlocked:row.deadlocked,possibleMegabytes:row.possibleMegabytes});
 const waits=(row as {waitedMilliseconds?:number}).waitedMilliseconds??0,others=(row as {otherRunning?:number}).otherRunning??1;
 expect(hostAncestorOverrideV1(policy,{kin:row.ancestors,foreignRunning:others,waitedMilliseconds:waits,needMegabytes:row.minimumMegabytes,availableMegabytes:6803,soft:false,quiet:false,elastic:false})).toBe(row.override&&!row.deadlocked);
});

test("the build whose graph-plan waited 121 s on an idle host (6817 MB available, 512 MB held by the enclosing build, 2048 MB asked) is overridden, never refused",()=>{
 const asked={kin:1,foreignRunning:0,waitedMilliseconds:121000,needMegabytes:2048,availableMegabytes:6817,soft:false,quiet:false,elastic:false};
 expect(hostAncestorDeadlockV1(policy,{totalMegabytes:16384,floorMegabytes:3276,minimumMegabytes:2048,ancestors:1,ancestorMegabytes:512}).deadlocked).toBe(false);
 expect(hostAncestorOverrideV1({...policy,load:{...policy.load,overrideAfterMilliseconds:120000}},asked)).toBe(true);
 expect(hostAncestorOverrideV1({...policy,load:{...policy.load,overrideAfterMilliseconds:120000}},{...asked,waitedMilliseconds:119000})).toBe(false);
 expect(hostAncestorOverrideV1({...policy,load:{...policy.load,overrideAfterMilliseconds:120000}},{...asked,foreignRunning:1})).toBe(false);
 expect(hostAncestorOverrideV1({...policy,load:{...policy.load,overrideAfterMilliseconds:120000}},{...asked,availableMegabytes:1000})).toBe(false);
});

/** 🪢️ The graph service waits for its own plan beside its standing grant: both grants belong to one process, so only kin runs and nothing can free memory by waiting longer. */
test("the graph-plan of 6231 MB wanted and 1726 MB least, held back for 679 s beside the standing grant of its own service on an idle host (6759 MB available), is admitted at its least, never starved",()=>{
 const slow={...policy,load:{...policy.load,overrideAfterMilliseconds:120000}};
 const asked={kin:2,foreignRunning:0,waitedMilliseconds:679000,needMegabytes:1726,availableMegabytes:6759,soft:false,quiet:false,elastic:false};
 expect(hostAncestorOverrideV1(slow,asked)).toBe(true);
 expect(hostAncestorOverrideV1(slow,{...asked,waitedMilliseconds:119000})).toBe(false);
 expect(hostAncestorOverrideV1(slow,{...asked,foreignRunning:1})).toBe(false);
 expect(hostAncestorOverrideV1(slow,{...asked,needMegabytes:6231,availableMegabytes:1000})).toBe(false);
 expect(hostAncestorOverrideV1(slow,{...asked,kin:0})).toBe(false);
});

/** 🪢️ The enclosing grant uses its whole reservation (`resident`): memory the ancestor does not use is credited to the nested request (the nested-grant credit), so only a fully used reservation can leave too little. */
test("a request naming the grant it runs in is refused at once when that grant leaves too little, never queued behind it",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"anc-"));roots.push(directory);
 const outer=request(8000,"outer");
 const started=Date.now();
 await withHostCapacityV1(options(directory,outer),async()=>{
  await expect(withHostCapacityV1(options(directory,request(6553,"nested"),{parentGrant:outer.id,resident:async()=>8000}),async()=>undefined)).rejects.toThrow(/enclosing command outer holds 8000 MB.*wait for itself for ever/su);
 });
 expect(Date.now()-started).toBeLessThan(5000);
});

test("the grant of a parent process is found without being named, so a nested request in the process tree never waits for it",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"anc-"));roots.push(directory);
 await withHostCapacityV1(options(directory,request(8000,"outer")),async()=>{
  await expect(withHostCapacityV1(options(directory,request(6553,"nested"),{ppid:process.pid,resident:async()=>8000}),async()=>undefined)).rejects.toThrow(/enclosing command outer/u);
 });
});

test("an unrelated holder that is no ancestor is waited for, as before",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"anc-"));roots.push(directory);
 const abort=new AbortController();
 await withHostCapacityV1(options(directory,request(8000,"other")),async()=>{
  const waiting=withHostCapacityV1(options(directory,request(6553,"nested"),{control:control(abort.signal)}),async()=>undefined);
  const outcome=await Promise.race([waiting.then(()=>"admitted",error=>String(error.message)),new Promise<string>(done=>setTimeout(()=>done("still waiting"),400))]);
  abort.abort(new Error("stop"));await waiting.catch(()=>undefined);
  expect(outcome).toBe("still waiting");
 });
});

test("transient contention keeps a nested request that fits the reachable ceiling waiting, never refused as waiting for itself",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"anc-"));roots.push(directory);
 const abort=new AbortController();
 const eager=readHostCapacityPolicyV1({...policy,load:{...policy.load,overrideAfterMilliseconds:50}});
 await withHostCapacityV1(options(directory,request(1000,"outer")),async()=>{
  const waiting=withHostCapacityV1(options(directory,request(2048,"nested"),{policy:eager,parentGrant:"outer-grant",resident:async()=>1000,control:control(abort.signal),sample:async()=>({host:{...host(),availableMegabytes:0},swappedOutMegabytes:0})}),async()=>undefined);
  const outcome=await Promise.race([waiting.then(()=>"admitted",error=>String(error.message)),new Promise<string>(done=>setTimeout(()=>done("still waiting"),500))]);
  abort.abort(new Error("stop"));await waiting.catch(()=>undefined);
  expect(outcome).not.toMatch(/wait for itself/u);
 });
});

test("a nested request on an idle host whose spare memory stays below its need is admitted by override once only its ancestor runs, never refused as waiting for itself",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"anc-"));roots.push(directory);
 const eager=readHostCapacityPolicyV1({...policy,load:{...policy.load,overrideAfterMilliseconds:100}});
 const outer=request(512,"outer");
 await withHostCapacityV1(options(directory,outer),async()=>{
  let ran=false;
  await withHostCapacityV1(options(directory,request(2048,"nested"),{policy:eager,parentGrant:outer.id,resident:async()=>512,sample:async()=>({host:{...host(),availableMegabytes:3900},swappedOutMegabytes:0})}),async()=>{ran=true;});
  expect(ran).toBe(true);
 });
});

test("a request without ancestors that waits beside a grant of its own process is admitted at its least after the override time, never starved by its own service",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"anc-"));roots.push(directory);
 const eager=readHostCapacityPolicyV1({...policy,load:{...policy.load,overrideAfterMilliseconds:100}});
 await withHostCapacityV1(options(directory,request(1536,"standing")),async()=>{
  const asked={...request(6231,"graph-plan"),minimumMegabytes:1726};
  let ran=false;
  await withHostCapacityV1(options(directory,asked,{policy:eager,sample:async()=>({host:{...host(),availableMegabytes:1800},swappedOutMegabytes:0})}),async()=>{ran=true;});
  expect(ran).toBe(true);
 });
});

test("the refusal is bilingual and names the way out",()=>{
 const values={operation:"run",minimum:6553,holders:"outer",held:8000,possible:4288,seconds:3,needed:6553};
 expect(formatHostCapacityErrorV1("en","ancestorHolds",values)).toContain("repo capacity run --memory=6553");
 expect(formatHostCapacityErrorV1("de","ancestorHolds",values)).toContain("wartet selbst auf diesen Befehl");
 expect(formatHostCapacityErrorV1("en","nestedExceedsGrant",{operation:"graph-plan",minimum:6553,holders:"outer",granted:4500,free:4500,needed:6553})).toContain("never queues at the machine");
 expect(formatHostCapacityErrorV1("de","nestedExceedsGrant",{operation:"graph-plan",minimum:6553,holders:"outer",granted:4500,free:4500,needed:6553})).toContain("stellt sich nie am Rechner dahinter an");
});
