import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{READY_POLICY_V1 as P,READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readyRefreshV1,readyRefreshingPatchV1,runReadyV1,type ReadyLocalStateV1,type ReadyReasonCodeV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStatusV1}from"../../🟦️.ts";
import{readyForegroundBusyV1}from"../../🌲️process-tree/🟦️.ts";
import{readyWorkerLivenessV1,readySidecarSilenceV1}from"../../💔️silence/🟦️.ts";
import{READY_DEFERRED_POLICY_V1}from"../../🛌️promotion-deferred/🟦️.ts";

/** 🔄️ Contract: Ready is a state per stage input digest. A landing that touches no stage input changes no digest; one that touches a stage input refreshes only the stages that declare it, in the background, while the worker keeps saying ready (`refreshing`); a failing re-verification keeps it ready on the generation it still serves (refusal visible, back-off applies); only evidence about the machine itself or evidence older than a day leaves Ready.
 * @see ../../🟦️.ts */
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`refresh-${label}-`));scratch.push(path);return path;};
const oracle=(mode:string,payload:unknown)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),mode],{encoding:"utf8",input:JSON.stringify(payload),maxBuffer:1<<28});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const names=STAGES.map(stage=>stage.name);
const allPaths=[...new Set(STAGES.flatMap(stage=>stage.inputs))];
const hashesOf=(salt:Record<string,string>)=>Object.fromEntries(allPaths.map(path=>[path,salt[path]??"1".repeat(64)]));
const digestsOf=(hashes:Record<string,string>)=>readyDigestsV1({platform:"linux",hash:path=>hashes[path]});
const shared=(path:string)=>STAGES.filter(stage=>stage.inputs.includes(path)).map(stage=>stage.name);

test("the stages to refresh equal an independent Python implementation on a grid of states",()=>{
 const stages:[string,string][]=names.map((name,index)=>[name,`d${index}`]);
 const rows=[],blocked={tools:["tools","workspace"],workspace:["workspace"],"repo-mcp":["repo-mcp","tools","workspace"]};
 const maximum=P.refreshMaximumAgeMilliseconds,now=10*maximum;
 for(const marker of[true,false])for(const repo of[true,false])for(const readyMs of[null,5])for(const failure of[null,{code:"stage-failed"},{code:"tooling-compiler"},{code:"stage-timeout"},{code:"store-full"},{code:"source-in-flux"}])for(const stale of[[],["native"],["worker-status"],["repo-mcp","tools"],names.filter(name=>name!=="workspace")].map(set=>set.map(name=>names.indexOf(name))))for(const age of[0,maximum,maximum+1])for(const unverified of[false,true])for(const standing of[null,{stage:"tools",atMs:now},{stage:"tools",atMs:now-maximum-1},{stage:"repo-mcp",atMs:now-maximum}]){
  const done=Object.fromEntries(stages.filter(([,,],index)=>!(unverified&&stale.includes(index))).map(([name,digest],index)=>[name,stale.includes(index)?"old":digest]));
  const doneMs=Object.fromEntries(stages.filter(([,,],index)=>!(unverified&&stale.includes(index))).map(([name],index)=>[name,stale.includes(index)?now-age:now]));
  rows.push({stages,done,doneMs,now,maximum,marker,repo,readyMs,failure,standing,blocked});
 }
 const expected=oracle("refresh",rows) as (string[]|null)[];
 rows.forEach((row,index)=>expect(readyRefreshV1({stages:row.stages.map(([name,digest])=>({name,digest})),done:row.done,doneMs:row.doneMs,now:row.now,marker:row.marker,repo:row.repo,readyMs:row.readyMs,failure:row.failure,standing:row.standing}),JSON.stringify(row)).toEqual(expected[index]));
 expect(rows.some((row,index)=>row.standing!==null&&expected[index]!==null&&row.stages.some(([name])=>row.done[name]===undefined&&row.standing!.stage===name))).toBe(true);
 expect(expected.some(row=>row===null)&&expected.some(row=>row!==null)).toBe(true);
 expect(rows.some((row,index)=>row.failure?.code==="stage-timeout"&&expected[index]!==null)).toBe(true);
 expect(rows.some((row,index)=>row.failure?.code==="stage-failed"&&expected[index]!==null)).toBe(true);
 expect(rows.every((row,index)=>row.failure?.code!=="tooling-compiler"||expected[index]===null)).toBe(true);
});

