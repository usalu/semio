import{mkdir,readFile,rename,rm,writeFile}from"node:fs/promises";
import{dirname,join}from"node:path";
import{compileJsonSchemaSubset}from"../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{replaceOriginFileV1,storePathsV1}from"../../📒️journal/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🐕️ The declared bounds and names of the apply-stall watchdog.
 * @see ./🧬️schema/🔣️.json */
export const APPLY_STALL_POLICY_V1=schema.definitions.Policy.const;
export type ApplyStallPolicyV1=typeof APPLY_STALL_POLICY_V1;
export type ApplyStallRecordV1=Readonly<{version:1;originId:string;pid:number;atMs:number;staleMs:number;phase:string|null;open:readonly ApplyOpenV1[];activity:string;behind:readonly ApplyBehindV1[];queued:number;action:"restart"|"paused";forcedExit:boolean}>;
export type ApplyOpenV1=Readonly<{label:string;sinceMs:number}>;
export type ApplyCutV1=Readonly<{segment:number;bytes:number}>;
export type ApplyBehindV1=Readonly<{origin:string;head:ApplyCutV1;cursor:ApplyCutV1|null}>;
export type ApplyObservationV1=Readonly<{token:string;behind:readonly ApplyBehindV1[]}>;
export type ApplyStallStateV1=Readonly<{token:string|null;sinceMs:number}>;

const policy=APPLY_STALL_POLICY_V1,recordSchema=compileJsonSchemaSubset({$ref:"#/definitions/Record"},schema);

/** 🧮️ The pure rule: the apply loop is stalled when, for `staleMs`, some origin was ahead of the cursors (`behind` > 0) and the token of cursors and queue did not change. `behind` null (not following) and `0` (caught up) restart the clock, so an idle fleet or a paused sync is never a stall. */
export function applyStallStepV1(state:ApplyStallStateV1,now:number,token:string,behind:number|null,staleMs:number=policy.staleMs):Readonly<{state:ApplyStallStateV1;stalled:boolean}>{
 if(behind===null||behind===0||state.token!==token)return {state:{token,sinceMs:now},stalled:false};
 return {state,stalled:now-state.sinceMs>=staleMs};
}

/** 🧭️ The awaits of the apply path that are open right now. `enter` is a map insert and the returned closure a delete: cheap enough for every await. An await that never returns stays listed, which names it in the record of the stall. */
export type ApplyPhaseV1=Readonly<{enter(label:string):()=>void;open():readonly ApplyOpenV1[]}>;

/** 🏭️ Creates the tracker of open awaits (`now` is the wall clock). */
export function createApplyPhaseV1(now:()=>number=Date.now):ApplyPhaseV1{
 const open=new Map<number,ApplyOpenV1>();
 let next=0;
 return {
  enter(label){const id=++next;open.set(id,{label:label.slice(0,64),sinceMs:now()});return()=>{open.delete(id);};},
  open:()=>[...open.values()].sort((left,right)=>left.sinceMs-right.sinceMs).slice(0,policy.maximumInflight),
 };
}

/** ⏱️ The typed failure of an await that exceeded its declared bound (`stepMs`): the label of the await and the bound in both languages. */
export class ApplyStepTimeoutV1 extends Error{
 readonly label:string;
 readonly milliseconds:number;
 constructor(label:string,milliseconds:number){
  super(`${policy.stepFailureKind}: ${label} did not finish within ${milliseconds} ms / ${label} nicht innerhalb von ${milliseconds} ms beendet`);
  this.name="ApplyStepTimeoutV1";this.label=label;this.milliseconds=milliseconds;
 }
}

/** 🚧️ Runs one await of the apply path under its bound. A call into a wedged volume cannot be cancelled, so the caller stops waiting (typed `ApplyStepTimeoutV1`) while the call itself stays listed nowhere: its label leaves the open set, the failure is the evidence. */
export async function boundApplyStepV1<T>(phase:ApplyPhaseV1,label:string,work:()=>Promise<T>,milliseconds:number=policy.stepMs,schedule:StepSchedulerV1=realStepSchedulerV1):Promise<T>{
 const leave=phase.enter(label);
 let cancel:(()=>void)|undefined;
 try{
  return await Promise.race([work(),new Promise<never>((_,reject)=>{cancel=schedule(()=>{reject(new ApplyStepTimeoutV1(label,milliseconds));},milliseconds);})]);
 }finally{cancel?.();leave();}
}

/** ⏱️ Arms one timeout and returns its cancellation: injected by tests (a clock that runs faster than the wall) so a slow host never decides a verdict. */
export type StepSchedulerV1=(fire:()=>void,milliseconds:number)=>()=>void;

/** ⏱️ The scheduler of the daemon: a real, unreferenced timer. */
export const realStepSchedulerV1:StepSchedulerV1=(fire,milliseconds)=>{const timer=setTimeout(fire,milliseconds);timer.unref?.();return ()=>clearTimeout(timer);};

/** 🏁️ Resolves with the work or, after `milliseconds`, with `fallback`: an observation that hangs counts as unobserved, never as progress. */
export async function withinApplyStallProbeV1<T,F>(work:Promise<T>,milliseconds:number,fallback:F):Promise<T|F>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{return await Promise.race([work,new Promise<F>(done=>{timer=setTimeout(()=>{done(fallback);},milliseconds);timer.unref?.();})]);}
 finally{clearTimeout(timer);}
}

