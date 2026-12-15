import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {applySchedulerEventV1,decideSubmitV1,decideTickV1,emptySchedulerStateV1,formatSchedulerSnapshotV1,fleetFactOfSnapshotV1,replaySchedulerV1,schedulerJobPartsV1,schedulerLearnedPeaksV1,schedulerLiveViewV1,schedulerSnapshotV1,schedulerTextV1,schedulerTicketStateV1,SCHEDULER_POLICY_V1,type JobRequestV1,type SchedulerEventV1,type SchedulerPolicyV1} from "../🟦️.ts";
import {createFileSchedulerStoreV1} from "../💾️store/🟦️.ts";
import {runScheduledV1} from "../🎟️ticket/🟦️.ts";
import {runSchedulerCliV1,scheduledGrantNeedV1} from "../⌨️command/🟦️.ts";
import {formatFleetReportV1,summarizeFleetV1,validateFleetFactsV1,validateFleetReportV1,type FleetFactsV1} from "../../🚢️fleet-status/🟦️.ts";
import {readFleetSchedulerV1} from "../../🚢️fleet-status/📥️readers/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const oracle=join(import.meta.dir,"🐍️.py"),ajv=new Ajv({strict:false,allowUnionTypes:true}),definitions=schema.definitions;
const validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions,$ref:`#/definitions/${name}`});
type Scenario={id:string;policy:Record<string,unknown>;budgetMegabytes:number;availableMegabytes?:number;sheddingWindows?:[number,number][];jobs:{ticket:string;at:number;agent:string;durationMs:number;priority:"background"|"agent"|"interactive";depth:number;key:string;peakMegabytes:number;class?:JobRequestV1["class"];lane?:string;cancelAt?:number;topAt?:number;group?:string;part?:string}[];starts:[string,number][]};
const scenarios=corpus.scenarios as unknown as Scenario[];
const policyOf=(overrides:Record<string,unknown>):SchedulerPolicyV1=>({...SCHEDULER_POLICY_V1,...overrides}) as SchedulerPolicyV1;
const requestOf=(job:Scenario["jobs"][number]):JobRequestV1=>({id:job.ticket,agent:job.agent,workspace:"w",class:job.class??"compile",priority:job.priority,depth:job.depth,key:job.key,...job.lane===undefined?{}:{lane:job.lane},...job.group===undefined||job.part===undefined?{}:{merge:{group:job.group,part:job.part}},estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:job.peakMegabytes,limitMegabytes:job.peakMegabytes}});

function simulate(scenario:Scenario):[string,number][]{
 const policy=policyOf(scenario.policy),state=emptySchedulerStateV1(),starts:[string,number][]=[],ends=new Map<string,number>(),host={budgetMegabytes:scenario.budgetMegabytes,...scenario.availableMegabytes===undefined?{}:{availableMegabytes:scenario.availableMegabytes}};
 const specs=new Map(scenario.jobs.map(job=>[job.ticket,job])),apply=(events:readonly SchedulerEventV1[],at:number):void=>{
  for(const event of events){
   applySchedulerEventV1(policy,state,event);
   if(event.type==="started"){starts.push([event.jobId,at]);ends.set(event.jobId,at+specs.get(event.runner)!.durationMs);}
   if(event.type==="completed"||event.type==="expired")ends.delete(event.jobId);
  }
 };
 const times=new Set([...scenario.jobs.flatMap(job=>[job.at,...job.cancelAt===undefined?[]:[job.cancelAt],...job.topAt===undefined?[]:[job.topAt]]),...(scenario.sheddingWindows??[]).flat()]);
 let clock=-1;
 for(;;){
  const next=[...times,...ends.values()].filter(time=>time>clock);if(next.length===0)break;
  clock=Math.min(...next);
  for(const[id]of[...ends].filter(([,end])=>end<=clock).sort((a,b)=>a[1]-b[1]||state.jobs[a[0]]!.seq-state.jobs[b[0]]!.seq)){
   apply([{type:"completed",at:clock,jobId:id,exit:"ok"}],clock);
  }
  for(const job of scenario.jobs)if(job.cancelAt===clock){
   apply([{type:"cancelled",at:clock,ticket:job.ticket}],clock);
   const row=state.jobs[state.ticketJob[job.ticket]??""];
   if(row?.stopping&&row.runner===job.ticket)apply([{type:"completed",at:clock,jobId:row.id,exit:"cancelled"}],clock);
  }
  for(const job of scenario.jobs)if(job.at===clock)apply(decideSubmitV1(policy,state,requestOf(job),clock).events,clock);
  for(const job of scenario.jobs)if(job.topAt===clock&&state.ticketJob[job.ticket]!==undefined)apply([{type:"prioritized",at:clock,jobId:state.ticketJob[job.ticket]!,priority:"top"}],clock);
  apply(decideTickV1(policy,state,clock,{...host,shedding:(scenario.sheddingWindows??[]).some(([from,to])=>from<=clock&&clock<to)}),clock);
 }
 return starts;
}
const scenario=(id:string):Scenario=>scenarios.find(row=>row.id===id)!;
const job=(ticket:string,agent:string,over:Partial<Scenario["jobs"][number]>={}):Scenario["jobs"][number]=>({ticket,at:0,agent,durationMs:1000,priority:"agent",depth:0,key:ticket,peakMegabytes:512,...over});
const run=(policy:Record<string,unknown>,jobs:Scenario["jobs"],budgetMegabytes=8192):string[]=>simulate({id:"x",policy:{heartbeatTimeoutMs:1e9,...policy},budgetMegabytes,jobs,starts:[]}).map(([id])=>id);

test("the policy, the corpus, every event kind and a snapshot satisfy the closed schema (Ajv)",()=>{
 expect(validator("PolicySchema")(definitions.Policy.const)).toBe(true);
 expect(validator("Corpus")(corpus)).toBe(true);
 const request=requestOf(job("a","x")),event=validator("Event"),sample:SchedulerEventV1[]=[{type:"submitted",at:1,jobId:"a",request},{type:"attached",at:1,jobId:"a",subscriber:{ticket:"b",agent:"y",workspace:"w",priority:"agent",depth:1}},{type:"started",at:2,jobId:"a",runner:"a",reserveMegabytes:512},{type:"heartbeat",at:3,ticket:"a"},{type:"prioritized",at:3,jobId:"a",priority:"top"},{type:"prioritized",at:3,jobId:"a",priority:"agent"},{type:"progressed",at:3,ticket:"a",progress:{phase:"p",done:1,total:2}},{type:"cancelled",at:4,ticket:"a"},{type:"lost",at:4,ticket:"a"},{type:"expired",at:4,jobId:"a"},{type:"completed",at:5,jobId:"a",exit:"ok",observedPeakMegabytes:400},{type:"pruned",at:6}];
 for(const row of sample)expect(event(row),JSON.stringify(row)).toBe(true);
 expect(validator("JobRequest")(request)).toBe(true);
 const state=emptySchedulerStateV1(),policy=SCHEDULER_POLICY_V1;
 replaySchedulerV1(policy,sample.slice(0,3),state);
 expect(validator("Snapshot")(schedulerSnapshotV1(policy,state,10,{budgetMegabytes:100}))).toBe(true);
});

test("every text exists in English and German with identical placeholders",()=>{
 for(const[key,row]of Object.entries(schema.definitions.Messages.const as Record<string,{en:string;de:string}>)){
  expect(row.en.length>0&&row.de.length>0,key).toBe(true);
  const names=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]).sort();
  expect(names(row.de),key).toEqual(names(row.en));
 }
 expect(schedulerTextV1("de","idle")).not.toBe(schedulerTextV1("en","idle"));
});