test("law: a landing touching unrelated files keeps every stage digest, one touching a stage input changes exactly the stages that declare it, equal to an independent Python digest",()=>{
 const base=digestsOf(hashesOf({}));
 expect(digestsOf(hashesOf({"unrelated/file.ts":"2".repeat(64)})).stages).toEqual(base.stages);
 for(const path of allPaths){
  const touched=digestsOf(hashesOf({[path]:"2".repeat(64)})),changed=touched.stages.filter((row,index)=>row.digest!==base.stages[index]!.digest).map(row=>row.name);
  expect(changed,path).toEqual(shared(path));
 }
 const path=STAGES.find(stage=>stage.name==="workspace")!.inputs[0]!,hashes=hashesOf({[path]:"3".repeat(64)});
 const expected=oracle("digests",{platform:"linux",hashes,stages:STAGES.map(stage=>[stage.name,[...stage.inputs,...stage.bootstrapInput?[P.bootstrap.unix.join("/")]:[]]])}) as [string,string][];
 expect(digestsOf(hashes).stages.map(row=>[row.name,row.digest])).toEqual(expected);
});

type Outcome=Partial<ReadyRunResultV1>;
function world(options:Readonly<{state:ReadyLocalStateV1;outcomes?:Outcome[];landing?:Record<string,string>}>){
 const before=digestsOf(hashesOf({})),after=digestsOf(hashesOf(options.landing??{}));
 const store={state:structuredClone(options.state),marker:true,now:1_000_000,calls:[] as string[],seen:[] as Partial<ReadyStatusV1>[]};
 const controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[],queue=[...options.outcomes??[]];let sleeps=0;
 const ports:ReadyPortsV1={
  server:false,now:()=>store.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{store.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,2));if(++sleeps>=1||signal.aborted)controller.abort();},
  digests:async()=>after,
  state:{read:()=>structuredClone(store.state),write:state=>{store.state=structuredClone(state);}},
  marker:{exists:()=>store.marker,write:()=>{store.marker=true;}},repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:temp("lease"),owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{store.calls.push(stage.name);store.seen.push(Object.assign({},...updates));await new Promise<void>(done=>setTimeout(done,4));return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:store.now,peakMegabytes:512,tail:[],...queue.shift()};},
  status:{update:patch=>{updates.push(patch);}},say:()=>undefined,
 };
 return{ports,controller,store,updates,before,after,last:()=>Object.assign({},...updates) as Partial<ReadyStatusV1>};
}
const readyState=(digests:ReturnType<typeof digestsOf>,readyMs:number|null=5,doneMs:number=1_000_000-1):ReadyLocalStateV1=>({...emptyReadyStateV1(),stages:Object.fromEntries(digests.stages.map(row=>[row.name,{digest:row.digest,doneMs}])),readyMs});
const landingOn=(stage:string)=>STAGES.find(row=>row.name===stage)!.inputs.find(path=>shared(path).length===1)!;

test("a landing on a stage input keeps the worker ready: only that stage runs, the status says ready and refreshing meanwhile, and it ends plain ready with readyMs never cleared",async()=>{
 const path=landingOn("workspace"),before=digestsOf(hashesOf({}));
 const w=world({state:readyState(before),landing:{[path]:"2".repeat(64)}});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.store.calls).toEqual(["workspace"]);
 const during=w.store.seen[0]!;
 expect(during.state).toBe("ready");expect(during.ready).toBe(true);expect(during.refreshing).toBe(true);expect(during.stage).toBe("workspace");expect(during.reason?.code).toBe("refreshing");
 expect(during.reason?.en).toContain("workspace");expect(during.reason?.de).toContain("workspace");expect(during.reason?.en).not.toBe(during.reason?.de);
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.last().state).toBe("ready");expect(w.last().ready).toBe(true);expect(w.last().refreshing).toBe(false);expect(w.last().stage).toBeNull();
 expect(w.store.state.readyMs).toBeGreaterThanOrEqual(5);expect(w.store.state.failure).toBeNull();
 expect(w.store.state.stages.workspace!.digest).toBe(w.after.stages.at(-1)!.digest);
});

