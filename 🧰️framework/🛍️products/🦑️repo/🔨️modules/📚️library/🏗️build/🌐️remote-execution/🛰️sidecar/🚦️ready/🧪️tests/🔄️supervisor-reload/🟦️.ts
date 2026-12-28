import{expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readySupervisorReloadV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1}from"../../🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};

/** 🔄️ Contract: the supervisor reloads itself onto the code of the tree between two stages, once its difference has settled and not sooner than the declared interval after its own start; the verdicts equal an independent Python implementation, and the loop ends without running a stage, says why in its record and asks for the restart exit.
 * @see ../../🟦️.ts */
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}).stdout) as string[][];

test("the verdicts equal the declared vectors and an independent Python reading of the policy",()=>{
 const actions=cases.scenarios.map(scenario=>{
  let seen:Parameters<typeof readySupervisorReloadV1>[0]["seen"];
  return scenario.steps.map(step=>{const verdict=readySupervisorReloadV1({started:cases.started,current:step.current,seen,startedMs:cases.startedMs,nowMs:step.nowMs});seen=verdict.seen;return verdict.action;});
 });
 expect<readonly (readonly string[])[]>(actions).toEqual(cases.scenarios.map(scenario=>scenario.steps.map(step=>step.action)));
 expect(oracle).toEqual(actions);
});

test("the loop ends between two stages on settled new code, records the reason in its record and asks for the restart",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"ready-reload-"));
 try{
  const start=1_000_000;let now=start,state=emptyReadyStateV1() as ReadyLocalStateV1,reloads=0,flushes=0,turns=0;const records:Partial<ReadyStatusV1>[]=[],controller=new AbortController(),digest=readyDigestsV1({platform:"linux",hash:()=>"b".repeat(64)});
  const world=(current:string):ReadyPortsV1=>({
   server:false,now:()=>{turns++;if(turns>2000)controller.abort();return now+=20_000;},jitter:0,cores:4,
   sleep:async()=>{await new Promise<void>(done=>setTimeout(done,1));},
   digests:async()=>digest,
   state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
   marker:{exists:()=>false,write:()=>undefined},repoPresent:()=>true,human:()=>false,
   lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),
   memory:()=>({availableMegabytes:8192,ok:true}),
   run:async()=>({exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:1,tail:[]}),
   status:{update:patch=>{records.push(patch);},flush:()=>{flushes++;}},say:()=>undefined,
   supervisor:{started:"a",current:()=>current,startedMs:start-10*60_000,reload:()=>{reloads++;}},
  });
  await runReadyV1(world("a"),controller.signal);
  expect(reloads).toBe(0);
  await runReadyV1(world("b"),new AbortController().signal);
  expect(reloads).toBe(1);expect(flushes).toBe(1);
  const refusal=records.find(patch=>patch.refusal?.code==="supervisor-code-stale")?.refusal;
  expect(refusal?.en.length).toBeGreaterThan(20);expect(refusal?.de.length).toBeGreaterThan(20);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