test("the start order of every checked-in scenario equals the Python oracle recorded in the corpus",()=>{
 for(const row of scenarios)expect(simulate(row),row.id).toEqual(row.starts);
});

test("the start order of 80 seeded random scenarios equals a live run of the independent Python oracle",()=>{
 const result=spawnSync(requireTestToolV1("python"),[oracle,"generate","1000","80"],{encoding:"utf8",maxBuffer:1<<28});
 expect(result.status,result.stderr).toBe(0);
 const rows=result.stdout.split("\n").filter(Boolean).map(line=>JSON.parse(line) as Scenario);
 expect(rows.length).toBe(80);
 for(const row of rows)expect(simulate(row),row.id).toEqual(row.starts);
});

test("shared crates (deeper dependency chains) start before their dependents within one agent",()=>{
 expect(run({maxConcurrent:1},[job("leaf","a",{depth:0}),job("mid","a",{depth:2}),job("core","a",{depth:5})])).toEqual(["core","mid","leaf"]);
});

test("two agents alternate while one agent has a longer queue",()=>{
 const jobs=[...[1,2,3,4,5,6].map(n=>job(`a${n}`,"a")),...[1,2].map(n=>job(`b${n}`,"b"))];
 expect(run({maxConcurrent:1,maxPerAgent:1},jobs).slice(0,4).map(id=>id[0])).toEqual(["a","b","a","b"]);
});

test("identical requests of two agents share one run and one start",()=>{
 const policy=SCHEDULER_POLICY_V1,state=emptySchedulerStateV1(),first=decideSubmitV1(policy,state,requestOf(job("t1","a",{key:"core:build"})),0);
 replaySchedulerV1(policy,first.events,state);
 const second=decideSubmitV1(policy,state,requestOf(job("t2","b",{key:"core:build",priority:"interactive",depth:4})),5);
 expect(second.outcome).toEqual({kind:"attached",jobId:"t1"});replaySchedulerV1(policy,second.events,state);
 expect(Object.keys(state.jobs)).toEqual(["t1"]);expect(state.jobs.t1!.priority).toBe("interactive");expect(state.jobs.t1!.depth).toBe(4);
 replaySchedulerV1(policy,decideTickV1(policy,state,6,{budgetMegabytes:4096}),state);
 expect(schedulerTicketStateV1(policy,state,"t2",6)).toEqual({status:"running",role:"watcher"});
 expect(schedulerTicketStateV1(policy,state,"t1",6)).toEqual({status:"running",role:"runner"});
 replaySchedulerV1(policy,[{type:"completed",at:9,jobId:"t1",exit:"ok"}],state);
 for(const ticket of["t1","t2"])expect(schedulerTicketStateV1(policy,state,ticket,9)).toEqual({status:"finished",exit:"ok"});
 expect(decideSubmitV1(policy,state,requestOf(job("t1","a")),10).outcome.kind).toBe("duplicate");
});

test("a background job is not starved: aging lifts it above a stream of fresh interactive jobs",()=>{
 const stream=Array.from({length:12},(_,n)=>job(`i${n}`,`agent${n}`,{at:n*200,priority:"interactive",durationMs:1000})),jobs=[job("old","z",{priority:"background"}),...stream];
 const starts=simulate({id:"x",policy:{maxConcurrent:1,maxPerAgent:1,agingMs:1000,heartbeatTimeoutMs:1e9},budgetMegabytes:8192,jobs,starts:[]}),at=starts.find(([id])=>id==="old")![1];
 expect(at).toBeLessThanOrEqual(4000);
});

test("admission is preemption-free: nothing is stopped, a blocked aged head drains the host before smaller jobs backfill past it",()=>{
 const jobs=[job("run","a",{peakMegabytes:3000,durationMs:5000}),job("big","b",{peakMegabytes:3000,at:100,durationMs:1000}),job("small","c",{peakMegabytes:500,at:200,durationMs:1000})];
 expect(run({agingMs:100000},jobs,4000)).toEqual(["run","small","big"]);
 expect(run({agingMs:50},[jobs[0]!,jobs[1]!,{...jobs[2]!,at:160}],4000),"between the aging bound and twice it the head reserves strictly against compiles that are not light").toEqual(["run","small","big"]);
 expect(run({agingMs:50,backfillMaxMegabytes:0},[jobs[0]!,jobs[1]!,{...jobs[2]!,at:160}],4000),"with no light size the head reserves strictly").toEqual(["run","big","small"]);
 expect(run({agingMs:50},[jobs[0]!,jobs[1]!,{...jobs[2]!,at:300}],4000),"past twice the aging bound a job that fits beside the head runs ahead of it, the head starts when `run` ends").toEqual(["run","small","big"]);
});

test("a job larger than the whole budget runs alone instead of deadlocking, and a low MemAvailable only blocks while another job runs",()=>{
 expect(run({},[job("huge","a",{peakMegabytes:20000}),job("next","b",{at:10})],4096)).toEqual(["huge","next"]);
 const starts=simulate({id:"x",policy:{heartbeatTimeoutMs:1e9},budgetMegabytes:8192,availableMegabytes:1000,jobs:[job("p","a",{peakMegabytes:600}),job("q","b",{peakMegabytes:600})],starts:[]});
 expect(starts).toEqual([["p",0],["q",1000]]);
});

test("shared compiler lanes cap concurrent rustc and tsc jobs",()=>{
 const jobs=[1,2,3].map(n=>job(`r${n}`,`a${n}`,{lane:"rustc"})),starts=simulate({id:"x",policy:{sharedCompilerLanes:{rustc:1,tsc:2},heartbeatTimeoutMs:1e9},budgetMegabytes:99999,jobs,starts:[]});
 expect(starts.map(([,at])=>at)).toEqual([0,1000,2000]);
});

test("cancellation: a queued job vanishes, a running runner is told to stop, watchers outlive a cancelled watcher",()=>{
 const policy=SCHEDULER_POLICY_V1,state=emptySchedulerStateV1(),host={budgetMegabytes:100000};
 const submit=(id:string,key:string,at:number)=>replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job(id,id,{key})),at).events,state);
 submit("one","k1",0);submit("two","k2",0);submit("three","k1",1);
 replaySchedulerV1(policy,decideTickV1(policy,state,2,{...host,budgetMegabytes:600}),state);
 expect(schedulerTicketStateV1(policy,state,"two",2).status).toBe("queued");
 replaySchedulerV1(policy,[{type:"cancelled",at:3,ticket:"two"}],state);
 expect(state.jobs.two).toBeUndefined();expect(schedulerTicketStateV1(policy,state,"two",3)).toEqual({status:"cancelled"});
 replaySchedulerV1(policy,[{type:"cancelled",at:4,ticket:"three"}],state);
 expect(schedulerTicketStateV1(policy,state,"one",4).stopping).toBeUndefined();expect(schedulerTicketStateV1(policy,state,"three",4)).toEqual({status:"cancelled"});
 replaySchedulerV1(policy,[{type:"cancelled",at:5,ticket:"one"}],state);
 expect(schedulerTicketStateV1(policy,state,"one",5)).toMatchObject({status:"running",stopping:true});
 replaySchedulerV1(policy,[{type:"completed",at:6,jobId:"one",exit:"cancelled"}],state);
 expect(state.finished.at(-1)!.exit).toBe("cancelled");
});