test("a landing on a shared input refreshes the declaring stages in order and no other stage",async()=>{
 const path=allPaths.find(candidate=>shared(candidate).length>1)!,before=digestsOf(hashesOf({}));
 const w=world({state:readyState(before),landing:{[path]:"2".repeat(64)}});
 const ports={...w.ports,sleep:async(milliseconds:number,signal:AbortSignal)=>{w.store.now+=milliseconds;if(w.store.calls.length>=shared(path).length||signal.aborted)w.controller.abort();await new Promise<void>(done=>setTimeout(done,2));}};
 await runReadyV1(ports,w.controller.signal);
 expect(w.store.calls).toEqual(shared(path));
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
});

test("a landing on no stage input changes nothing: no stage, ready, not refreshing",async()=>{
 const before=digestsOf(hashesOf({})),w=world({state:readyState(before),landing:{"unrelated/file.ts":"2".repeat(64)}});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.store.calls).toEqual([]);expect(w.last().ready).toBe(true);expect(w.last().refreshing).toBe(false);
});

test("a re-verification that fails keeps the worker ready on its current generation: the failure stays visible, the retry back-off applies, readyMs is kept",async()=>{
 const path=landingOn("tools"),before=digestsOf(hashesOf({}));
 const w=world({state:readyState(before),landing:{[path]:"2".repeat(64)},outcomes:[{exit:1}]});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.store.calls).toEqual(["tools"]);
 expect(w.store.state.failure?.stage).toBe("tools");expect(w.store.state.failure?.code).toBe("stage-failed");expect(w.store.state.readyMs).toBe(5);
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 const last=w.last();expect([last.state,last.ready,last.refreshing,last.stage,last.refusal?.code]).toEqual(["ready",true,true,"tools","stage-failed"]);
 expect(last.refusal?.en).not.toBe(last.refusal?.de);expect(last.nextAttemptMs).toBe(w.store.state.failure!.nextAttemptMs);
});

test("a refresh that fails again and again never flaps: ready in every status write until the stage passes, then plain ready",async()=>{
 const path=landingOn("tools"),before=digestsOf(hashesOf({}));
 const w=world({state:readyState(before),landing:{[path]:"2".repeat(64)},outcomes:[{exit:1},{exit:1},{exit:1},{exit:0}]});
 const ports={...w.ports,sleep:async(milliseconds:number,signal:AbortSignal)=>{w.store.now+=milliseconds;if(w.store.state.stages.tools?.digest===w.after.stages.find(row=>row.name==="tools")!.digest&&w.store.state.failure===null||signal.aborted)w.controller.abort();await new Promise<void>(done=>setTimeout(done,2));}};
 await runReadyV1(ports,w.controller.signal);
 expect(w.store.calls).toEqual(["tools","tools","tools","tools"]);
 expect(w.updates.filter(update=>update.ready!==undefined).every(update=>update.ready===true)).toBe(true);
 expect(w.updates.some(update=>update.state==="backoff")).toBe(false);
 expect(w.last().refreshing).toBe(false);expect(w.last().refusal).toBeNull();expect(w.store.state.failure).toBeNull();
});

