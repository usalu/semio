import policy from "../🔣️.json" with {type:"json"};
import {brokenParseCargoV1} from "../../💥️broken/🟦️.ts";
import {brokenRunCheckV1} from "../../💥️broken/🏃️sweep/🟦️.ts";
import {brokenPeersV1,brokenSelfV1,type BrokenPeerV1,type BrokenSelfV1} from "../../💥️broken/🛰️shard/🟦️.ts";
import {readRustPolicyV1,rustGraphV1,rustJobsV1,type RustGraphV1} from "../../🦀️rust-change/🟦️.ts";
import {rustSourcePortV1} from "../../🦀️rust-change/🚦️gate/🟦️.ts";
import {healthArgumentsV1,healthCountsV1,healthMergeV1,healthPlanV1,healthReadRecordsV1,healthRevisionV1,healthShareV1,healthWriteRecordV1,type HealthJobRowV1,type HealthJobV1,type HealthLandingV1,type HealthOutcomeV1,type HealthPolicyV1,type HealthRecordV1,type HealthRevisionV1,type HealthRowV1} from "../🟦️.ts";
import {healthTextV1} from "../📖️texts/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

const rules=policy as HealthPolicyV1,rust=readRustPolicyV1(),AGENT="compile-health";

/** 🔌️ What one run of a job asks of the process port: the command line after the binary, the checkout it runs in, the environment, cancellation, the time limit and the operating system priority. */
export type HealthRunRequestV1=Readonly<{argv:readonly string[];cwd:string;environment:NodeJS.ProcessEnv;signal:AbortSignal;timeoutMilliseconds:number;priority:number}>;
/** 🔌️ The seams of a round; tests replace them, the defaults read the real landing records, the fleet store, the scheduler and run the real compiler at the lowest priority. */
export type HealthRoundPortsV1=Readonly<{
 now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;notice?:(line:string)=>void;languages?:readonly ("en"|"de")[];environment?:NodeJS.ProcessEnv;
 landings?:()=>readonly HealthLandingV1[];records?:(store:string)=>readonly HealthRecordV1[]|Promise<readonly HealthRecordV1[]>;publish?:(store:string,record:HealthRecordV1)=>void;
 snapshot?:(root:string)=>Promise<Readonly<{root:string;digest:string}>>;graph?:(root:string)=>RustGraphV1;source?:(root:string,graph:RustGraphV1)=>(crate:string)=>string;
 self?:BrokenSelfV1;peers?:(store:string,nowMs:number,self:BrokenSelfV1)=>readonly BrokenPeerV1[];
 busy?:()=>Promise<boolean>;run?:(request:HealthRunRequestV1)=>Promise<Readonly<{code:number;stdout:string;stderr:string}>|undefined>;
}>;
/** 🧾️ What a round did: `idle` (nothing left for this revision), `limited` (the last round began too recently), `waiting` (the machine is busy), `ran` (every job of this machine finished), `cancelled`. */
export type HealthRoundResultV1=Readonly<{state:"idle"|"limited"|"waiting"|"ran"|"cancelled";revision:HealthRevisionV1;ran:number;left:number;record?:HealthRecordV1}>;

/** 🚦️ Whether other work needs the machine: the scheduler has queued jobs, or a running job that is not background work of this schedule (the interactive and the agent bands). */
export async function healthBusyV1(environment:NodeJS.ProcessEnv=process.env):Promise<boolean>{
 const [{fleetFactOfSnapshotV1,SCHEDULER_POLICY_V1},{createFileSchedulerStoreV1,schedulerDirectoryV1}]=await Promise.all([import("../../🗓️scheduler/🟦️.ts"),import("../../🗓️scheduler/💾️store/🟦️.ts")]);
 const fact=fleetFactOfSnapshotV1(await createFileSchedulerStoreV1(schedulerDirectoryV1(environment),SCHEDULER_POLICY_V1).snapshot());
 return fact.queued.length>0||fact.running.some(job=>job.priority!=="background"&&!job.agents.includes(AGENT));
}

/** 👁️ Watches a running job: every `yieldPollSeconds` it asks whether other work needs the machine and aborts the job after `yieldPolls` busy answers in a row (a single busy moment does not stop an expensive compile); `stop` ends the watch, `yielded` tells whether it aborted. */
export function healthYieldWatchV1(controller:AbortController,busy:()=>Promise<boolean>,sleep:(milliseconds:number)=>Promise<void>,limits:HealthPolicyV1=rules):Readonly<{stop:()=>void;yielded:()=>boolean}>{
 let stopped=false,yielded=false;
 void (async()=>{
  for(let polls=0;!stopped&&!controller.signal.aborted;){
   await sleep(limits.schedule.yieldPollSeconds*1000);
   if(stopped)break;
   polls=await busy()?polls+1:0;
   if(polls>=limits.schedule.yieldPolls){yielded=true;controller.abort();break;}
  }
 })();
 return {stop:()=>{stopped=true;},yielded:()=>yielded};
}