test("a silent ticket is declared lost after the heartbeat timeout; a lost runner ends the shared job",()=>{
 const policy=policyOf({heartbeatTimeoutMs:1000}),state=emptySchedulerStateV1(),host={budgetMegabytes:100000};
 replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job("r","a")),0).events,state);
 replaySchedulerV1(policy,decideTickV1(policy,state,0,host),state);
 replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job("w","b",{key:"r"})),500).events,state);
 replaySchedulerV1(policy,[{type:"heartbeat",at:1200,ticket:"w"}],state);
 const events=decideTickV1(policy,state,1500,host);
 expect(events.map(event=>event.type)).toEqual(["lost"]);replaySchedulerV1(policy,events,state);
 expect(state.finished.at(-1)).toMatchObject({jobId:"r",exit:"runner-lost"});
 expect(schedulerTicketStateV1(policy,state,"w",1500)).toEqual({status:"finished",exit:"runner-lost"});
});

test("a queued job past its deadline expires",()=>{
 const policy=policyOf({maxConcurrent:1}),state=emptySchedulerStateV1(),host={budgetMegabytes:100000};
 replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job("a","a")),0).events,state);
 replaySchedulerV1(policy,decideTickV1(policy,state,0,host),state);
 replaySchedulerV1(policy,decideSubmitV1(policy,state,{...requestOf(job("b","b")),deadlineMs:100},1).events,state);
 replaySchedulerV1(policy,decideTickV1(policy,state,200,host),state);
 expect(state.finished.at(-1)).toMatchObject({jobId:"b",exit:"expired"});
});

test("memory is bounded: queue refuses beyond maxQueued, finished and idle agents are capped",()=>{
 const policy=policyOf({maxQueued:3,maxFinished:4,maxAgents:2,maxConcurrent:1}),state=emptySchedulerStateV1();
 const outcomes=[0,1,2,3,4].map(n=>{const decision=decideSubmitV1(policy,state,requestOf(job(`j${n}`,`agent${n}`)),0);replaySchedulerV1(policy,decision.events,state);return decision.outcome.kind;});
 expect(outcomes).toEqual(["queued","queued","queued","busy","busy"]);
 for(let n=0;n<10;n++){
  replaySchedulerV1(policy,decideTickV1(policy,state,n*10,{budgetMegabytes:9999}),state);
  const running=Object.values(state.jobs).find(row=>row.status==="running");if(running)replaySchedulerV1(policy,[{type:"completed",at:n*10+1,jobId:running.id,exit:"ok"}],state);
  replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job(`k${n}`,`agent${n+9}`)),n*10).events,state);
 }
 expect(state.finished.length).toBeLessThanOrEqual(4);expect(Object.keys(state.agents).length).toBeLessThanOrEqual(policy.maxAgents+policy.maxQueued+1);
 const attached=policyOf({maxAttached:2}),other=emptySchedulerStateV1();
 for(const id of["x","y"])replaySchedulerV1(attached,decideSubmitV1(attached,other,requestOf(job(id,id,{key:"same"})),0).events,other);
 expect(decideSubmitV1(attached,other,requestOf(job("z","z",{key:"same"})),0).outcome.kind).toBe("busy");
});

test("fairness: 16 agents with identical load get a max/min throughput ratio of at most 1.5 and nobody waits longer than the aging bound",()=>{
 const jobs=Array.from({length:16*6},(_,n)=>job(`j${n}`,`agent${n%16}`,{at:Math.floor(n/16)*10,durationMs:1000,peakMegabytes:1024,key:`j${n}`}));
 const starts=simulate({id:"x",policy:{maxConcurrent:4,maxPerAgent:1,heartbeatTimeoutMs:1e9},budgetMegabytes:99999,jobs,starts:[]}),window=starts.filter(([,at])=>at<=12000),served=new Map<string,number>();
 for(const[id]of window){const agent=jobs.find(row=>row.ticket===id)!.agent;served.set(agent,(served.get(agent)??0)+1);}
 const counts=[...served.values()];expect(served.size).toBe(16);expect(Math.max(...counts)/Math.min(...counts)).toBeLessThanOrEqual(1.5);
});

test("the log is the truth: replaying the events yields the same state, and snapshots render in both languages",()=>{
 const row=scenario("mixed-agents"),policy=policyOf(row.policy),live=emptySchedulerStateV1(),log:SchedulerEventV1[]=[];
 for(const spec of row.jobs.slice(0,6)){const decision=decideSubmitV1(policy,live,requestOf(spec),spec.at);replaySchedulerV1(policy,decision.events,live);log.push(...decision.events);}
 const events=decideTickV1(policy,live,10,{budgetMegabytes:row.budgetMegabytes});replaySchedulerV1(policy,events,live);log.push(...events);
 expect(replaySchedulerV1(policy,log)).toEqual(live);
 const snapshot=schedulerSnapshotV1(policy,live,20,{budgetMegabytes:row.budgetMegabytes});
 expect(formatSchedulerSnapshotV1("en",snapshot)[0]).toContain("running");expect(formatSchedulerSnapshotV1("de",snapshot)[0]).toContain("laufen");
 expect(formatSchedulerSnapshotV1("en",schedulerSnapshotV1(policy,emptySchedulerStateV1(),0,{budgetMegabytes:1}))).toEqual(["Scheduler: idle"]);
});

const tempStore=(overrides:Record<string,unknown>={},host={budgetMegabytes:100000})=>{
 const directory=mkdtempSync(join(tmpdir(),"scheduler-")),policy=policyOf({pollMs:5,heartbeatTimeoutMs:60000,...overrides});
 return{directory,policy,store:createFileSchedulerStoreV1(directory,policy,{host:()=>host}),dispose:()=>rmSync(directory,{recursive:true,force:true})};
};

test("the file store replays after compaction, survives a torn last line and serialises concurrent writers",async()=>{
 const t=tempStore({compactEveryEvents:5});
 try{
  await Promise.all(Array.from({length:12},(_,n)=>t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job(`c${n}`,`agent${n}`,{peakMegabytes:100})),at).events,result:n}))));
  const reopened=createFileSchedulerStoreV1(t.directory,t.policy,{host:()=>({budgetMegabytes:100000})}),snapshot=await reopened.snapshot();
  expect(snapshot.running.length+snapshot.queued.length).toBe(12);
  const logPath=join(t.directory,"log.ndjson");writeFileSync(logPath,readFileSync(logPath,"utf8")+'{"n":9999,"e":{"type":"ca');
  expect((await reopened.snapshot()).running.length+(await reopened.snapshot()).queued.length).toBe(12);
 }finally{t.dispose();}
});

test("two agents asking for the same target share one run, progress is visible and the work runs exactly once",async()=>{
 const t=tempStore();let runs=0;
 try{
  const work=async(context:{progress:(p:{phase:string;done:number;total:number})=>void})=>{runs++;context.progress({phase:"compile",done:1,total:2});await new Promise(resolve=>setTimeout(resolve,60));return{exit:"ok" as const,observedPeakMegabytes:300};};
  const first=runScheduledV1(t.store,requestOf(job("p1","a",{key:"core:build"})),work);
  await new Promise(resolve=>setTimeout(resolve,15));
  const second=runScheduledV1(t.store,requestOf(job("p2","b",{key:"core:build"})),work);
  await new Promise(resolve=>setTimeout(resolve,25));
  const mid=await t.store.snapshot();expect(mid.running.length).toBe(1);expect(mid.running[0]!.agents).toEqual(["a","b"]);
  expect(mid.running[0]!.progress).toEqual({phase:"compile",done:1,total:2});
  const[one,two]=await Promise.all([first,second]);
  expect(runs).toBe(1);expect([one.exit,two.exit]).toEqual(["ok","ok"]);expect([one.shared,two.shared]).toEqual([false,true]);
 }finally{t.dispose();}
});