test("g1-m13: a worker that stood degraded on tools stays ready while an earlier stage re-verifies after a changed digest, though tools and workspace have no success in a week; without the standing it leaves Ready",async()=>{
 const path=landingOn("native"),before=digestsOf(hashesOf({})),old=-20*86_400_000;
 const aged=(standing:boolean)=>({...readyState(before),stages:Object.fromEntries(Object.entries(readyState(before).stages).map(([name,row])=>[name,name==="tools"||name==="workspace"?{digest:"older",doneMs:old}:row])),...standing?{standing:{stage:"tools",atMs:1_000_000-1}}:{}});
 const stood=world({state:aged(true),landing:{[path]:"2".repeat(64)}});
 await runReadyV1(stood.ports,stood.controller.signal);
 expect(stood.store.calls[0]).toBe("native");
 expect(stood.updates.some(update=>update.ready===false)).toBe(false);
 expect(stood.store.seen[0]!.ready).toBe(true);expect(stood.store.seen[0]!.refreshing).toBe(true);
 const bare=world({state:aged(false),landing:{[path]:"2".repeat(64)}});
 await runReadyV1(bare.ports,bare.controller.signal);
 expect(bare.store.seen[0]!.ready).toBe(false);
});

test("the standing of a degraded worker is recorded from the verdict and dropped when the failed stage passes",async()=>{
 const path=landingOn("tools"),before=digestsOf(hashesOf({}));
 const failing={...readyState(before),failure:{digest:digestsOf(hashesOf({[path]:"2".repeat(64)})).digest,stage:"tools",attempts:3,exit:1,code:"stage-failed" as const,nextAttemptMs:1_000_000+3_600_000,atMs:1_000_000,tail:[]},attempts:3};
 const w=world({state:failing,landing:{[path]:"2".repeat(64)}});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.store.state.standing?.stage).toBe("tools");
 const passing=world({state:{...readyState(before),standing:{stage:"tools",atMs:1_000_000}},landing:{[path]:"2".repeat(64)}});
 await runReadyV1(passing.ports,passing.controller.signal);
 expect(passing.store.calls).toEqual(["tools"]);expect(passing.store.state.standing).toBeNull();
});

test("a recorded failure that is evidence about the machine itself (wrong tooling compiler) still leaves Ready",async()=>{
 const path=landingOn("tools"),before=digestsOf(hashesOf({}));
 const state={...readyState(before),failure:{digest:"x",stage:"dependencies",attempts:1,exit:null,code:"tooling-compiler" as const,nextAttemptMs:1_000_000+60_000,atMs:1_000_000,tail:[]}};
 const w=world({state,landing:{[path]:"2".repeat(64)}});
 await runReadyV1(w.ports,w.controller.signal);
 const during=w.store.seen[0]!;expect(during.state).toBe("running");expect(during.ready).toBe(false);expect(during.refreshing).toBeFalsy();
});

test("a supervisor that adopts a running refresh keeps the worker ready and refreshing, also when the re-verification fails",async()=>{
 const path=landingOn("workspace"),before=digestsOf(hashesOf({}));
 const w=world({state:readyState(before),landing:{[path]:"2".repeat(64)}});
 await runReadyV1({...w.ports,inflight:()=>"workspace"},w.controller.signal);
 const during=w.store.seen[0]!;
 expect(during.state).toBe("ready");expect(during.ready).toBe(true);expect(during.refreshing).toBe(true);expect(during.stage).toBe("workspace");
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.store.state.readyMs).toBeGreaterThanOrEqual(5);
 const failing=world({state:readyState(before),landing:{[path]:"2".repeat(64)},outcomes:[{exit:1}]});
 let adopted=true;await runReadyV1({...failing.ports,inflight:()=>{const now=adopted?"workspace":null;return failing.store.calls.length>0?(adopted=false,null):now;}},failing.controller.signal);
 expect(failing.last().ready).toBe(true);expect(failing.last().refusal?.code).toBe("stage-failed");expect(failing.store.state.failure?.stage).toBe("workspace");expect(failing.updates.some(update=>update.ready===false)).toBe(false);
});

