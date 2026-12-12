import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{READY_POLICY_V1 as P,createReadyLeaseV1,emptyReadyStateV1,readyBootstrapSentV1,readyDigestsV1,readyLauncherRefusalPendingV1,readyLauncherResendMillisecondsV1,readyRefusalV1,runReadyV1,readyStaleLauncherV1,readyStaleLauncherPatternsV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStageV1,type ReadyStatusV1}from"../../🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};

/** 🩹️ Contract: a worker whose launcher is older than the checkout refuses every command, so it must stop saying Ready (typed `stale-launcher`) until the stage `native` rebuilt the launcher, whether the signature came from a stage of the loop or from a gate action it refused; the launcher is sent back to `native` again after a growing wait, not once per digest. The laws equal an independent Python reading of the same table.
 * @see ../../🟦️.ts */
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as {stale:boolean[];delays:number[];sent:boolean[];pending:boolean[]};
const signature=cases.stale[0]!.lines[0]!;
const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:[name],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
const ended=(exit:number,failure:string[]=[]):ReadyRunResultV1=>({exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes:1,tail:["end"],...failure.length===0?{}:{failure}});

function world(results:Record<string,ReadyRunResultV1[]>,done:readonly string[],turns:number,refusals:()=>Readonly<{atMs:number;message:string}>|null=()=>null){
 const lease=mkdtempSync(join(tmpdir(),"ready-sl-"));scratch.push(lease);
 const stages=["native","workspace"].map(stage),digest=readyDigestsV1({platform:"linux",hash:()=>"c".repeat(64),stages});
 const shared={state:{...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>done.includes(row.name)).map(row=>[row.name,{digest:row.digest,doneMs:1000}]))} as ReadyLocalStateV1,marker:false,now:1_000_000,calls:[] as {stage:string;atMs:number}[],updates:[] as Partial<ReadyStatusV1>[]};
 const controller=new AbortController();let sleeps=0;
 const ports:ReadyPortsV1={
  server:false,stages,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{shared.now+=milliseconds;await new Promise<void>(next=>setTimeout(next,2));if(++sleeps>=turns||signal.aborted)controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},
  marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async row=>{shared.calls.push({stage:row.name,atMs:shared.now});return results[row.name]!.shift()??ended(0);},
  status:{update:patch=>{shared.updates.push(patch);}},say:()=>{},
  launcherRefusal:refusals,
 };
 return{ports,controller,shared};
}

test("the stale-launcher laws equal an independent Python reading: signature of a stage, resend wait, already sent, pending refusal",()=>{
 cases.stale.forEach((row,index)=>expect(readyStaleLauncherV1(row.stage,row.lines),JSON.stringify(row)).toBe(oracle.stale[index]!));
 expect(oracle.stale).toEqual(cases.stale.map(row=>row.stale));
 cases.resend.delays.forEach((row,index)=>expect(readyLauncherResendMillisecondsV1(row.count),String(row.count)).toBe(oracle.delays[index]!));
 expect(oracle.delays).toEqual(cases.resend.delays.map(row=>row.delay));
 cases.sent.forEach((row,index)=>expect(readyBootstrapSentV1({ids:row.ids,sent:row.sent??undefined,now:row.now}),JSON.stringify(row)).toBe(oracle.sent[index]!));
 expect(oracle.sent).toEqual(cases.sent.map(row=>row.already));
 cases.pending.forEach((row,index)=>expect(readyLauncherRefusalPendingV1({refusal:row.refusal,nativeDoneMs:row.nativeDoneMs,failureAtMs:row.failureAtMs}),JSON.stringify(row)).toBe(oracle.pending[index]!));
 expect(oracle.pending).toEqual(cases.pending.map(row=>row.pending));
});

test("the fixture declares the same numbers and signatures as the policy",()=>{
 expect(readyStaleLauncherPatternsV1()).toEqual(cases.patterns);
 expect(P.launcherResend).toEqual({baseMilliseconds:cases.resend.baseMilliseconds,maximumMilliseconds:cases.resend.maximumMilliseconds,factor:cases.resend.factor});
 expect((P.refreshKeepingFailureCodes as readonly string[]).includes("stale-launcher")).toBe(false);
});

test("the refusal is typed and said in English and German",()=>{
 const said=readyRefusalV1("stale-launcher",{stage:"workspace"});
 expect(said.code).toBe("stale-launcher");
 expect(said.en).toContain("launcher");expect(said.en).toContain("workspace");
 expect(said.de).toContain("Launcher");expect(said.de).toContain("workspace");
});

test("a stage after native that meets the signature ends Ready with the typed code stale-launcher and sends native back",async()=>{
 const w=world({native:[ended(0)],workspace:[ended(1,[signature]),ended(0)]},["native"],5);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls.map(row=>row.stage).slice(0,3)).toEqual(["workspace","native","workspace"]);
 const failed=w.shared.updates.filter(patch=>patch.state==="backoff");
 expect(failed.length).toBeGreaterThan(0);
 for(const patch of failed){expect(patch.ready).toBe(false);expect(patch.refusal?.code).toBe("stale-launcher");}
});

test("a launcher that one native run did not heal is sent back again after the growing wait, never in a tight loop and never given up on",async()=>{
 const w=world({native:Array.from({length:12},()=>ended(0)),workspace:Array.from({length:40},()=>ended(1,[signature]))},["native"],60);
 await runReadyV1(w.ports,w.controller.signal);
 const triggers:number[]=[];let last=0;
 for(const row of w.shared.calls){if(row.stage==="workspace")last=row.atMs;else triggers.push(last);}
 expect(triggers.length,"native is sent back more than once").toBeGreaterThanOrEqual(2);
 for(let index=1;index<triggers.length;index++)expect(triggers[index]!-triggers[index-1]!,`gap ${index}`).toBeGreaterThanOrEqual(readyLauncherResendMillisecondsV1(index));
});

test("a gate action refused for the launcher drops Ready at once: native is dropped, the failure is typed, native runs again after the back-off and the refusal is then handled",async()=>{
 let refusal:{atMs:number;message:string}|null={atMs:999_500,message:signature};
 const w=world({native:[ended(0)],workspace:[]},["native","workspace"],12,()=>refusal);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls.filter(row=>row.stage==="native")).toHaveLength(1);
 expect(w.shared.updates.some(patch=>patch.state==="backoff"&&patch.ready===false&&patch.refusal?.code==="stale-launcher")).toBe(true);
 expect(w.shared.state.stages.native).toBeDefined();
 expect(w.shared.state.failure===null||w.shared.state.failure.code!=="stale-launcher"||w.shared.state.failure.stage==="native").toBe(true);
 refusal=null;
});

test("a gate refusal that is no launcher signature leaves the worker alone",async()=>{
 const w=world({native:[],workspace:[]},["native","workspace"],3,()=>({atMs:999_500,message:"the sealed snapshot is blocked"}));
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls).toEqual([]);
 expect(w.shared.updates.every(patch=>patch.refusal?.code!=="stale-launcher")).toBe(true);
});