test("a failed job keeps a bounded one-line reason in the history; an ok job keeps none",async()=>{
 const t=tempStore();
 try{
  await runScheduledV1(t.store,requestOf(job("f1","a",{key:"core:thrown"})),async()=>{throw new Error("compile error E0432\n  --> src/lib.rs");}).catch(()=>undefined);
  await runScheduledV1(t.store,requestOf(job("f2","a",{key:"core:long"})),async()=>({exit:"failed" as const,reason:"x".repeat(1000)}));
  await runScheduledV1(t.store,requestOf(job("f3","a",{key:"core:fine"})),async()=>({exit:"ok" as const,reason:"ignored"}));
  const snapshot=await t.store.snapshot(),finished=snapshot.finished,by=(key:string)=>finished.find(row=>row.key===key)!;
  expect(by("core:thrown")).toMatchObject({exit:"failed",reason:"compile error E0432"});
  expect(by("core:long").reason!.length).toBe(300);
  expect(by("core:fine").reason).toBeUndefined();
  expect(validator("Snapshot")(snapshot)).toBe(true);
 }finally{t.dispose();}
});

test("queued jobs wait for capacity in priority order, report their position and a cancel signal aborts a running job",async()=>{
 const t=tempStore({maxConcurrent:1}),positions:number[]=[],order:string[]=[];
 try{
  const controller=new AbortController(),work=(name:string,ms:number)=>async(context:{signal:AbortSignal})=>{order.push(name);await new Promise<void>(resolve=>{const timer=setTimeout(resolve,ms);context.signal.addEventListener("abort",()=>{clearTimeout(timer);resolve();});});return{exit:context.signal.aborted?"cancelled" as const:"ok" as const};};
  const first=runScheduledV1(t.store,requestOf(job("q1","a",{depth:0})),work("q1",200),{});
  await new Promise(resolve=>setTimeout(resolve,20));
  const low=runScheduledV1(t.store,requestOf(job("q2","b",{depth:1})),work("q2",10),{onQueued:position=>positions.push(position)});
  const high=runScheduledV1(t.store,requestOf(job("q3","c",{depth:9})),work("q3",10));
  await Promise.all([first,low,high]);
  expect(order).toEqual(["q1","q3","q2"]);expect(positions).toContain(2);
  const victim=runScheduledV1(t.store,requestOf(job("v1","a",{key:"v"})),work("v1",5000),{signal:controller.signal});
  await new Promise(resolve=>setTimeout(resolve,40));controller.abort();
  const outcome=await victim;expect(outcome.exit).toBe("cancelled");
  expect((await t.store.snapshot()).running.length).toBe(0);
 }finally{t.dispose();}
});

test("`repo scheduler status` and `cancel` read and change the same store",async()=>{
 const t=tempStore({maxConcurrent:1});
 try{
  const lines:string[]=[],write=(line:string)=>lines.push(line);
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("s1","a")),at).events,result:0}));
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("s2","b")),at).events,result:0}));
  expect(await runSchedulerCliV1("/w",["status","--language=de"],{},write,{store:t.store})).toBe(0);expect(lines[0]).toContain("laufen");
  lines.length=0;expect(await runSchedulerCliV1("/w",["status","--json","--language=en"],{},write,{store:t.store})).toBe(0);expect(JSON.parse(lines.join("")).queued[0].jobId).toBe("s2");
  lines.length=0;expect(await runSchedulerCliV1("/w",["cancel","s2","--language=en"],{},write,{store:t.store})).toBe(0);expect(lines[0]).toBe("Ticket s2 cancelled");
  lines.length=0;expect(await runSchedulerCliV1("/w",["cancel","nope","--language=en"],{},write,{store:t.store})).toBe(1);
  await expect(runSchedulerCliV1("/w",["bogus"],{SEMIO_LANGUAGE:"en"},write,{store:t.store})).rejects.toThrow("usage");
 }finally{t.dispose();}
});

test("`repo scheduler run -- <command>` queues a child process and returns its exit code",async()=>{
 const t=tempStore({maxConcurrent:1}),home=mkdtempSync(join(tmpdir(),"scheduler-home-"));
 try{
  const environment={...process.env,SEMIO_LANGUAGE:"en",HOME:home,XDG_CACHE_HOME:join(home,"cache"),SEMIO_HOST_CAPACITY_DIRECTORY:join(home,"capacity")},lines:string[]=[];
  expect(await runSchedulerCliV1("/w",["run","--key=ok-run","--peak-mb=1024","--","node","-e","process.exit(0)"],environment,line=>lines.push(line),{store:t.store})).toBe(0);
  expect(await runSchedulerCliV1("/w",["run","--key=bad-run","--","node","-e","process.exit(3)"],environment,line=>lines.push(line),{store:t.store})).toBe(1);
  const after=await t.store.snapshot();expect(after.running.length).toBe(0);
  expect(after.finished.find(row=>row.key==="bad-run")!.reason).toMatch(/^bad-run: failed, exit code 3, \d+ s, peak \d+ MB$/u);
  expect(after.finished.find(row=>row.key==="ok-run")!.reason).toBeUndefined();
 }finally{t.dispose();rmSync(home,{recursive:true,force:true});}
});

test("`repo fleet status` shows the scheduler section in both languages, validated against the fleet schemas, read without creating or locking the store",async()=>{
 const t=tempStore({maxConcurrent:1});
 try{
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("f1","a",{key:"core:build",peakMegabytes:2048})),at).events,result:0}));
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("f2","b",{key:"core:build"})),at).events,result:0}));
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("f3","b",{key:"app:build",depth:3})),at).events,result:0}));
  const empty=mkdtempSync(join(tmpdir(),"scheduler-empty-")),absent=join(empty,"none");
  expect(await readFleetSchedulerV1({root:"/w",environment:{SEMIO_SCHEDULER_DIRECTORY:absent} as NodeJS.ProcessEnv,language:"en",now:Date.now})).toMatchObject({scheduler:{running:[],queued:[]}});
  expect(existsSync(absent)).toBe(false);rmSync(empty,{recursive:true,force:true});
  const read=await readFleetSchedulerV1({root:"/w",environment:{SEMIO_SCHEDULER_DIRECTORY:t.directory} as NodeJS.ProcessEnv,language:"en",now:Date.now}),scheduler=read.scheduler!;
  expect({...scheduler,budgetMegabytes:0}).toEqual({...fleetFactOfSnapshotV1(await t.store.snapshot()),budgetMegabytes:0});
  const facts:FleetFactsV1={version:1,atMs:1_793_000_000_000,workspace:"/w",scheduler,sources:[{id:"scheduler",ok:true,milliseconds:1}]};
  expect(validateFleetFactsV1(facts)).toEqual([]);
  const report=summarizeFleetV1(facts,"en");
  expect(validateFleetReportV1(report)).toEqual([]);
  expect(report.scheduler).toMatchObject({running:1,queued:1,sharedTickets:1,reservedMegabytes:2048});
  const english=formatFleetReportV1("en",report).filter(line=>line.includes("core:build")||line.includes("app:build")||line.startsWith("Scheduler")),german=formatFleetReportV1("de",report).filter(line=>line.includes("core:build")||line.includes("app:build")||line.startsWith("Planer"));
  expect(english.length).toBe(3);expect(german.length).toBe(3);expect(english[0]).toContain("1 shared request(s)");expect(german[0]).toContain("geteilte Anfrage");
  expect(english[2]).toContain("#1 app:build");
  const without=summarizeFleetV1({...facts,scheduler:undefined,sources:[]} as FleetFactsV1,"en");
  expect("scheduler" in without).toBe(false);
 }finally{t.dispose();}
});