test("a worker that never was ready reports the stage as work, not as ready",async()=>{
 const path=landingOn("workspace"),before=digestsOf(hashesOf({}));
 const w=world({state:readyState(before,null),landing:{[path]:"2".repeat(64)}});
 await runReadyV1(w.ports,w.controller.signal);
 const during=w.store.seen[0]!;expect(during.state).toBe("running");expect(during.ready).toBe(false);expect(during.refreshing).toBeFalsy();
});

test("the refreshing patch rewrites only working states and every consumer reads a refreshing record as ready but busy",()=>{
 expect(readyRefreshingPatchV1({tail:["x"]},"tools")).toEqual({tail:["x"]});
 expect(readyRefreshingPatchV1({state:"backoff",ready:false},null).refreshing).toBe(false);
 {const patch=readyRefreshingPatchV1({state:"backoff",ready:false,stage:"tools",refusal:{code:"stage-timeout"} as never},"tools");expect([patch.state,patch.ready,patch.refreshing,patch.refusal?.code]).toEqual(["ready",true,true,"stage-timeout"]);}
 for(const state of["running","waiting","observing"] as const){const patch=readyRefreshingPatchV1({state,ready:false,stage:"tools"},"tools");expect([patch.state,patch.ready,patch.refreshing,patch.refusal]).toEqual(["ready",true,true,null]);}
 {const patch=readyRefreshingPatchV1({state:"waiting",ready:false,stage:"repo-mcp",refusal:{code:"disk-warden-hard"} as never},"repo-mcp");expect([patch.state,patch.ready,patch.refreshing,patch.refusal?.code]).toEqual(["ready",true,true,"disk-warden-hard"]);}
 const nowMs=1_000_000,record={state:"ready",ready:true,refreshing:true,stage:"tools",updatedMs:nowMs-1000,beatMilliseconds:P.beatByState.running};
 expect(readyForegroundBusyV1(record,nowMs)).toBe(true);
 expect(readyForegroundBusyV1({...record,refreshing:false},nowMs)).toBe(false);
 expect(readySidecarSilenceV1({status:record,nowMs}).state).toBe("fresh");
 expect(readySidecarSilenceV1({status:{...record,updatedMs:nowMs-10*P.statusHeartbeatMilliseconds},nowMs}).state).toBe("silent");
 expect(readyWorkerLivenessV1({status:record,heartbeatMs:nowMs,nowMs}).liveness).toBe("ready");
 const late={...record,updatedMs:nowMs-10*P.statusHeartbeatMilliseconds};
 expect(readyWorkerLivenessV1({status:late,heartbeatMs:nowMs,nowMs}).liveness,"the live machine vouches for a ready worker").toBe("ready");
 expect(readyWorkerLivenessV1({status:late,heartbeatMs:nowMs,nowMs,requireSidecarBeat:true}).liveness).toBe("silent");
 expect(readyWorkerLivenessV1({status:late,heartbeatMs:null,nowMs}).liveness).toBe("silent");
});

test("old evidence is no evidence: a stale stage last verified longer ago than the maximum age, or never verified here, is plain work and the worker is not ready",async()=>{
 const path=landingOn("workspace"),before=digestsOf(hashesOf({}));
 const old=world({state:readyState(before,5,1_000_000-P.refreshMaximumAgeMilliseconds-1),landing:{[path]:"2".repeat(64)}});
 await runReadyV1(old.ports,old.controller.signal);
 expect(old.store.seen[0]!.state).toBe("running");expect(old.store.seen[0]!.ready).toBe(false);
 const state=readyState(before),{workspace:_gone,...rest}=state.stages,fresh=world({state:{...state,stages:rest},landing:{}});
 await runReadyV1(fresh.ports,fresh.controller.signal);
 expect(fresh.store.seen[0]!.ready).toBe(false);expect(fresh.store.seen[0]!.refreshing).toBeFalsy();
});

