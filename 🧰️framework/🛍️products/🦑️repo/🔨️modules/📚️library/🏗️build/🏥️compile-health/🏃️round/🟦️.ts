import policy from "../🔣️.json" with {type:"json"};
import {createHash} from "node:crypto";
import reinstall from "../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};
import {brokenParseCargoV1} from "../../💥️broken/🟦️.ts";
import {brokenRunCheckV1} from "../../💥️broken/🏃️sweep/🟦️.ts";
import {brokenPeersV1,brokenSelfV1,type BrokenPeerV1,type BrokenSelfV1} from "../../💥️broken/🛰️shard/🟦️.ts";
import {readRustPolicyV1,rustGraphV1,rustJobsV1,type RustGraphV1} from "../../🦀️rust-change/🟦️.ts";
import {rustSourcePortV1} from "../../🦀️rust-change/🚦️gate/🟦️.ts";
import {healthArgumentsV1,healthCountsV1,healthMergeV1,healthPlanV1,healthReadRecordsV1,healthRecordJudgedV1,healthRevisionV1,healthShareV1,healthWriteRecordV1,type HealthJobRowV1,type HealthJobV1,type HealthLandingV1,type HealthOutcomeV1,type HealthPolicyV1,type HealthRecordV1,type HealthRevisionV1,type HealthRowV1} from "../🟦️.ts";
import {healthDigestV1,healthFailureHeldV1,healthFailureLatestV1,healthFailureNextV1,healthRefusalHeldV1,healthRefusedV1,type HealthFailureMemoryV1} from "../🚧️failures/🟦️.ts";
import type {HealthUnfitV1} from "../💪️fitness/🟦️.ts";
import {healthTextV1} from "../📖️texts/🟦️.ts";
import {healthDetailsOfCargoV1,healthTicketFactsV1,healthTicketFindV1,healthTicketPlanV1,healthTicketSyncV1,type HealthDetailV1,type HealthTicketFactV1,type HealthTicketResultV1} from "../🎫️tickets/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,hostWardenHoldsV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";

const rules=policy as HealthPolicyV1,rust=readRustPolicyV1(),AGENT="compile-health";

/** 🔌️ What one run of a job asks of the process port: the command line after the binary, the checkout it runs in, the environment, cancellation, the time limit (counting only the time the job computes, not its wait for capacity or a cargo lock, which `waitMilliseconds` bounds on top) and the operating system priority. */
export type HealthRunRequestV1=Readonly<{argv:readonly string[];cwd:string;environment:NodeJS.ProcessEnv;signal:AbortSignal;timeoutMilliseconds:number;priority:number;waitMilliseconds?:number;report?:(time:Readonly<{queuedMilliseconds:number;runningMilliseconds:number}>)=>void}>;
/** 🧯️ The cause of a job that failed without a compiler message: the first line that names an error (stack frames and capacity notices skipped) and the last line, else the last three lines. */
export const healthFaultV1=(stderr:string):string=>{
 const lines=stderr.split("\n").map(line=>line.trim()).filter(line=>line!==""&&!line.startsWith("[capacity]")),cause=lines.find(line=>!line.startsWith("at ")&&/\b(error|panic(ked)?|exception|cannot|not found)\b/i.test(line));
 return cause===undefined?lines.slice(-3).join(" "):[...new Set([cause,lines.at(-1)!])].join(" … ");
};

/** ⏱️ The fault of a job that ran out of time: the compile limit when the job computed that long, else the wait limit (it spent its time queued for capacity or a cargo lock), with the seconds it computed and waited. */
export const healthTimeoutFaultV1=(limit:number,runningMilliseconds:number,queuedMilliseconds:number):string=>{
 const ran=Math.round(runningMilliseconds/1000),waited=Math.round(queuedMilliseconds/1000);
 return ran>=limit?"the check did not finish in "+limit+" s of compiling (waited "+waited+" s for capacity or locks)":"the check did not get going: it waited "+waited+" s for capacity or locks and compiled only "+ran+" s of "+limit+" s";
};

/** 📌️ The checkout a round compiles: its root, its digest (empty when the live tree is used) and the environment that binds a command to it (the marker, the live root, the receipt, the workspace roots and the machine state of the live checkout); a view without `environment` binds the marker only. */
export type HealthViewV1=Readonly<{root:string;digest:string;environment?:Readonly<Record<string,string>>}>;