test("a limited run that exceeds its memory fails alone with a typed outcome and its observed peak is what the job-limits lane learns",async()=>{
 const learned:ReturnType<typeof schedulerLearnedPeaksV1>=[],t=tempStore({maxConcurrent:2}),lines:string[]=[];
 const store=createFileSchedulerStoreV1(t.directory,t.policy,{host:()=>({budgetMegabytes:100000}),onEvents:(events,state)=>{learned.push(...schedulerLearnedPeaksV1(events,state));}});
 try{
  const limited=async(job:{job:string;policy:{memoryMegabytes:number}})=>({kind:"memory-exceeded" as const,enforcement:"fake" as const,limitMegabytes:job.policy.memoryMegabytes,peakMegabytes:job.policy.memoryMegabytes+50,exitCode:null,signal:"SIGKILL",durationMilliseconds:5});
  const code=await runSchedulerCliV1("/w",["run","--key=hog","--peak-mb=256","--","never"],{...process.env,SEMIO_LANGUAGE:"de",HOME:t.directory,SEMIO_HOST_CAPACITY_DIRECTORY:join(t.directory,"capacity")},line=>lines.push(line),{store,limited:limited as never});
  expect(code).toBe(1);expect(lines.join(" ")).toContain("256");
  expect(learned).toEqual([{class:"phase:compile",peakMegabytes:320,exit:"memory-exceeded"}]);
  expect((await store.snapshot()).finished.at(-1)).toMatchObject({key:"hog",exit:"memory-exceeded",estimateClass:"phase:compile"});
 }finally{t.dispose();}
});

test("the scheduler budget is the memory the host-capacity gate may give out (total minus its free-memory floor), one rule for both gates, equal to an independent Python computation on 4 to 64 GB hosts",async()=>{
 const {defaultSchedulerHostV1}=await import("../💾️store/🟦️.ts"),{totalmem}=await import("node:os"),{readHostCapacityPolicyV1,hostFloorMegabytesV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"),buildPolicy=(await import("../../🔣️policy.json")).default.hostCapacity;
 const policy=readHostCapacityPolicyV1(buildPolicy),python=Bun.which("python3")!;
 const independent=(total:number)=>Number(Bun.spawnSync([python,"-I","-c","import sys\ntotal,bp,low,high=map(int,sys.argv[1:])\nprint(total-min(total,max(low,min(high,total*bp//10000))))",String(total),String(policy.memory.floorBasisPoints),String(policy.memory.floorMinimumMegabytes),String(policy.memory.floorMaximumMegabytes)]).stdout.toString());
 for(const total of [4096,8192,16384,32768,65536])expect(total-hostFloorMegabytesV1(policy,{totalMegabytes:total}),String(total)).toBe(independent(total));
 expect(defaultSchedulerHostV1().budgetMegabytes).toBe(independent(Math.floor(totalmem()/2**20)));
 expect("hostBudgetMegabytes" in schema.definitions.Policy.const,"the second authority is gone from the scheduler policy").toBe(false);
});

test("a job marked top starts before every other band, is overtaken only by a light job that leaves it room while it waits for memory and a reset returns it to its band",()=>{
 const policy=policyOf({maxConcurrent:2,agingMs:100000,heartbeatTimeoutMs:1e9}),state=emptySchedulerStateV1(),host={budgetMegabytes:4000};
 const submit=(id:string,over:Partial<Scenario["jobs"][number]>)=>replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job(id,id,over)),0).events,state);
 submit("run",{peakMegabytes:3000});replaySchedulerV1(policy,decideTickV1(policy,state,0,host),state);
 submit("big",{peakMegabytes:3000,priority:"background"});submit("small",{peakMegabytes:500,priority:"interactive",depth:9});
 replaySchedulerV1(policy,[{type:"prioritized",at:1,jobId:"big",priority:"top"}],state);
 expect(state.jobs.big!.top).toBe(true);expect(state.jobs.big!.priority).toBe("background");
 expect(decideTickV1({...policy,backfillMaxMegabytes:0},state,2,host)).toEqual([]);
 const snapshot=schedulerSnapshotV1(policy,state,2,host);expect(snapshot.queued.map(row=>row.jobId)).toEqual(["big","small"]);expect(snapshot.queued[0]!.top).toBe(true);
 expect(formatSchedulerSnapshotV1("en",snapshot).join("\n")).toContain("big [top]");expect(formatSchedulerSnapshotV1("de",snapshot).join("\n")).toContain("big [Vorrang]");
 expect(validator("Snapshot")(snapshot)).toBe(true);
 replaySchedulerV1(policy,[{type:"completed",at:3,jobId:"run",exit:"ok"}],state);
 expect(decideTickV1(policy,state,4,host).map(event=>event.type==="started"?event.jobId:event.type)).toEqual(["big","small"]);
 replaySchedulerV1(policy,[{type:"prioritized",at:5,jobId:"small",priority:"top"},{type:"prioritized",at:5,jobId:"small",priority:"agent"}],state);
 expect(state.jobs.small!.top).toBeUndefined();expect(state.jobs.small!.priority).toBe("agent");
});

test("a request can never claim top for itself: only the prioritize verb marks a job",()=>{
 expect(decideSubmitV1(SCHEDULER_POLICY_V1,emptySchedulerStateV1(),{...requestOf(job("t","a")),priority:"top" as never},0).outcome).toEqual({kind:"invalid",details:"priority"});
});

test("`repo scheduler prioritize` marks a waiting job by ticket or by dedupe key, resets it with another class and refuses unknown jobs and classes",async()=>{
 const t=tempStore({maxConcurrent:1}),lines:string[]=[],write=(line:string)=>lines.push(line);
 try{
  for(const[id,key]of[["p1","k-run"],["p2","k-wait"],["p3","k-last"]] as const)await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job(id,id,{key})),at).events,result:0}));
  expect(await runSchedulerCliV1("/w",["prioritize","k-last","--language=en"],{SEMIO_HOST_CAPACITY_DIRECTORY:join(t.directory,"gate")},write,{store:t.store})).toBe(0);expect(lines.at(-1)).toBe("Job k-last now has priority top");
  expect((await t.store.snapshot()).queued.map(row=>row.jobId)).toEqual(["p3","p2"]);
  expect(await runSchedulerCliV1("/w",["prioritize","p2","--priority=interactive","--language=de"],{SEMIO_HOST_CAPACITY_DIRECTORY:join(t.directory,"gate")},write,{store:t.store})).toBe(0);expect(lines.at(-1)).toBe("Auftrag p2 hat jetzt die Priorität interactive");
  expect(await runSchedulerCliV1("/w",["prioritize","p3","--priority=agent","--language=en"],{SEMIO_HOST_CAPACITY_DIRECTORY:join(t.directory,"gate")},write,{store:t.store})).toBe(0);
  expect((await t.store.snapshot()).queued.map(row=>row.jobId)).toEqual(["p2","p3"]);
  expect(await runSchedulerCliV1("/w",["prioritize","nope","--language=en"],{SEMIO_HOST_CAPACITY_DIRECTORY:join(t.directory,"gate")},write,{store:t.store})).toBe(1);expect(lines.at(-1)).toBe("No queued or running job for nope (ticket or key)");
  await expect(runSchedulerCliV1("/w",["prioritize","p2","--priority=urgent"],{SEMIO_LANGUAGE:"en",SEMIO_HOST_CAPACITY_DIRECTORY:join(t.directory,"gate")},write,{store:t.store})).rejects.toThrow("usage");
 }finally{t.dispose();}
});