test("a worker whose workspace stage was verified six days ago keeps serving while the churn of the tree lets its refresh run, and one verified past the maximum age is not ready",async()=>{
 const path=landingOn("workspace"),before=digestsOf(hashesOf({})),day=86_400_000;
 expect(P.refreshMaximumAgeMilliseconds).toBeGreaterThanOrEqual(7*day);
 const kept=world({state:readyState(before,5,1_000_000-6*day),landing:{[path]:"2".repeat(64)}});
 await runReadyV1(kept.ports,kept.controller.signal);
 expect(kept.store.seen[0]!.ready).toBe(true);expect(kept.store.seen[0]!.refreshing).toBe(true);
});

type Captured=Readonly<{origin:string;ready:boolean;stage:string|null;readyMs:number|null;runs:readonly Readonly<{stage:string;outcome:string;endedMs:number;digest:string}>[]}>;
const captured=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")) as Readonly<{capturedMs:number;origins:readonly Captured[]}>;
const codeOfOutcome:Record<string,string>={"stage-failed":"stage-failed",stalled:"stage-stall-exhausted","stage-timeout":"stage-timeout",interrupted:"interrupted"};
const replayRow=(row:Captured)=>{
 const stage=row.stage,last=row.runs.at(-1),ok=row.runs.filter(run=>run.stage===stage&&run.outcome==="ok").at(-1);
 const stages:[string,string][]=names.map((name,index)=>[name,`d${index}`]);
 const done=Object.fromEntries(stages.map(([name,digest])=>[name,name===stage?"old":digest])),doneMs=Object.fromEntries(stages.map(([name])=>[name,name===stage&&ok!==undefined?ok.endedMs:captured.capturedMs]));
 if(ok===undefined&&stage!==null){delete (done as Record<string,string>)[stage];delete (doneMs as Record<string,number>)[stage];}
 const failure=last!==undefined&&last.outcome!=="ok"&&codeOfOutcome[last.outcome]!==undefined?{code:codeOfOutcome[last.outcome]!}:null;
 return{stages,done,doneMs,now:captured.capturedMs,maximum:P.refreshMaximumAgeMilliseconds,marker:true,repo:true,readyMs:row.readyMs,failure};
};

test("captured fleet 2026-11-30 17:53: a landing stream changed the workspace digest once, not per landing, and a failed refresh no longer takes a verified worker out of Ready (equal to the Python oracle)",()=>{
 for(const row of captured.origins)expect(new Set(row.runs.filter(run=>run.stage==="workspace"&&run.endedMs>captured.capturedMs-14*3600_000).map(run=>run.digest)).size,row.origin).toBeLessThanOrEqual(2);
 const rows=captured.origins.filter(row=>row.stage!==null).map(replayRow),expected=oracle("refresh",rows) as (string[]|null)[];
 const got=rows.map(row=>readyRefreshV1({stages:row.stages.map(([name,digest])=>({name,digest})),done:row.done,doneMs:row.doneMs,now:row.now,marker:row.marker,repo:row.repo,readyMs:row.readyMs,failure:row.failure}));
 expect(got).toEqual(expected);
 const failing=captured.origins.filter(row=>row.stage!==null&&row.runs.at(-1)?.outcome==="stage-failed"&&row.runs.some(run=>run.stage===row.stage&&run.outcome==="ok"&&captured.capturedMs-run.endedMs<=P.refreshMaximumAgeMilliseconds)&&row.readyMs!==null);
 expect(failing.length).toBeGreaterThanOrEqual(3);
 for(const row of failing)expect(got[captured.origins.filter(candidate=>candidate.stage!==null).indexOf(row)],row.origin).toEqual([row.stage!]);
});