/** 🏷️ The crates of a job for a notice: the first three names and how many more. */
export const healthNamesV1=(crates:readonly string[]):string=>crates.slice(0,3).join(", ")+(crates.length>3?" +"+(crates.length-3):"");

/** 🔌️ The seams of a round; tests replace them, the defaults read the real landing records, the fleet store, the scheduler and run the real compiler at the lowest priority. */
export type HealthRoundPortsV1=Readonly<{
 now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;notice?:(line:string)=>void;languages?:readonly ("en"|"de")[];environment?:NodeJS.ProcessEnv;
 landings?:()=>readonly HealthLandingV1[];records?:(store:string)=>readonly HealthRecordV1[]|Promise<readonly HealthRecordV1[]>;publish?:(store:string,record:HealthRecordV1)=>void;
 snapshot?:(root:string)=>Promise<HealthViewV1>;graph?:(root:string)=>RustGraphV1;source?:(root:string,graph:RustGraphV1)=>(crate:string)=>string;
 self?:BrokenSelfV1;peers?:(store:string,nowMs:number,self:BrokenSelfV1)=>readonly BrokenPeerV1[];
 busy?:()=>Promise<boolean>;fitness?:()=>Promise<HealthUnfitV1|undefined>;run?:(request:HealthRunRequestV1)=>Promise<Readonly<{code:number;stdout:string;stderr:string}>|undefined>;
 tickets?:(input:HealthTicketInputV1)=>Promise<readonly HealthTicketResultV1[]>;
}>;
/** 🎫️ What the ticket port hears after a finished job: the live checkout, the facts per crate, the revision, this machine and the command of the job. */
export type HealthTicketInputV1=Readonly<{root:string;facts:readonly HealthTicketFactV1[];revision:HealthRevisionV1;origin:string;command:string}>;
/** 📨️ What a round is asked: the live checkout, this machine and its fleet store; `demand` runs now (no minimum round interval, no idle gate, no sharing: every job not done for this revision runs here), `family` keeps only the jobs of one family. */
export type HealthRoundRequestV1=Readonly<{root:string;origin:string;store:string;demand?:boolean;family?:string}>;
/** 🧾️ What a round did: `idle` (nothing left for this revision), `limited` (the last round began too recently), `waiting` (the machine is busy), `ran` (every job of this machine finished), `unfit` (the machine lacks the disk floor and claims nothing), `cancelled`. */
export type HealthRoundResultV1=Readonly<{state:"idle"|"limited"|"waiting"|"ran"|"unfit"|"cancelled";revision:HealthRevisionV1;ran:number;left:number;record?:HealthRecordV1}>;

type HealthSchedulerJobV1=Readonly<{priority:string;agents:readonly string[]}>;
type HealthSchedulerStateV1=Readonly<{queued:readonly HealthSchedulerJobV1[];running:readonly HealthSchedulerJobV1[]}>;
type HealthWaiterV1=Readonly<{request:Readonly<{priority:string}>}>;
/** 🎟️ What the busy check reads of a live capacity grant. */
export type HealthGrantV1=Readonly<{pid:number;operation:string;priority?:string}>;
/** 🌳️ What the busy check reads of a process. */
export type HealthProcessV1=Readonly<{pid:number;ppid:number;name:string}>;
type HealthBusyPortsV1=Readonly<{
 now?:()=>number;
 self?:number;
 grants?:(now:number)=>readonly HealthGrantV1[]|Promise<readonly HealthGrantV1[]>;
 processes?:()=>Promise<readonly HealthProcessV1[]>;
 state?:(now:number)=>Parameters<typeof hostWardenHoldsV1>[1];
 waiters?:(now:number)=>readonly HealthWaiterV1[];
 scheduler?:()=>Promise<HealthSchedulerStateV1>;
}>;

async function healthWardenStateV1(environment:NodeJS.ProcessEnv,now:number){
 const [{hostCapacityDirectoryV1},{readHostWardenStateV1}]=await Promise.all([
  import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts"),
  import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),
 ]);
 return readHostWardenStateV1(hostCapacityDirectoryV1(environment),now);
}