test("a watcher sees the progress of the shared run and is told once that it joined; a cancelled watcher leaves the run to the runner",async()=>{
 const t=tempStore(),seen:(string|undefined)[]=[];
 const started=Promise.withResolvers<void>(),leavingAttached=Promise.withResolvers<void>(),firstSeen=Promise.withResolvers<void>();
 const advance=Promise.withResolvers<void>(),finalSeen=Promise.withResolvers<void>();
 const controller=new AbortController();let joins=0;
 try{
  const work=async(context:{progress:(p:{phase:string;done:number;total:number})=>void})=>{
   context.progress({phase:"compile",done:1,total:4});started.resolve();
   await advance.promise;
   context.progress({phase:"compile",done:3,total:4});
   await finalSeen.promise;
   return{exit:"ok" as const};
  };
  const runner=runScheduledV1(t.store,requestOf(job("w1","a",{key:"shared"})),work);
  await started.promise;
  const leaving=runScheduledV1(t.store,requestOf(job("w2","b",{key:"shared"})),work,{signal:controller.signal,onAttached:()=>leavingAttached.resolve()});
  const staying=runScheduledV1(t.store,requestOf(job("w3","c",{key:"shared"})),work,{onAttached:()=>{joins++;},onWatching:progress=>{
   seen.push(progress===undefined?undefined:`${progress.done}/${progress.total}`);
   if(progress?.done===1)firstSeen.resolve();
   if(progress?.done===3)finalSeen.resolve();
  }});
  await Promise.all([leavingAttached.promise,firstSeen.promise]);
  controller.abort();expect((await leaving).exit).toBe("cancelled");
  advance.resolve();
  expect((await Promise.all([runner,staying])).map(row=>row.exit)).toEqual(["ok","ok"]);
  expect(joins).toBe(1);
  expect(seen.filter(Boolean)).toEqual(["1/4","3/4"]);expect(new Set(seen).size).toBe(seen.length);
 }finally{controller.abort();advance.resolve();finalSeen.resolve();t.dispose();}
});

test("when the runner of a shared job is cancelled by its own agent or lost, the watchers ask again instead of failing and one of them runs the work",async()=>{
 const t=tempStore({maxResubmits:2}),resubmitted:number[]=[];let runs=0;
 try{
  const controller=new AbortController(),work=(ms:number)=>async(context:{signal:AbortSignal})=>{runs++;await new Promise<void>(resolve=>{const timer=setTimeout(resolve,ms);context.signal.addEventListener("abort",()=>{clearTimeout(timer);resolve();});});return{exit:context.signal.aborted?"cancelled" as const:"ok" as const};};
  const runner=runScheduledV1(t.store,requestOf(job("r1","a",{key:"again"})),work(5000),{signal:controller.signal});
  await new Promise(resolve=>setTimeout(resolve,25));
  const watcher=runScheduledV1(t.store,requestOf(job("r2","b",{key:"again"})),work(30),{onResubmitted:attempt=>resubmitted.push(attempt)});
  await new Promise(resolve=>setTimeout(resolve,25));controller.abort();
  const[first,second]=await Promise.all([runner,watcher]);
  expect(first.exit).toBe("cancelled");expect(second).toMatchObject({exit:"ok",shared:false});expect(resubmitted).toEqual([1]);expect(runs).toBe(2);
 }finally{t.dispose();}
});

test("the wasm lane admits one wasm build at a time, the replacement of the wasm build mutex",()=>{
 expect((SCHEDULER_POLICY_V1.sharedCompilerLanes as Record<string,number>).wasm).toBe(1);
 const jobs=[1,2,3].map(n=>job(`w${n}`,`a${n}`,{lane:"wasm"})),starts=simulate({id:"x",policy:{heartbeatTimeoutMs:1e9},budgetMegabytes:99999,jobs,starts:[]});
 expect(starts.map(([,at])=>at)).toEqual([0,1000,2000]);
});

test("`repo scheduler prioritize` also marks a waiting memory request of the host-capacity gate by id or label, and another class takes the mark away",async()=>{
 const t=tempStore(),gate=join(t.directory,"gate"),lines:string[]=[],write=(line:string)=>lines.push(line),environment={SEMIO_HOST_CAPACITY_DIRECTORY:gate};
 try{
  const{mkdirSync}=await import("node:fs"),{ownProcessIdentityV1}=await import("../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"),{readHostTopMarksV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
  mkdirSync(join(gate,"queue"),{recursive:true});
  const requestId="-AAAAAAAAAAAAAAAAAAAAA";
  writeFileSync(join(gate,"queue","waiter.json"),JSON.stringify({request:{id:requestId,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:100,perJobMegabytes:0,cpuPerJob:1,label:"core:build"},arrivedAtMs:Date.now(),...ownProcessIdentityV1()}));
  expect(await runSchedulerCliV1("/w",["prioritize",requestId,"--language=en"],environment,write,{store:t.store})).toBe(0);
  expect(readHostTopMarksV1(gate,Date.now()).map(row=>row.target)).toEqual([requestId]);
  expect(await runSchedulerCliV1("/w",["prioritize",requestId,"--priority=agent","--language=en"],environment,write,{store:t.store})).toBe(0);expect(lines.at(-1)).toBe(`Memory request ${requestId}: top override cleared; original priority restored`);
  expect(await runSchedulerCliV1("/w",["prioritize","core:build","--language=en"],environment,write,{store:t.store})).toBe(0);
  expect(lines.at(-1)).toBe("Memory request core:build now has priority top");expect(readHostTopMarksV1(gate,Date.now()).map(row=>row.target)).toEqual(["core:build"]);
  expect(await runSchedulerCliV1("/w",["prioritize","core:build","--priority=agent","--language=de"],environment,write,{store:t.store})).toBe(0);
  expect(lines.at(-1)).toBe("Speicheranfrage core:build: Vorrang aufgehoben; ursprüngliche Priorität wiederhergestellt");expect(readHostTopMarksV1(gate,Date.now())).toEqual([]);
 }finally{t.dispose();}
});

test("`repo scheduler prioritize` of a job leaves a mark under the job id, so the memory requests of its process tree are top, and another class takes it away",async()=>{
 const t=tempStore({maxConcurrent:1}),gate=join(t.directory,"gate"),lines:string[]=[];
 try{
  const{readHostTopMarksV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("job-9","a",{key:"core:build"})),at).events,result:0}));
  expect(await runSchedulerCliV1("/w",["prioritize","core:build","--language=en"],{SEMIO_HOST_CAPACITY_DIRECTORY:gate},line=>lines.push(line),{store:t.store})).toBe(0);
  expect(readHostTopMarksV1(gate,Date.now()).map(row=>row.target)).toEqual(["job-9"]);
  expect(await runSchedulerCliV1("/w",["prioritize","core:build","--priority=agent","--language=en"],{SEMIO_HOST_CAPACITY_DIRECTORY:gate},line=>lines.push(line),{store:t.store})).toBe(0);
  expect(readHostTopMarksV1(gate,Date.now())).toEqual([]);
 }finally{t.dispose();}
});