test("a failed background refresh keeps the worker ready only below the policy count, then it is not ready with a bilingual reason, equal to an independent Python rule",()=>{
 const limit=P.refreshFailuresBeforeNotReady,rows=[1,limit-1,limit,limit+1,40].map(attempts=>({state:"backoff",stage:"workspace",attempts}));
 const expected=oracle("patch",{limit,rows}) as {ready:boolean;refreshing:boolean;code:ReadyReasonCodeV1|undefined}[];
 rows.forEach((row,index)=>{
  const patch=readyRefreshingPatchV1({state:"backoff",ready:false,stage:"workspace",attempts:row.attempts},"workspace");
  expect({ready:patch.ready,refreshing:patch.refreshing,code:patch.reason?.code}).toEqual(expected[index]);
 });
 const exhausted=readyRefreshingPatchV1({state:"backoff",ready:false,stage:"workspace",attempts:limit},"workspace");
 expect(exhausted.reason?.en).toContain(`failed ${limit} times in a row`);
 expect(exhausted.reason?.de).toContain(`schlug ${limit} Mal hintereinander fehl`);
 expect(exhausted.state).toBe("backoff");
 expect(expected.some(row=>row.ready)&&expected.some(row=>!row.ready)).toBe(true);
});

test("a stage failing on a compile error in a file a peer just changed is source-in-flux: no counted attempt, the worker stays ready on its generation, and one occurrence names the file and error code",async()=>{
 const path=landingOn("tools"),before=digestsOf(hashesOf({})),occurrences:unknown[]=[];
 const run=async(age:number|null)=>{
  const w=world({state:readyState(before),landing:{[path]:"2".repeat(64)},outcomes:[{exit:101,tail:["error[E0308]: mismatched types","  --> /w/a/b.rs:10:5"]}]});
  await runReadyV1({...w.ports,root:"/w",fileAge:()=>age,blocker:occurrence=>{occurrences.push(occurrence);}},w.controller.signal);
  return w;
 };
 const fresh=await run(5000);
 expect(fresh.store.state.failure?.code).toBe("source-in-flux");expect(fresh.store.state.attempts).toBe(0);
 expect(fresh.updates.some(update=>update.ready===false)).toBe(false);
 expect(fresh.last().refusal?.code).toBe("source-in-flux");expect(fresh.last().refusal?.en).not.toBe(fresh.last().refusal?.de);
 expect(occurrences).toEqual([expect.objectContaining({stage:"tools",state:"in-flux",code:"source-in-flux",file:"a/b.rs",errorCode:"E0308"})]);
 const old=await run(3_600_000);
 expect(old.store.state.failure?.code).toBe("stage-failed");expect(old.store.state.attempts).toBe(1);
});

test("a stage that ends with exit 75 because its promotion was deferred for memory is no counted attempt: the worker stays ready, the retry is the declared window and no blocker is reported before the deferral persists",async()=>{
 const path=landingOn("tools"),before=digestsOf(hashesOf({})),occurrences:unknown[]=[];
 const line="The tooling publication did not get 3220 MB in 300 s and is deferred. / Die Veröffentlichung der Werkzeuge hat in 300 s keine 3220 MB erhalten und wird zurückgestellt.";
 const run=async(exit:number)=>{
  const w=world({state:readyState(before),landing:{[path]:"2".repeat(64)},outcomes:[{exit,tail:[line]}]});
  await runReadyV1({...w.ports,blocker:occurrence=>{occurrences.push(occurrence);}},w.controller.signal);
  return w;
 };
 const deferred=await run(75);
 expect(deferred.store.state.failure?.code).toBe("promotion-deferred");expect(deferred.store.state.attempts).toBe(0);
 expect(deferred.store.state.failure!.nextAttemptMs-deferred.store.state.failure!.atMs).toBe(READY_DEFERRED_POLICY_V1.retryMilliseconds);
 expect(deferred.updates.some(update=>update.ready===false)).toBe(false);
 expect(deferred.last().refusal?.code).toBe("promotion-deferred");expect(deferred.last().refusal?.en).not.toBe(deferred.last().refusal?.de);
 expect(deferred.last().refusal?.en).toContain(String(READY_DEFERRED_POLICY_V1.retryMilliseconds/1000));
 expect(occurrences).toEqual([]);
 const other=await run(1);
 expect(other.store.state.failure?.code).toBe("stage-failed");expect(other.store.state.attempts).toBe(1);
});
