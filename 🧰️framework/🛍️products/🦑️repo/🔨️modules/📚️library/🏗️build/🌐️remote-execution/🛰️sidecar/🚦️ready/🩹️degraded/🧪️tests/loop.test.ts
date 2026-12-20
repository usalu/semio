/** 🩹️ Contract: the readiness loop of a worker whose native stage keeps failing but whose installed `repo` is verified publishes ready with a typed `degraded` record after the third failure, still runs the stages that do not wait for native, retries native in the background and publishes plain ready again when native succeeds.
 * @see ../🟦️.ts @see ../../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const CASE="Internal error: Case-sensitive host filesystem required for a directory partition (reference 21d6df69)";
function world(input:Readonly<{verified:boolean;healAfterNativeCalls:number;stopAfterSleeps:number;fresh?:boolean;fault?:string}>){
 const shared:{now:number;marker:boolean;state:ReadyLocalStateV1}={now:1_000_000,marker:true,state:{...emptyReadyStateV1(),readyMs:1,stages:Object.fromEntries(STAGES.map(stage=>[stage.name,{digest:"old",doneMs:1_000_000-1000}]))}},controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[],calls:string[]=[];
 if(input.fresh===true){shared.state={...emptyReadyStateV1()};shared.marker=false;}
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)}),directory=mkdtempSync(join(tmpdir(),"ready-degraded-"));scratch.push(directory);
 let sleeps=0;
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
   calls.push(stage.name);
   const healed=calls.filter(name=>name==="native").length>input.healAfterNativeCalls,failing=stage.name==="native"&&!healed;
   return{exit:failing?1:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:shared.now,peakMegabytes:512,tail:failing?[input.fault??"error: could not compile `semio-framework-repo-cli`"]:[]};
  },
  status:{update:patch=>{updates.push(patch);}},say:()=>{},
 };
 return{ports,controller,updates,calls,clock:()=>shared.now};
}

test("native failing three times with a verified repo: ready with degraded, later independent stages still run, native is retried and plain ready returns when it heals",async()=>{
 const w=world({verified:true,healAfterNativeCalls:5,stopAfterSleeps:80});
 await runReadyV1(w.ports,w.controller.signal);
 const degraded=w.updates.filter(update=>update.degraded!==undefined&&update.degraded!==null);
 expect(degraded.length).toBeGreaterThan(0);
 expect(degraded[0]!.degraded).toMatchObject({stage:"native",capabilitiesWithheld:["tools","cargo","run"],skippedStages:["repo-mcp","tools","workspace"]});
 expect(degraded[0]!.degraded!.en).toContain("tools, cargo");expect(degraded[0]!.degraded!.de).toContain("tools, cargo");
 expect(degraded.some(update=>update.ready===true&&update.refusal===null)).toBe(true);
 expect(w.calls.filter(name=>name==="native").length).toBeGreaterThanOrEqual(5);
 expect(w.calls).toContain("dependencies");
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