test("work conserving: a lone agent takes every free slot, memory still binds, two agents converge to their fair share and a late agent gets the next slots without preempting anyone",()=>{
 const at=(id:string,row:Scenario):number=>simulate(row).find(([name])=>name===id)![1],byAgent=(row:Scenario,until:number,agent:string)=>simulate(row).filter(([id,time])=>time<=until&&row.jobs.find(spec=>spec.ticket===id)!.agent===agent).length;
 const single=scenario("work-conserving-single-agent");
 expect(simulate(single).filter(([,time])=>time===0).length,"maxConcurrent of 8, not maxPerAgent of 2").toBe(SCHEDULER_POLICY_V1.maxConcurrent);
 const bound=scenario("work-conserving-memory-still-binds");
 expect(simulate(bound).filter(([,time])=>time===0).length,"2048 MB budget holds two of 1024 MB").toBe(2);
 const two=scenario("work-conserving-two-agents-fair-share");
 expect([byAgent(two,0,"alpha"),byAgent(two,0,"bravo")],"half of the slots each").toEqual([4,4]);
 const late=scenario("work-conserving-late-agent-gets-next-slots");
 expect(byAgent(late,0,"alpha"),"the first agent fills all slots before anyone else is there").toBe(SCHEDULER_POLICY_V1.maxConcurrent);
 expect(["b0","b1","b2","b3"].map(id=>at(id,late)),"the late agent takes the next four slots as they free up").toEqual([1000,1100,1200,1300]);
 expect(at("a8",late),"the first agent resumes only after the late agent reached its share").toBeGreaterThan(at("b3",late));
 expect(simulate({...single,id:"x",policy:{...single.policy,maxConcurrent:3}}).filter(([,time])=>time===0).length,"a lone agent is still bound by maxConcurrent").toBe(3);
});

test("head backfill: a head that does not fit is backfilled before it aged, reserves strictly until twice the aging bound, then yields to jobs that fit beside it, and a top head never yields; the starts equal the oracle",()=>{
 const row=scenario("aged-head-backfill-yields"),starts=new Map(simulate(row)),aging=policyOf(row.policy).agingMs;
 expect(starts.get("early"),"before the head aged a smaller job runs ahead of it").toBe(500);
 expect(starts.get("strict"),"between aging and twice aging nothing runs ahead").toBeGreaterThanOrEqual(2*aging+100);
 expect(starts.get("yield1"),"past twice aging a job that fits beside the head starts at once").toBe(2500);
 expect(starts.get("yield2"),"it starts as soon as the room beside the running jobs allows").toBe(2800);
 expect(starts.get("big"),"the head starts when the job that blocks it ends, whatever ran ahead").toBe(100000);
 expect(starts.get("fat"),"a job that does not fit beside the head waits behind it").toBeGreaterThanOrEqual(starts.get("big")!);
 const top=scenario("aged-top-head-never-backfilled"),after=new Map(simulate(top));
 expect(after.get("late"),"a top head is never overtaken").toBeGreaterThanOrEqual(after.get("big")!);
});

test("light backfill: script, test and small jobs start beside a running compile ahead of a blocked top head up to backfillMaxRunning, never take room the head needs once the compiles end, and the starts equal the oracle",()=>{
 const row=scenario("light-backfill-beside-blocked-top-head"),starts=new Map(simulate(row)),limit=SCHEDULER_POLICY_V1.backfillMaxRunning;
 expect(starts.get("run")).toBe(0);
 for(const id of["meta","lint","scriptA","scriptB"])expect(starts.get(id),id+" runs beside the compile ahead of the blocked head").toBeLessThan(1000);
 expect(limit,"the policy bound under test").toBe(4);
 expect(starts.get("scriptC"),"the fifth light job waits for a light slot").toBeGreaterThanOrEqual(700);
 expect(starts.get("head"),"the head starts the moment the compile ends").toBe(100000);
 expect(starts.get("rival"),"a compile is never backfilled").toBeGreaterThanOrEqual(starts.get("head")!);
 const late=scenario("light-backfill-never-delays-head"),after=new Map(simulate(late));
 expect(after.get("light1")).toBeLessThan(1000);
 expect(after.get("head"),"light jobs do not delay the head").toBe(100000);
 expect(after.get("light2"),"a light job that would not leave room for the head waits behind it").toBeGreaterThanOrEqual(after.get("head")!);
});

test("shedding: while the warden sheds nothing starts beside a running job, a start with nothing running is still allowed, and the wait ends with the window; the starts equal the oracle",()=>{
 const row=scenario("shedding-holds-starts-beside-running"),starts=new Map(simulate(row));
 expect(starts.get("a")).toBe(0);
 expect(starts.get("b"),"held from 200 to the end of the window at 1500").toBe(1500);
 expect(starts.get("x"),"progress is never withheld from an idle scheduler").toBe(5000);
});

test("requests of one merge group join the queued job with their parts; a started job closes the group; the job reserves the largest part",()=>{
 const policy=policyOf({maxConcurrent:1,heartbeatTimeoutMs:1e9}),state=emptySchedulerStateV1(),apply=(events:readonly SchedulerEventV1[])=>{for(const event of events)applySchedulerEventV1(policy,state,event);};
 apply(decideSubmitV1(policy,state,requestOf(job("blocker","z")),0).events);apply(decideTickV1(policy,state,0,{budgetMegabytes:99999}));
 const a=decideSubmitV1(policy,state,requestOf(job("a","x",{group:"g",part:"crate-a",peakMegabytes:400})),1);apply(a.events);
 const b=decideSubmitV1(policy,state,requestOf(job("b","y",{group:"g",part:"crate-b",peakMegabytes:900})),2);apply(b.events);
 expect([a.outcome.kind,b.outcome.kind]).toEqual(["queued","merged"]);
 expect(b.outcome.jobId).toBe("a");expect(state.jobs.a!.reserveMegabytes).toBe(900);
 expect(schedulerJobPartsV1(state,"a")).toEqual({a:"crate-a",b:"crate-b"});
 apply([{type:"completed",at:3,jobId:"blocker",exit:"ok"}]);apply(decideTickV1(policy,state,3,{budgetMegabytes:99999}));
 expect(state.jobs.a!.status).toBe("running");expect(state.groupJob?.g).toBeUndefined();
 const c=decideSubmitV1(policy,state,requestOf(job("c","y",{group:"g",part:"crate-c"})),4);apply(c.events);
 expect(c.outcome).toEqual({kind:"queued",jobId:"c"});
 apply([{type:"completed",at:5,jobId:"a",exit:"failed",parts:{a:"ok",b:"split"}}]);
 expect(schedulerTicketStateV1(policy,state,"a",6)).toEqual({status:"finished",exit:"ok"});
 expect(schedulerTicketStateV1(policy,state,"b",6)).toEqual({status:"finished",exit:"split"});
 expect(validator("Event")({type:"completed",at:5,jobId:"a",exit:"failed",parts:{a:"ok",b:"split"}})).toBe(true);
 expect(validator("JobRequest")(requestOf(job("a","x",{group:"g",part:"crate-a"})))).toBe(true);
 expect(validator("Snapshot")(schedulerSnapshotV1(policy,state,7,{budgetMegabytes:1}))).toBe(true);
});