async function healthHostWaitersV1(environment:NodeJS.ProcessEnv,now:number):Promise<readonly HealthWaiterV1[]>{
 const [{hostCapacityDirectoryV1,readWaiters},{readHostCapacityPolicyV1},{default:buildPolicy}]=await Promise.all([
  import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts"),
  import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"),
  import("../../🔣️policy.json",{with:{type:"json"}}),
 ]);
 return readWaiters(hostCapacityDirectoryV1(environment),now,readHostCapacityPolicyV1(buildPolicy.hostCapacity),undefined,false);
}

/** 🪶️ The capacity classes of work nobody waits for; every other waiter, the `batch` builds of agents included, preempts a check. */
const OPPORTUNISTIC:ReadonlySet<string>=new Set(["background","speculative","lent","tooling"]);

/** 🏗️ Whether a foreground grant of another process is building now: a compiler runs in the tree of its holder. A dev server that only serves runs none, a holder that is gone has no tree, and the trees of this process and of its ancestors do not count. */
export function healthBuildRunningV1(grants:readonly HealthGrantV1[],processes:readonly HealthProcessV1[],self:number,limits:HealthPolicyV1["busy"]=rules.busy):boolean{
 const rows=new Map(processes.map(row=>[row.pid,row])),children=new Map<number,number[]>();
 for(const row of processes)children.set(row.ppid,[...children.get(row.ppid)??[],row.pid]);
 const tree=(root:number,seen=new Set<number>()):Set<number>=>{if(!seen.has(root)){seen.add(root);for(const child of children.get(root)??[])tree(child,seen);}return seen;};
 const own=tree(self);
 return grants.some(grant=>grant.priority===limits.priority&&!limits.idleOperations.includes(grant.operation)&&rows.has(grant.pid)&&!own.has(grant.pid)&&[...tree(grant.pid)].some(pid=>!own.has(pid)&&limits.compilers.includes((rows.get(pid)?.name??"").replace(/\.exe$/iu,""))));
}

async function healthHostGrantsV1(environment:NodeJS.ProcessEnv,now:number):Promise<readonly HealthGrantV1[]>{
 const [{hostCapacityDirectoryV1,readGrants},{readHostCapacityPolicyV1},{default:buildPolicy}]=await Promise.all([
  import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts"),
  import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"),
  import("../../🔣️policy.json",{with:{type:"json"}}),
 ]);
 return readGrants(hostCapacityDirectoryV1(environment),now,readHostCapacityPolicyV1(buildPolicy.hostCapacity),undefined,undefined,false);
}