let remembered:{key:string;plan:readonly HealthJobV1[]}|undefined;
const planOf=(key:string,make:()=>readonly HealthJobV1[]):readonly HealthJobV1[]=>{if(remembered?.key!==key)remembered={key,plan:make()};return remembered.plan;};

const sleeper=(signal?:AbortSignal)=>(milliseconds:number):Promise<void>=>sleepUnlessAborted(milliseconds,signal);

/** 🏃️ Runs one round of the compile health schedule for the current tree revision (the newest landing): decides from the records of all machines whether a round is due (a new revision starts one only when the last round began at least `minimumRoundMinutes` ago), takes the jobs this machine owns (see `healthShareV1`), and runs them one after the other on a consistent source snapshot at the lowest priority, each only while the machine is idle and stopped (state `yielded`, retried later) when other work needs it. After every job the record of this machine is published, so a round survives a restart and the fleet status shows partial progress. Cancellable. */
export async function healthRoundV1(request:Readonly<{root:string;origin:string;store:string}>,ports:HealthRoundPortsV1={},limits:HealthPolicyV1=rules):Promise<HealthRoundResultV1>{
 const now=ports.now??Date.now,languages=ports.languages??["en","de"],environment=ports.environment??process.env,notice=ports.notice??(()=>{});
 const say=(key:Parameters<typeof healthTextV1>[1],values:Record<string,string|number>={})=>{for(const language of languages)notice(healthTextV1(language,key,values));};
 const landings=(ports.landings??(()=>[]))(),revision=healthRevisionV1(landings),records=await (ports.records??(store=>healthReadRecordsV1(store,limits,ports.signal)))(request.store),began=now();
 const current=records.filter(record=>record.revision.id===revision.id),own=current.find(record=>record.origin===request.origin);
 const done=new Set(current.flatMap(record=>record.jobs.filter(job=>job.state==="done").map(job=>job.id))),planned=Math.max(0,...current.map(record=>record.planned));
 const latestStart=Math.max(0,...records.map(record=>record.startedAtMs));
 if(current.length>0&&done.size>=planned){say("round.idle",{revision:revision.id});return {state:"idle",revision,ran:0,left:0};}
 if(current.length===0&&latestStart>0&&began-latestStart<limits.schedule.minimumRoundMinutes*60_000){say("round.limited",{minutes:Math.round((began-latestStart)/60_000),wait:Math.max(1,Math.round((limits.schedule.minimumRoundMinutes*60_000-(began-latestStart))/60_000))});return {state:"limited",revision,ran:0,left:0};}
 const startedAtMs=current.length>0?Math.min(...current.map(record=>record.startedAtMs)):began,busy=ports.busy??(()=>healthBusyV1(environment)),sleep=ports.sleep??sleeper(ports.signal);
 if(await busy()){say("round.waiting",{left:planned===0?0:planned-done.size});return {state:"waiting",revision,ran:0,left:planned===0?0:planned-done.size};}
 const graph=(ports.graph??rustGraphV1)(request.root),plan=planOf(request.root+"\0"+revision.id,()=>healthPlanV1(graph,(ports.source??((root,value)=>{const port=rustSourcePortV1(root,value,rust);return crate=>port.text(crate);}))(request.root,graph),limits,rust));
 const self=ports.self??brokenSelfV1(request.origin),peers=(ports.peers??((store,at,me)=>brokenPeersV1(store,at,me)))(request.store,began,self),share=healthShareV1(plan,done,request.origin,peers,{startedAtMs,nowMs:began},limits);
 say("round.begin",{revision:revision.id,jobs:plan.length,mine:share.mine.length});
 const view=share.mine.length===0?{root:request.root,digest:""}:await (ports.snapshot??(async root=>({root,digest:""})))(request.root);
 const ordered=[...records].sort((a,b)=>a.revision.atMs-b.revision.atMs||a.atMs-b.atMs),before=new Map<string,HealthRowV1>(),covered:Record<string,number>={};
 for(const record of ordered){for(const row of record.rows)before.set(row.family+"\0"+row.crate,row);for(const [id,at] of Object.entries(record.covered))covered[id]=Math.max(covered[id]??0,at);}
 let rows:HealthRowV1[]=[...own?.rows??[]],jobs:HealthJobRowV1[]=[...own?.jobs??[]],ran=0,state:HealthRoundResultV1["state"]="ran",last:HealthRecordV1|undefined=own;
 const publish=():HealthRecordV1=>{
  const record:HealthRecordV1={version:1,origin:request.origin,atMs:now(),revision,...view.digest===""?{}:{digest:view.digest},startedAtMs,planned:plan.length,jobs,covered,counts:healthCountsV1(jobs,rows),rows:rows.slice(0,limits.limits.maximumRows)};
  (ports.publish??((store,value)=>{healthWriteRecordV1(store,value,limits);}))(request.store,record);
  return record;
 };
 for(const job of share.mine){
  if(ports.signal?.aborted){state="cancelled";break;}
  if(await busy()){state="waiting";say("round.waiting",{left:share.mine.length-ran});break;}
  say("job.start",{id:job.id,family:job.family,crates:job.crates.length});
  const controller=new AbortController(),forward=():void=>controller.abort();
  ports.signal?.addEventListener("abort",forward,{once:true});
  const watch=healthYieldWatchV1(controller,busy,sleep,limits),begun=now();
  const free=Math.floor(self.freeMegabytes),outcome=await (ports.run??(input=>brokenRunCheckV1(input,environment.SEMIO_REPO_BINARY??"repo")))({argv:healthArgumentsV1(job,rustJobsV1(free,rust),rust),cwd:view.root,environment:{...environment,SEMIO_AGENT:AGENT,SEMIO_SOURCE_SNAPSHOT:view.digest===""?"live":view.digest},signal:controller.signal,timeoutMilliseconds:limits.schedule.jobTimeoutSeconds*1000,priority:limits.schedule.priority});
  watch.stop();ports.signal?.removeEventListener("abort",forward);
  const seconds=Math.round((now()-begun)/10)/100,row=(jobState:HealthJobRowV1["state"],code:number):HealthJobRowV1=>({id:job.id,family:job.family,state:jobState,crates:job.crates.length,seconds,code,atMs:now()});
  if(ports.signal?.aborted){state="cancelled";break;}
  let result:HealthOutcomeV1;
  if(watch.yielded()){say("job.yielded",{id:job.id});jobs=[...jobs.filter(item=>item.id!==job.id),row("yielded",-1)];result={job,state:"yielded",seconds,code:-1,errors:new Map(),built:new Set()};}
  else if(outcome===undefined){say("job.failed",{id:job.id,reason:"timeout"});jobs=[...jobs.filter(item=>item.id!==job.id),row("failed",-1)];result={job,state:"failed",seconds,code:-1,errors:new Map(),built:new Set(),fault:"the check did not finish in "+limits.schedule.jobTimeoutSeconds+" s"};}
  else{
   const parsed=brokenParseCargoV1(outcome.stdout,[view.root,request.root]),fault=outcome.code!==0&&parsed.errors.size===0&&parsed.built.size===0?outcome.stderr.split("\n").filter(line=>line.trim()!=="").slice(-3).join(" "):undefined;
   if(fault!==undefined)say("job.failed",{id:job.id,reason:fault.slice(0,limits.limits.messageCharacters)});else say("job.done",{id:job.id,seconds,broken:parsed.errors.size});
   jobs=[...jobs.filter(item=>item.id!==job.id),row(fault===undefined?"done":"failed",outcome.code)];
   result={job,state:fault===undefined?"done":"failed",seconds,code:outcome.code,errors:parsed.errors,built:parsed.built,...fault===undefined?{}:{fault}};
  }
  const merged=healthMergeV1({before:[...before.values()],covered,revision,outcomes:[result],landings,graph},limits);
  rows=[...rows.filter(item=>!(item.family===job.family&&(job.crates.includes(item.crate)||item.crate==="(cargo)"&&item.workspace===job.workspace))),...merged.rows];
  Object.assign(covered,merged.covered);ran++;
  last=publish();
 }
 if(last===undefined||ran===0)last=publish();
 return {state,revision,ran,left:share.mine.length-ran,record:last};
}

/** 🔁️ Runs rounds again and again until cancelled, pausing the declared seconds between rounds; a round that throws is reported and the loop goes on. */
export async function healthWatchV1(request:Readonly<{root:string;origin:string;store:string}>,ports:HealthRoundPortsV1={},limits:HealthPolicyV1=rules):Promise<void>{
 const sleep=ports.sleep??sleeper(ports.signal);
 while(!ports.signal?.aborted){
  try{await healthRoundV1(request,ports,limits);}catch(error){(ports.notice??(()=>{}))(healthTextV1("en","job.failed",{id:"-",reason:String((error as Error).message??error).slice(0,200)}));}
  await sleep(limits.schedule.pollSeconds*1000);
 }
}