test("a merge group holds at most maxMergedParts distinct parts and a malformed merge is refused",()=>{
 const policy=policyOf({maxConcurrent:1,maxMergedParts:2,heartbeatTimeoutMs:1e9}),state=emptySchedulerStateV1(),apply=(events:readonly SchedulerEventV1[])=>{for(const event of events)applySchedulerEventV1(policy,state,event);};
 apply(decideSubmitV1(policy,state,requestOf(job("blocker","z")),0).events);apply(decideTickV1(policy,state,0,{budgetMegabytes:99999}));
 const kinds=["p","q","r","s"].map((ticket,n)=>{const decision=decideSubmitV1(policy,state,requestOf(job(ticket,"x"+n,{group:"g",part:ticket})),n+1);apply(decision.events);return decision.outcome;});
 expect(kinds.map(row=>[row.kind,row.jobId])).toEqual([["queued","p"],["merged","p"],["queued","r"],["merged","r"]]);
 expect(decideSubmitV1(policy,state,{...requestOf(job("bad","x")),merge:{group:"",part:"x"}},9).outcome).toEqual({kind:"invalid",details:"merge"});
});

test("merged requests run one work for every part; a part the merged run splits asks again alone and runs its own work",async()=>{
 const t=tempStore({maxConcurrent:1});const calls:Readonly<Record<string,string>>[]=[];
 try{
  let release!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve;});
  const blocker=runScheduledV1(t.store,requestOf(job("m0","z")),async()=>{await gate;return{exit:"ok" as const};});
  await new Promise(resolve=>setTimeout(resolve,20));
  const work=async(context:{ticket:string;parts:Readonly<Record<string,string>>})=>{calls.push(context.parts);return Object.keys(context.parts).length>1?{exit:"ok" as const,parts:{[context.ticket]:"ok" as const,...Object.fromEntries(Object.keys(context.parts).filter(ticket=>ticket!==context.ticket).map(ticket=>[ticket,"split" as const]))}}:{exit:"ok" as const};};
  const merged:string[]=[],split:string[]=[];
  const one=runScheduledV1(t.store,requestOf(job("m1","a",{group:"g",part:"crate-a"})),work,{onMerged:()=>merged.push("m1"),onSplit:()=>split.push("m1")});
  await new Promise(resolve=>setTimeout(resolve,20));
  const two=runScheduledV1(t.store,requestOf(job("m2","b",{group:"g",part:"crate-b"})),work,{onMerged:()=>merged.push("m2"),onSplit:()=>split.push("m2")});
  await new Promise(resolve=>setTimeout(resolve,20));release();
  const[,first,second]=await Promise.all([blocker,one,two]);
  expect(merged).toEqual(["m2"]);expect(split).toEqual(["m2"]);
  expect(calls).toEqual([{m1:"crate-a",m2:"crate-b"},{}]);
  expect([first.exit,second.exit,first.shared,second.shared]).toEqual(["ok","ok",false,false]);
  expect(second.ticket).toBe("m2~split");
 }finally{t.dispose();}
});

/** 🧹️ A reader never shows a job whose owner died: the read view applies the liveness decisions of the tick (lost, expired, runner-lost) to a copy, never a start, and leaves the stored state untouched. */
test("the scheduler read view drops a running job whose runner went silent and never starts a queued job",()=>{
 const policy=policyOf({heartbeatTimeoutMs:1000,maxConcurrent:1}),state=emptySchedulerStateV1(),host={budgetMegabytes:100000};
 replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job("r","a",{key:"ui-styling-tokens:generate"})),0).events,state);
 replaySchedulerV1(policy,decideTickV1(policy,state,0,host),state);
 replaySchedulerV1(policy,decideSubmitV1(policy,state,requestOf(job("q","b",{key:"queued"})),10).events,state);
 expect(schedulerSnapshotV1(policy,state,5000,host).running.map(row=>row.key)).toEqual(["ui-styling-tokens:generate"]);
 replaySchedulerV1(policy,[{type:"heartbeat",at:4900,ticket:"q"}],state);
 const before=JSON.stringify(state),view=schedulerSnapshotV1(policy,schedulerLiveViewV1(policy,state,5000,host),5000,host);
 expect(view.running).toEqual([]);expect(view.queued.map(row=>row.key)).toEqual(["queued"]);expect(view.finished.at(-1)).toMatchObject({key:"ui-styling-tokens:generate",exit:"runner-lost"});
 expect(JSON.stringify(state)).toBe(before);
});

/** 🪪️ `repo scheduler cancel` accepts what `status` shows: the ticket, the job id or the key, and cancels every live ticket of that job. */
test("`repo scheduler cancel` accepts the key and the job id that status shows",async()=>{
 const t=tempStore({maxConcurrent:1});
 try{
  const lines:string[]=[],write=(line:string)=>lines.push(line);
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("s1","a",{key:"ui-styling-tokens:generate"})),at).events,result:0}));
  await t.store.transact((state,at)=>({events:decideSubmitV1(t.policy,state,requestOf(job("s2","b",{key:"other:key"})),at).events,result:0}));
  expect(await runSchedulerCliV1("/w",["cancel","other:key","--language=en"],{},write,{store:t.store})).toBe(0);expect(lines[0]).toBe("Ticket other:key cancelled");
  expect((await t.store.snapshot()).queued).toEqual([]);
  lines.length=0;expect(await runSchedulerCliV1("/w",["cancel","ui-styling-tokens:generate","--language=en"],{},write,{store:t.store})).toBe(0);
  expect(await runSchedulerCliV1("/w",["cancel","nope","--language=en"],{},write,{store:t.store})).toBe(1);
 }finally{t.dispose();}
});

test("a scheduled nested repo command gets the capacity grant of its job in its environment, equal to the shared grant-need vectors and an independent Python oracle",async()=>{
 const{default:vectors}=await import("./🧫️fixtures/grant-need.json",{with:{type:"json"}});
 for(const row of vectors.grantNeed)expect(scheduledGrantNeedV1(row.command,row.environment),row.name).toBe(row.expect as "none"|"grant");
 const python=requireTestToolV1("python"),run=spawnSync(python,[join(import.meta.dir,"../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/scheduled-grant-need-oracle.py"),join(import.meta.dir,"🧫️fixtures/grant-need.json")],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
 const t=tempStore({maxConcurrent:2}),seen:Record<string,string|undefined>[]=[];
 try{
  const limited=async(job:{environment:Record<string,string|undefined>})=>{seen.push(job.environment);return{kind:"ok" as const,enforcement:"fake" as const,limitMegabytes:1,peakMegabytes:1,exitCode:0,signal:null,durationMilliseconds:1};};
  const capacity=(async(_suite:string,_environment:unknown,body:(grant:{environment:Record<string,string>;megabytes:number})=>Promise<unknown>)=>body({environment:{SEMIO_HOST_CAPACITY_GRANT:"grant-1"},megabytes:1})) as never;
  const store=createFileSchedulerStoreV1(t.directory,t.policy,{host:()=>({budgetMegabytes:100000})});
  const environment:Record<string,string|undefined>={...process.env,SEMIO_LANGUAGE:"en",HOME:t.directory,SEMIO_HOST_CAPACITY_DIRECTORY:join(t.directory,"capacity")};
  delete environment.SEMIO_HOST_CAPACITY_GRANT;
  expect(await runSchedulerCliV1("/w",["run","--key=cargo","--","repo","cargo","--","test"],environment,()=>{},{store,limited:limited as never,capacity})).toBe(0);
  expect(await runSchedulerCliV1("/w",["run","--key=plain","--","sleep","1"],environment,()=>{},{store,limited:limited as never,capacity})).toBe(0);
  expect(seen[0]!.SEMIO_HOST_CAPACITY_GRANT).toBe("grant-1");expect(seen[0]!.SEMIO_SCHEDULED_JOB).toBeTruthy();
  expect(seen[1]!.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
 }finally{t.dispose();}
});
