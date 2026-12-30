/** 🩹️ Contract: a verified worker publishes degraded readiness when native keeps failing, watches existing stages, and starts physical work when it can credit the exact predecessors. Native retries in the background and plain readiness returns after recovery.
 * @see ../🟦️.ts @see ../../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";
import launchCases from "./launch-admission.json" with {type:"json"};

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const CASE="Internal error: Case-sensitive host filesystem required for a directory partition (reference 21d6df69)";
function world(input:Readonly<{verified:boolean;healAfterNativeCalls:number;stopAfterSleeps:number;fresh?:boolean;fault?:string;launch?:typeof launchCases[number];varying?:boolean;changeAtMs?:number}>){
 const shared:{now:number;marker:boolean;state:ReadyLocalStateV1}={now:1_000_000,marker:true,state:{...emptyReadyStateV1(),readyMs:1,stages:Object.fromEntries(STAGES.map(stage=>[stage.name,{digest:"old",doneMs:1_000_000-1000}]))}},controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[],calls:string[]=[],nativeAt:number[]=[];
 const changed=()=>input.changeAtMs!==undefined&&shared.now>=1_000_000+input.changeAtMs;
 if(input.fresh===true){shared.state={...emptyReadyStateV1()};shared.marker=false;}
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)}),directory=mkdtempSync(join(tmpdir(),"ready-degraded-"));scratch.push(directory);
 let sleeps=0,flight=input.launch?.inflight??null;
 if(input.launch!==undefined){
  const native=digest.stages[0]!,attempts=input.launch.held?4:0;
  shared.state={...emptyReadyStateV1(),attempts,stages:input.launch.nativeProof==="missing"?{}:{native:{digest:input.launch.nativeProof==="current"?native.digest:"old",doneMs:shared.now-1}},failure:input.launch.held?{digest:digest.digest,stage:"native",stageDigest:native.digest,attempts,exit:1,code:"stage-failed",atMs:shared.now-1,nextAttemptMs:shared.now+1_800_000,tail:["native failure"]}:null};
  shared.marker=false;
 }
 const ports:ReadyPortsV1={
  server:false,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{sleeps++;shared.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,1));if(sleeps>=input.stopAfterSleeps||signal.aborted)controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},
  marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},
  repoPresent:()=>input.verified,human:()=>false,
  lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{
   const physicalStage=flight??stage.name;
   calls.push(physicalStage);
   if(physicalStage==="native")nativeAt.push(shared.now-1_000_000);
   if(input.launch!==undefined){flight=null;controller.abort();}
   const healed=changed()||calls.filter(name=>name==="native").length>input.healAfterNativeCalls,failing=stage.name==="native"&&!healed;
   return{exit:failing?1:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:shared.now,peakMegabytes:512,tail:failing?[input.fault??`error: could not compile \`semio-framework-repo-cli${input.varying?`-${calls.length}`:""}\``]:[]};
  },
  inflight:()=>flight??undefined,
  implementation:()=>changed()?"b":"a",
  status:{update:patch=>{updates.push(patch);}},say:()=>{},
 };
 return{ports,controller,updates,calls,nativeAt,clock:()=>shared.now};
}

for(const fixture of launchCases)test(fixture.name,async()=>{
 const database=new Database(":memory:");
 try{
  const actual=database.query(`WITH physical(position,name,credited) AS (
    VALUES (0,'native',?1='current'),(1,'repo-mcp',0),(2,'dependencies',0)
   )
   SELECT COALESCE(?2,(SELECT name FROM physical AS candidate
    WHERE NOT credited AND (NOT ?3 OR name='dependencies')
     AND NOT EXISTS (SELECT 1 FROM physical AS prior WHERE prior.position<candidate.position AND NOT prior.credited)
    ORDER BY position LIMIT 1)) AS stage`).get(fixture.nativeProof,fixture.inflight,Number(fixture.held)) as {stage:string|null};
  expect(actual.stage).toBe(fixture.expected);
 }finally{database.close();}
 const w=world({verified:true,healAfterNativeCalls:0,stopAfterSleeps:6,fresh:true,launch:fixture});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(fixture.expected===null?[]:[fixture.expected]);
 if(fixture.expected===null)expect(w.updates).toContainEqual(expect.objectContaining({state:"waiting",stage:"dependencies",nextAttemptMs:2_800_000}));
});

test("equal native failures wait longer than different ones and a change starts the next run at the next poll",async()=>{
 const changeAtMs=60*60_000,different=world({verified:true,healAfterNativeCalls:1000,stopAfterSleeps:80,varying:true}),equal=world({verified:true,healAfterNativeCalls:1000,stopAfterSleeps:80,changeAtMs});
 await runReadyV1(different.ports,different.controller.signal);
 await runReadyV1(equal.ports,equal.controller.signal);
 different.nativeAt.slice(1).forEach((at,index)=>expect(at-different.nativeAt[index]!).toBeLessThanOrEqual(22*60_000));
 expect(equal.nativeAt[3]!-equal.nativeAt[2]!).toBeGreaterThanOrEqual(40*60_000);
 const woken=equal.nativeAt.find(at=>at>=changeAtMs)!;
 expect(woken-changeAtMs).toBeLessThanOrEqual(2*60_000);
 expect(equal.updates.filter(update=>update.state==="ready"&&update.ready===true).at(-1)!.degraded).toBeNull();
});

test("native failing three times with a verified repo: degraded readiness is published and plain readiness returns when native heals",async()=>{
 const w=world({verified:true,healAfterNativeCalls:5,stopAfterSleeps:80,varying:true});
 await runReadyV1(w.ports,w.controller.signal);
 const degraded=w.updates.filter(update=>update.degraded!==undefined&&update.degraded!==null);
 expect(degraded.length).toBeGreaterThan(0);
 expect(degraded[0]!.degraded).toMatchObject({stage:"native",capabilitiesWithheld:["tools","cargo","run"],skippedStages:["repo-mcp","tools","workspace"]});
 expect(degraded[0]!.degraded!.en).toContain("tools, cargo");expect(degraded[0]!.degraded!.de).toContain("tools, cargo");
 expect(degraded.some(update=>update.ready===true&&update.refusal===null)).toBe(true);
 expect(w.calls.filter(name=>name==="native").length).toBeGreaterThanOrEqual(5);
 expect(w.calls.indexOf("dependencies")).toBeGreaterThan(w.calls.lastIndexOf("native"));
 const last=w.updates.filter(update=>update.state==="ready"&&update.ready===true).at(-1)!;
 expect(last.degraded).toBeNull();
 expect(w.calls).toContain("workspace");
});

test("without a verified installed repo a failing native stage never degrades",async()=>{
 const w=world({verified:false,healAfterNativeCalls:99,stopAfterSleeps:14});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.updates.some(update=>update.degraded!==undefined&&update.degraded!==null)).toBe(false);
 expect(w.updates.some(update=>update.ready===true&&update.state==="ready"&&update.refreshing!==true)).toBe(false);
});

test("a capability fault degrades at once on a worker that never completed, whose installed repo runs and whose state holds no stage record",async()=>{
 const w=world({verified:true,healAfterNativeCalls:99,stopAfterSleeps:30,fresh:true,fault:CASE});
 await runReadyV1(w.ports,w.controller.signal);
 const first=w.updates.find(update=>update.degraded!==undefined&&update.degraded!==null)!;
 expect(first.degraded).toMatchObject({stage:"native",attempts:1,capabilitiesWithheld:["tools","cargo","run"]});
 expect(first.degraded!.nextAttemptMs!-1_000_000).toBeGreaterThanOrEqual(1_800_000);
 expect(w.updates.some(update=>update.refusal?.code==="source-transient")).toBe(false);
 expect(w.calls.filter(name=>name==="native").length).toBeLessThanOrEqual(1+Math.ceil((w.clock()-1_000_000)/1_800_000));
});

for(const [name,broken,withheld] of [["sound probes",null,[]],["no installed packages","bun -e: error: Cannot find package 'typescript'",["graph","typecheck","test","run"]]] as const)
test(`a held native stage that never passed starts the stage that does not need it and serves what ${name} prove`,async()=>{
 const w=world({verified:true,healAfterNativeCalls:99,stopAfterSleeps:8,fresh:true});
 const hold={stage:"native",state:"held" as const,code:"held" as const,reason:"grant",en:"grant",de:"Berechtigung"};
 await runReadyV1({...w.ports,holds:()=>[hold],probes:()=>({repo:null,toolchain:null,dependencies:broken,workspace:null})},w.controller.signal);
 expect(w.calls).not.toContain("native");expect(w.calls).not.toContain("repo-mcp");
 expect(w.calls[0]).toBe("dependencies");
 const served=w.updates.filter(update=>update.ready===true);
 expect(served.length).toBeGreaterThan(0);
 for(const update of served)expect(update.degraded).toMatchObject({stage:"native",capabilitiesWithheld:withheld});
});

test("a held native stage with nothing proven waits not ready, and serves as soon as a probe passes",async()=>{
 const w=world({verified:true,healAfterNativeCalls:99,stopAfterSleeps:8,fresh:true});
 const hold={stage:"native",state:"held" as const,code:"held" as const,reason:"grant",en:"grant",de:"Berechtigung"},digest=await w.ports.digests();
 let answered:Record<string,string|null>|undefined;
 w.ports.state.write({...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>row.name!=="native").map(row=>[row.name,{digest:row.digest,doneMs:1}]))});
 await runReadyV1({...w.ports,holds:()=>[hold],probes:()=>{const now=answered;answered={repo:null,toolchain:null,dependencies:null,workspace:null};return now;}},w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.updates[0]).toMatchObject({state:"waiting",ready:false,refusal:{code:"stage-held"},degraded:{stage:"native",missing:null}});
 expect(w.updates.at(-1)).toMatchObject({state:"ready",ready:true,degraded:{capabilitiesWithheld:[]}});
});

test("a restarted held worker keeps what it offered until its probes answer",async()=>{
 const w=world({verified:true,healAfterNativeCalls:99,stopAfterSleeps:4,fresh:true});
 const hold={stage:"native",state:"held" as const,code:"held" as const,reason:"grant",en:"grant",de:"Berechtigung"},digest=await w.ports.digests();
 w.ports.state.write({...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>row.name!=="native").map(row=>[row.name,{digest:row.digest,doneMs:1}]))});
 await runReadyV1({...w.ports,holds:()=>[hold],probes:()=>undefined,offered:()=>["test","typecheck"]},w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.updates.length).toBeGreaterThan(0);
 for(const update of w.updates)expect(update).toMatchObject({ready:true,degraded:{capabilitiesWithheld:["graph","tools","doctor","leases","cache","cargo","clean","run"]}});
});