async function healthProcessesV1():Promise<readonly HealthProcessV1[]>{
 return (await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧺️unmanaged/🟦️.ts")).readHostProcessRowsV1();
}

/** 🚦️ Holds opportunistic checks for physical pressure and higher-priority work queued or running on this host. */
export async function healthBusyV1(environment:NodeJS.ProcessEnv=process.env,ports:HealthBusyPortsV1={}):Promise<boolean>{
 const now=(ports.now??Date.now)(),wardenPolicy=HOST_WARDEN_POLICY_V1;
 const state=ports.state===undefined?await healthWardenStateV1(environment,now):ports.state(now);
 if(hostWardenHoldsV1(wardenPolicy,state,wardenPolicy.holdMinimumMegabytes,now))return true;
 const waiters=ports.waiters===undefined?await healthHostWaitersV1(environment,now):ports.waiters(now);
 if(waiters.some(waiter=>!OPPORTUNISTIC.has(waiter.request.priority)))return true;
 const grants=ports.grants===undefined?await healthHostGrantsV1(environment,now):await ports.grants(now);
 if(grants.some(grant=>grant.priority===rules.busy.priority&&!rules.busy.idleOperations.includes(grant.operation))&&healthBuildRunningV1(grants,await (ports.processes??healthProcessesV1)(),ports.self??process.pid))return true;
 const {queued,running}=await (ports.scheduler?.()??healthSchedulerStateV1(environment));
 const foreground=(job:HealthSchedulerJobV1)=>job.priority!=="background"&&(job.agents.length===0||job.agents.some(agent=>agent!==AGENT));
 return queued.some(foreground)||running.some(foreground);
}

async function healthSchedulerStateV1(environment:NodeJS.ProcessEnv):Promise<HealthSchedulerStateV1>{
 const [{SCHEDULER_POLICY_V1},{createFileSchedulerStoreV1,schedulerDirectoryV1}]=await Promise.all([import("../../🗓️scheduler/🟦️.ts"),import("../../🗓️scheduler/💾️store/🟦️.ts")]);
 return createFileSchedulerStoreV1(schedulerDirectoryV1(environment),SCHEDULER_POLICY_V1).snapshot();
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

/** 🏃️ Runs one round of the compile health schedule for the current tree revision (the newest landing): decides from the records of all machines whether a round is due (a new revision starts one only when the last round began at least `minimumRoundMinutes` ago), takes the jobs this machine owns (see `healthShareV1`), and runs them one after the other on a consistent source snapshot at the lowest priority, each only while the machine is idle and stopped (state `yielded`, retried later) when other work needs it. After every job the record of this machine is published, so a round survives a restart and the fleet status shows partial progress. A machine that is not fit claims nothing, says why in its record and withdraws its verdicts that name no compiler message. A job refused by the state of this machine is yielded to the other machines without a verdict; this machine takes it again at most `blockAfter` times per revision and stops the round after as many refusals in a row. Cancellable. */
export async function healthRoundV1(request:HealthRoundRequestV1,ports:HealthRoundPortsV1={},limits:HealthPolicyV1=rules):Promise<HealthRoundResultV1>{
 const now=ports.now??Date.now,languages=ports.languages??["en","de"],environment=ports.environment??process.env,notice=ports.notice??(()=>{});
 const say=(key:Parameters<typeof healthTextV1>[1],values:Record<string,string|number>|((language:"en"|"de")=>Record<string,string|number>)={})=>{for(const language of languages)notice(healthTextV1(language,key,typeof values==="function"?values(language):values));};
 const read=ports.records??(store=>healthReadRecordsV1(store,limits,ports.signal)),landings=(ports.landings??(()=>[]))(),revision=healthRevisionV1(landings,now(),limits),records=(await read(request.store)).map(record=>healthRecordJudgedV1(record,limits)),began=now();
 const current=records.filter(record=>record.revision.id===revision.id),active=current.filter(record=>record.unfit===undefined),own=current.find(record=>record.origin===request.origin);
 const done=new Set(current.flatMap(record=>record.jobs.filter(job=>job.state==="done").map(job=>job.id))),planned=Math.max(0,...current.map(record=>record.planned));
 const latestStart=Math.max(0,...records.filter(record=>record.unfit===undefined).map(record=>record.startedAtMs));
 const ordered=[...records].sort((a,b)=>a.revision.atMs-b.revision.atMs||a.atMs-b.atMs),before=new Map<string,HealthRowV1>(),covered:Record<string,number>={};
 for(const record of ordered){for(const row of record.rows)before.set(row.family+"\0"+row.crate,row);for(const [id,at] of Object.entries(record.covered))covered[id]=Math.max(covered[id]??0,at);}
 const send=(record:HealthRecordV1):HealthRecordV1=>{(ports.publish??((store,value)=>{healthWriteRecordV1(store,value,limits);}))(request.store,record);return record;};
 const assemble=(input:Readonly<{jobs:readonly HealthJobRowV1[];rows:readonly HealthRowV1[];unfit:HealthUnfitV1|undefined;startedAtMs:number;planned:number;digest:string}>):HealthRecordV1=>{
  const jobs=input.unfit===undefined?input.jobs:input.jobs.filter(job=>job.state==="done"||job.state==="yielded"),rows=input.unfit===undefined?input.rows:input.rows.filter(row=>row.crate!=="(cargo)");
  return send({version:1,origin:request.origin,atMs:now(),revision,...input.digest===""?{}:{digest:input.digest},startedAtMs:input.startedAtMs,planned:input.planned,jobs,covered,counts:healthCountsV1(jobs,rows),rows:rows.slice(0,limits.limits.maximumRows),...input.unfit===undefined?{}:{unfit:input.unfit}});
 };
 const sayUnfit=(found:HealthUnfitV1):void=>say("round.unfit",language=>({reason:found[language]}));
 let unfit=await ports.fitness?.();
 if(unfit!==undefined){
  sayUnfit(unfit);
  const record=assemble({jobs:own?.jobs??[],rows:own?.rows??[],unfit,startedAtMs:active.length>0?Math.min(...active.map(item=>item.startedAtMs)):latestStart||began,planned,digest:""});
  return {state:"unfit",revision,ran:0,left:Math.max(0,planned-done.size),record};
 }
 if(active.length>0&&done.size>=planned){say("round.idle",{revision:revision.id});return {state:"idle",revision,ran:0,left:0};}
 if(request.demand!==true&&active.length===0&&latestStart>0&&began-latestStart<limits.schedule.minimumRoundMinutes*60_000){say("round.limited",{minutes:Math.round((began-latestStart)/60_000),wait:Math.max(1,Math.round((limits.schedule.minimumRoundMinutes*60_000-(began-latestStart))/60_000))});return {state:"limited",revision,ran:0,left:0};}
 const startedAtMs=active.length>0?Math.min(...active.map(record=>record.startedAtMs)):began,busy=request.demand===true?async()=>false:ports.busy??(()=>healthBusyV1(environment)),sleep=ports.sleep??sleeper(ports.signal);
 if(await busy()){say("round.waiting",{left:planned===0?0:planned-done.size});return {state:"waiting",revision,ran:0,left:planned===0?0:planned-done.size};}
 const graph=(ports.graph??rustGraphV1)(request.root),readSource=(ports.source??((root,value)=>{const port=rustSourcePortV1(root,value,rust,false);return crate=>port.text(crate);}))(request.root,graph),sourceDigests=new Map<string,string>(),sourceOf=(crate:string):string=>{const text=readSource(crate);if(!sourceDigests.has(crate))sourceDigests.set(crate,createHash("sha256").update(text).digest("hex"));return text;},sourceDigest=(crate:string):string=>sourceDigests.get(crate)??(sourceOf(crate),sourceDigests.get(crate)!),plan=planOf(request.root+"\0"+revision.id,()=>healthPlanV1(graph,sourceOf,limits,rust));
 const digestOf=(job:HealthJobV1):string=>healthDigestV1(["source-sha256",environment.SEMIO_REPO_BINARY??"",...job.crates.map(crate=>crate+"\0"+sourceDigest(crate))]),latest=healthFailureLatestV1(current.map(record=>({jobs:record.jobs.filter(job=>job.state!=="yielded"||job.fault===undefined)}))),refused=new Map((own?.jobs??[]).map(row=>[row.id,row] as const)),held=new Set(plan.filter(job=>healthFailureHeldV1(latest.get(job.id),began,()=>digestOf(job))||healthRefusalHeldV1(refused.get(job.id),began,()=>digestOf(job),limits.failures)).map(job=>job.id));
 const refusers=new Map<string,Set<string>>();
 for(const record of active)for(const job of record.jobs)if(job.state==="yielded"&&job.fault!==undefined)refusers.set(job.id,(refusers.get(job.id)??new Set()).add(record.origin));
 const self=ports.self??brokenSelfV1(request.origin),peers=(ports.peers??((store,at,me)=>brokenPeersV1(store,at,me)))(request.store,began,self).map(peer=>current.some(record=>record.origin===peer.origin&&record.unfit!==undefined)?{...peer,idle:false}:peer),share=healthShareV1(request.family===undefined?plan:plan.filter(job=>job.family===request.family),new Set([...done,...held]),request.origin,request.demand===true?[]:peers,{startedAtMs,nowMs:began},limits,refusers);
 if(request.demand===true)say("round.demand",language=>({revision:revision.id,jobs:plan.length,mine:share.mine.length,family:request.family===undefined?"":healthTextV1(language,"round.family",{family:request.family})}));else say("round.begin",{revision:revision.id,jobs:plan.length,mine:share.mine.length});
 const tickets=ports.tickets??(input=>healthTicketSyncV1({...input,actions:healthTicketPlanV1(input.facts,slug=>healthTicketFindV1(input.root,slug,limits.tickets))},{run:argv=>brokenRunCheckV1({argv,cwd:input.root,environment,timeoutMilliseconds:limits.tickets.commandTimeoutSeconds*1000,priority:0},environment.SEMIO_REPO_BINARY??"repo")},limits.tickets));
 const view=share.mine.length===0?{root:request.root,digest:""}:await (ports.snapshot??(async root=>({root,digest:""})))(request.root);
 const childEnvironment={...environment,SEMIO_AGENT:AGENT,...request.demand===true?{}:{SEMIO_HOST_CAPACITY_PRIORITY:"background"},...view.environment??{SEMIO_SOURCE_SNAPSHOT:view.digest===""?"live":view.digest},...view.digest===""?{}:{[reinstall.optOut]:reinstall.optOutValue}};
 let rows:HealthRowV1[]=[...own?.rows??[]],jobs:HealthJobRowV1[]=[...own?.jobs??[]],ran=0,taken=0,failedNow=0,refusedInRow=0,firstFault:string|undefined,state:HealthRoundResultV1["state"]="ran",last:HealthRecordV1|undefined=own;
 const publish=():HealthRecordV1=>assemble({jobs,rows,unfit,startedAtMs,planned:plan.length,digest:view.digest});
 for(const job of share.mine){
  if(ports.signal?.aborted){state="cancelled";break;}
  if(await busy()){state="waiting";say("round.waiting",{left:share.mine.length-ran-taken});break;}
  unfit=await ports.fitness?.();
  if(unfit!==undefined){sayUnfit(unfit);state="unfit";last=publish();break;}
  if((await read(request.store)).some(record=>record.origin!==request.origin&&record.revision.id===revision.id&&record.jobs.some(row=>row.id===job.id&&row.state==="done"))){say("job.taken",{id:job.id});taken++;continue;}
  const names=healthNamesV1(job.crates);
  say("job.start",{id:job.id,family:job.family,crates:job.crates.length,names});
  const controller=new AbortController(),forward=():void=>controller.abort();
  ports.signal?.addEventListener("abort",forward,{once:true});
  const watch=healthYieldWatchV1(controller,busy,sleep,limits),begun=now();let timed:{queuedMilliseconds:number;runningMilliseconds:number}={queuedMilliseconds:0,runningMilliseconds:0};
  const free=Math.floor(self.freeMegabytes),argv=healthArgumentsV1(job,rustJobsV1(free,rust),rust),outcome=await (ports.run??(input=>brokenRunCheckV1(input,environment.SEMIO_REPO_BINARY??"repo")))({argv,cwd:view.root,environment:childEnvironment,signal:controller.signal,timeoutMilliseconds:limits.schedule.jobTimeoutSeconds*1000,waitMilliseconds:limits.schedule.jobWaitSeconds*1000,report:time=>{timed=time;},priority:limits.schedule.priority});
  watch.stop();ports.signal?.removeEventListener("abort",forward);
  const seconds=Math.round((now()-begun)/10)/100,row=(jobState:HealthJobRowV1["state"],code:number,memory?:HealthFailureMemoryV1):HealthJobRowV1=>({id:job.id,family:job.family,state:jobState,crates:job.crates.length,seconds,code,atMs:now(),...memory===undefined?{}:{failures:memory.failures,digest:memory.digest,untilMs:memory.untilMs,fault:memory.fault}});
  const remember=(fault:string):HealthFailureMemoryV1=>{
   const memory=healthFailureNextV1(latest.get(job.id),{fault,digest:digestOf(job),nowMs:now()},limits.failures),reason=fault.slice(0,limits.limits.messageCharacters),minutes=Math.max(1,Math.round((memory.untilMs-now())/60000));
   if(memory.retryable)say("job.retry",{id:job.id,names,reason,minutes});else if(memory.state==="blocked")say("job.blocked",{id:job.id,names,failures:memory.failures,reason,hours:Math.round(limits.failures.blockedSeconds/360)/10});else say("job.paused",{id:job.id,names,failures:memory.failures,reason,minutes});
   return memory;
  };
  if(ports.signal?.aborted){state="cancelled";break;}
  const refuse=(code:number,fault:string):void=>{
   const digest=digestOf(job),previous=jobs.find(item=>item.id===job.id&&item.state==="yielded"&&item.digest===digest),reason=fault.slice(0,limits.limits.messageCharacters);
   say("job.refused",{id:job.id,names,reason});
   jobs=[...jobs.filter(item=>item.id!==job.id),row("yielded",code,{state:"failed",failures:(previous?.failures??0)+1,digest,untilMs:now()+limits.failures.retryPauseSeconds*1000,fault:fault.slice(0,limits.failures.keyCharacters*2),retryable:true})];
  };
  let result:HealthOutcomeV1,details:ReadonlyMap<string,readonly HealthDetailV1[]>=new Map();
  if(watch.yielded()){say("job.yielded",{id:job.id});jobs=[...jobs.filter(item=>item.id!==job.id),row("yielded",-1)];last=publish();state="waiting";break;}
  const parsed=brokenParseCargoV1(outcome?.stdout??"",[view.root,request.root]),timeout=outcome===undefined?healthTimeoutFaultV1(limits.schedule.jobTimeoutSeconds,timed.runningMilliseconds,timed.queuedMilliseconds):undefined;
  const cause=timeout??(outcome!.code!==0&&parsed.errors.size===0?healthFaultV1(outcome!.stderr):undefined);
  if(cause!==undefined&&healthRefusedV1(outcome?.code??-1,cause,limits.failures)){
   refuse(outcome?.code??-1,cause);last=publish();
   if(++refusedInRow<limits.failures.blockAfter)continue;
   say("round.refusing",{count:refusedInRow});state="waiting";break;
  }
  refusedInRow=0;
  if(outcome===undefined){failedNow++;firstFault??="timeout";say("job.failed",{id:job.id,names,reason:"timeout"});const memory=remember(timeout!);jobs=[...jobs.filter(item=>item.id!==job.id),row(memory.state,-1,memory)];result={job,state:"failed",seconds,code:-1,errors:new Map(),built:new Set(),fault:timeout!};}
  else{
   details=healthDetailsOfCargoV1(outcome.stdout,[view.root,request.root],limits.tickets,limits.limits.messageCharacters);
   const fault=parsed.built.size===0?cause:undefined;
   const memory=fault===undefined?undefined:(failedNow++,firstFault??=fault.slice(0,limits.limits.messageCharacters),say("job.failed",{id:job.id,names,reason:fault.slice(0,limits.limits.messageCharacters)}),remember(fault));
   if(fault===undefined)say("job.done",{id:job.id,names,seconds,broken:parsed.errors.size});
   jobs=[...jobs.filter(item=>item.id!==job.id),row(memory===undefined?"done":memory.state,outcome.code,memory)];
   result={job,state:fault===undefined?"done":"failed",seconds,code:outcome.code,errors:parsed.errors,built:parsed.built,...fault===undefined?{}:{fault}};
  }
  const merged=healthMergeV1({before:[...before.values()],covered,revision,outcomes:[result],landings,graph},limits);
  rows=[...rows.filter(item=>!(item.family===job.family&&(job.crates.includes(item.crate)||item.crate==="(cargo)"&&item.workspace===job.workspace))),...merged.rows];
  Object.assign(covered,merged.covered);ran++;
  last=publish();
  if(limits.tickets.enabled&&result.state==="done")try{
   const facts=healthTicketFactsV1({job,state:result.state,errors:result.errors,built:result.built,details,blame:crate=>merged.rows.find(item=>item.crate===crate)?.blame},limits.tickets);
   for(const done of await tickets({root:request.root,facts,revision,origin:request.origin,command:argv.join(" ")}))if(done.failed===undefined)say("ticket.done",{kind:done.kind,slug:done.slug,id:done.id===undefined?"":" ("+done.id+")"});else say("ticket.failed",{kind:done.kind,slug:done.slug,reason:done.failed});
  }catch(error){say("ticket.failed",{kind:"sync",slug:job.id,reason:String((error as Error)?.message??error).slice(0,limits.limits.messageCharacters)});}
 }
 if(last===undefined)last=publish();
 if(failedNow>0)say(failedNow===ran?"round.dead":"round.faults",{failed:failedNow,ran,reason:firstFault??""});
 say("round.summary",{broken:last.counts.broken,blocked:last.counts.blocked,revision:revision.id});
 return {state,revision,ran,left:share.mine.length-ran-taken,record:last};
}

/** 🔁️ Runs rounds again and again until cancelled, pausing the declared seconds between rounds; a round that throws is reported and the loop goes on. */
export async function healthWatchV1(request:HealthRoundRequestV1,ports:HealthRoundPortsV1={},limits:HealthPolicyV1=rules):Promise<void>{
 const sleep=ports.sleep??sleeper(ports.signal);
 while(!ports.signal?.aborted){
  try{await healthRoundV1(request,ports,limits);}catch(error){(ports.notice??(()=>{}))(healthTextV1("en","job.failed",{id:"-",names:"-",reason:String((error as Error).message??error).slice(0,200)}));}
  await sleep(limits.schedule.pollSeconds*1000);
 }
}