/** 🔬️ Digest-free token of what the apply loop moves: every cursor, the size of the incoming queue and the number of finished publish rounds (publishing is progress). */
export function applyStallTokenV1(cursors:Readonly<Record<string,ApplyCutV1>>,queued:number,published:number=0):string{
 let text=`${queued}/${published}`;
 for(const origin of Object.keys(cursors).sort()){const cut=cursors[origin]!;text+=`|${origin}:${cut.segment}:${cut.bytes}`;}
 return text;
}

/** 🧾️ Checks the closed shape of a record. */
export function isApplyStallRecordV1(value:unknown):value is ApplyStallRecordV1{return recordSchema.validate(value).length===0;}

/** 📮️ Writes the record to `.cache/f/apply-stall.json` first (so the agent on the machine reads it while the store stalls) and then, within `probeMs`, to `origins/<origin>/apply-stall.json`. Never throws. */
export async function writeApplyStallV1(storeRoot:string,worktree:string,record:ApplyStallRecordV1):Promise<void>{
 const text=JSON.stringify(record),local=join(worktree,".cache","f",policy.localName),temporary=`${local}.${process.pid}.tmp`;
 try{await mkdir(dirname(local),{recursive:true});await writeFile(temporary,text);await rename(temporary,local);}catch{await rm(temporary,{force:true}).catch(()=>{});}
 await withinApplyStallProbeV1(replaceOriginFileV1(storeRoot,record.originId,policy.recordName,text).catch(()=>undefined),policy.probeMs,undefined);
}

/** 👀️ Reads the record of an origin from the store; `undefined` when missing, torn or not of the closed shape. */
export async function readApplyStallV1(storeRoot:string,originId:string):Promise<ApplyStallRecordV1|undefined>{
 try{
  const value:unknown=JSON.parse(await readFile(join(storePathsV1(storeRoot).origins,originId,policy.recordName),"utf8"));
  return isApplyStallRecordV1(value)?value:undefined;
 }catch{return undefined;}
}

/** 🔔️ Whether a record is recent enough to be reported to the fleet (`reportMs`). */
export const applyStallReportableV1=(record:ApplyStallRecordV1|undefined,now:number):record is ApplyStallRecordV1=>record!==undefined&&now-record.atMs<policy.reportMs;

export type ApplyStallPortsV1=Readonly<{
 originId:string;
 pid:number;
 now:()=>number;
 observe:()=>Promise<ApplyObservationV1|null>;
 phase:ApplyPhaseV1;
 activity:()=>string;
 queued:()=>number;
 previousAtMs:number|undefined;
 forcedExit:()=>boolean;
 write:(record:ApplyStallRecordV1)=>Promise<void>;
 restart:()=>void;
 policy?:ApplyStallPolicyV1;
}>;
export type ApplyStallWatchV1=Readonly<{tick():Promise<ApplyStallRecordV1|undefined>;close():void;start(signal:AbortSignal):void}>;

/** 🐕️ The watchdog: every `pollMs` it observes the heads against the cursors; on a stall it writes the record (the innermost (newest) open await is the phase), asks for the restart and stays quiet for `restartPauseMs`. A restart requested less than `restartPauseMs` before the daemon started is not repeated: the record is the evidence (`paused`), so a head that no reader can ever apply does not restart the machine in a loop. Ticks never overlap. */
export function createApplyStallWatchV1(ports:ApplyStallPortsV1):ApplyStallWatchV1{
 const limits=ports.policy??policy;
 let state:ApplyStallStateV1={token:null,sinceMs:ports.now()},quietUntil=0,running=false,timer:ReturnType<typeof setInterval>|undefined;
 const tick=async():Promise<ApplyStallRecordV1|undefined>=>{
  if(running)return undefined;
  running=true;
  try{
   const observed=await ports.observe(),now=ports.now();
   const step=applyStallStepV1(state,now,observed?.token??"",observed===null?null:observed.behind.length,limits.staleMs);
   state=step.state;
   if(!step.stalled||observed===null||now<quietUntil)return undefined;
   quietUntil=now+limits.restartPauseMs;
   const open=ports.phase.open(),paused=ports.previousAtMs!==undefined&&now-ports.previousAtMs<limits.restartPauseMs;
   const record:ApplyStallRecordV1={version:1,originId:ports.originId,pid:ports.pid,atMs:now,staleMs:now-step.state.sinceMs,phase:open[open.length-1]?.label??null,open,activity:ports.activity(),behind:observed.behind.slice(0,limits.maximumBehind),queued:ports.queued(),action:paused?"paused":"restart",forcedExit:ports.forcedExit()};
   await ports.write(record).catch(()=>{});
   if(!paused)ports.restart();
   return record;
  }finally{running=false;}
 };
 return {
  tick,
  start(signal){
   if(timer!==undefined||signal.aborted)return;
   timer=setInterval(()=>{void tick().catch(()=>{});},limits.pollMs);
   timer.unref?.();
   signal.addEventListener("abort",()=>{clearInterval(timer);timer=undefined;},{once:true});
  },
  close(){clearInterval(timer);timer=undefined;},
 };
}
