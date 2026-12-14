import {liveChildPidsV1,treeCpuMillisecondsV1}from"../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import watchdogSchema from"../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🧬️schema/🔣️.json" with{type:"json"};
import{refuseProcessV1}from"../../📖️texts/🟦️.ts";
import type{RepoErrorV1}from"../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};
import{execFileSync}from"node:child_process";
import{basename}from"node:path";
const policy=Object.freeze({...schema.definitions.Policy.const}),treeWork=watchdogSchema.definitions.Policy.const.treeWorkMinimumMilliseconds;
/** 🔐️ The policy of the consent stall rule, from the schema. */
export const CONSENT_STALL_POLICY_V1=policy;
/** 🙋️ What a check found: the consent is pending (`waiting`) or refused (`denied`) for a protected `folder`, at `place` when known, or a native tree made no progress for its whole window (`stalled`, with the `processState` of the tree). */
export type ConsentStallVerdictV1=Readonly<{state:"waiting"|"denied"|"stalled";folder:string;place?:string;processState?:string}>;
/** 🔎️ Asks whether the consent of the checkout is missing; answers `undefined` when it is not (a check that fails or never answers is no verdict). */
export type ConsentStallCheckV1=(signal:AbortSignal)=>Promise<ConsentStallVerdictV1|undefined>;
/** 🔌️ Supplies a consent check for a native command's working directory. */
export type ConsentStallDefaultV1=(cwd:string)=>Readonly<{root:string;check:ConsentStallCheckV1}>|undefined;
let defaultConsentV1:ConsentStallDefaultV1|undefined;
/** 🧷️ Registers the host's default native consent check. */
export function registerConsentStallDefaultV1(factory:ConsentStallDefaultV1|undefined):void{defaultConsentV1=factory;}
/** 🧭️ Resolves the registered native consent check for a working directory. */
export function consentStallDefaultV1(cwd:string):ReturnType<ConsentStallDefaultV1>{return defaultConsentV1?.(cwd);}
/** 📜️ The single pure rule: the consent is asked once the child tree made no progress for the no-progress window and the last ask is at least one cooldown old (or there was none). @see ./🧬️schema/🔣️.json */
export function consentStallDueV1(facts:Readonly<{idleMilliseconds:number;sinceCheckMilliseconds:number|null}>,noProgressMilliseconds:number=policy.noProgressMilliseconds,checkCooldownMilliseconds:number=policy.checkCooldownMilliseconds):boolean{
 return facts.idleMilliseconds>=noProgressMilliseconds&&(facts.sinceCheckMilliseconds===null||facts.sinceCheckMilliseconds>=checkCooldownMilliseconds);
}
/** 🕰️ The no-progress window: the environment value when it is a whole number of at least one second, else the schema's. */
export function consentStallWindowV1(environment:Readonly<Record<string,string|undefined>>=process.env):number{const value=Number(environment[policy.noProgressEnvironment]);return Number.isSafeInteger(value)&&value>=1000?value:policy.noProgressMilliseconds;}
/** 🧫️ One sampler of a child tree: it answers whether the tree did work since the last sample, which is CPU growth of at least the watchdog's work minimum (summed over the child and its descendants) or output since the previous sample; a table or time that cannot be read counts as work, so an unobservable tree is never judged idle. */
export function createConsentStallSamplerV1(options:Readonly<{pid:number;children?:(pid:number)=>readonly number[]|undefined;cpu?:(pids:readonly number[])=>number|undefined;activityAt?:()=>number}>):(clock:number)=>boolean{
 const children=options.children??liveChildPidsV1,cpu=options.cpu??treeCpuMillisecondsV1,activityAt=options.activityAt??(()=>0);let baseline:number|undefined,previous=-Infinity;
 return clock=>{
  const output=activityAt()>previous;previous=clock;
  const descendants=children(options.pid),used=descendants===undefined?undefined:cpu([options.pid,...descendants]);
  if(used===undefined||baseline===undefined||used<baseline||used-baseline>=treeWork){baseline=used;return true;}
  return output;
 };
}
/** 🩺️ One watcher: every `step` takes a sample and, when the rule says so, asks the check once; a pending or denied consent is handed to `onVerdict` exactly once. */
export function createConsentStallWatcherV1(options:Readonly<{sample:(clock:number)=>boolean;check:ConsentStallCheckV1;onVerdict:(verdict:ConsentStallVerdictV1)=>void;now?:()=>number;noProgressMilliseconds?:number;checkCooldownMilliseconds?:number;signal?:AbortSignal}>):Readonly<{step:()=>Promise<void>}>{
 const now=options.now??Date.now,window=options.noProgressMilliseconds??policy.noProgressMilliseconds,cooldown=options.checkCooldownMilliseconds??policy.checkCooldownMilliseconds,controller=new AbortController();
 let lastWork=now(),lastCheck:number|null=null,asking=false,done=false;
 options.signal?.addEventListener("abort",()=>controller.abort(),{once:true});
 return Object.freeze({step:async()=>{
  if(done||asking)return;
  const clock=now();
  if(options.sample(clock)){lastWork=clock;return;}
  if(!consentStallDueV1({idleMilliseconds:clock-lastWork,sinceCheckMilliseconds:lastCheck===null?null:clock-lastCheck},window,cooldown))return;
  asking=true;lastCheck=clock;
  try{const verdict=await options.check(controller.signal);if(verdict!==undefined&&!done&&!controller.signal.aborted){done=true;options.onVerdict(verdict);}}catch{}finally{asking=false;}
 }});
}
/** ▶️ Starts the watch of one running child and returns its stop: sampling every `sampleMilliseconds` (the interval never keeps the process alive). */
export function startConsentStallWatchV1(options:Readonly<{pid:number;check:ConsentStallCheckV1;onVerdict:(verdict:ConsentStallVerdictV1)=>void;activityAt?:()=>number;noProgressMilliseconds?:number;sampleMilliseconds?:number;checkCooldownMilliseconds?:number;children?:(pid:number)=>readonly number[]|undefined;cpu?:(pids:readonly number[])=>number|undefined;now?:()=>number}>):()=>void{
 const controller=new AbortController(),watcher=createConsentStallWatcherV1({sample:createConsentStallSamplerV1({pid:options.pid,children:options.children,cpu:options.cpu,activityAt:options.activityAt}),check:options.check,onVerdict:options.onVerdict,now:options.now,noProgressMilliseconds:options.noProgressMilliseconds,checkCooldownMilliseconds:options.checkCooldownMilliseconds,signal:controller.signal});
 const timer=setInterval(()=>{void watcher.step();},options.sampleMilliseconds??policy.sampleMilliseconds);timer.unref();
 return()=>{clearInterval(timer);controller.abort();};
}
/** 🧱️ Whether a program is a native step (cargo, rustc, a compiler driver or a linker), judged by its file name: only those get the stall watch, a script that waits is not a stall. */
export function nativeStepV1(program:string):boolean{
 const name=basename(program.replace(/\\/gu,"/")).toLowerCase().replace(/\.exe$/u,"");
 return(policy.nativePrograms as readonly string[]).includes(name);
}
/** 🕰️ The window of the native stall: the environment value when it is a whole number of at least one second, else the schema's. */
export function nativeStallWindowV1(environment:Readonly<Record<string,string|undefined>>=process.env):number{const value=Number(environment[policy.nativeStallEnvironment]);return Number.isSafeInteger(value)&&value>=1000?value:policy.nativeStallMilliseconds;}
/** 🔬️ The process state of a stalled tree as rows of the process table (pid, parent, state, wait channel, elapsed and CPU time, command), bounded by the policy; `unavailable` where no `ps` answers. */
export function processStateV1(pids:readonly number[],run:(pids:readonly number[])=>string|undefined=table):string{
 const text=pids.length===0?undefined:run(pids);
 if(text===undefined||text.trim()==="")return"unavailable";
 return text.split(/\r?\n/u).map(row=>row.trim()).filter(row=>row!=="").slice(0,policy.processStateRows).map(row=>row.slice(0,policy.processStateCharacters)).join("\n");
}
function table(pids:readonly number[]):string|undefined{
 if(process.platform==="win32")return undefined;
 try{return execFileSync("ps",["-o","pid=,ppid=,stat=,wchan=,etime=,time=,command=","-p",pids.join(",")],{encoding:"utf8",timeout:3000,stdio:["ignore","pipe","ignore"]});}catch{return undefined;}
}
/** ▶️ Starts the native stall watch of one running child and returns its stop: a tree that used no CPU and wrote no output for the whole window is handed to `onVerdict` once as `stalled` with its process state, no matter why it waits (a consent is asked about by the consent watch, which has the shorter window). */
export function startNativeStallWatchV1(options:Readonly<{pid:number;onVerdict:(verdict:ConsentStallVerdictV1)=>void;activityAt?:()=>number;noProgressMilliseconds?:number;sampleMilliseconds?:number;children?:(pid:number)=>readonly number[]|undefined;cpu?:(pids:readonly number[])=>number|undefined;now?:()=>number;table?:(pids:readonly number[])=>string|undefined}>):()=>void{
 const children=options.children??liveChildPidsV1;
 return startConsentStallWatchV1({pid:options.pid,children:options.children,cpu:options.cpu,activityAt:options.activityAt,now:options.now,noProgressMilliseconds:options.noProgressMilliseconds??nativeStallWindowV1(),sampleMilliseconds:options.sampleMilliseconds,checkCooldownMilliseconds:0,onVerdict:options.onVerdict,check:async()=>({state:"stalled",folder:"",processState:processStateV1([options.pid,...children(options.pid)??[]],options.table)})});
}
/** 🙋️ The retryable refusal of a command that macOS parked behind a consent: code `consent` (exit status 4), `execution.consent-waiting` or `execution.consent-denied`. */
export function consentStallRefusalV1(label:string,root:string,verdict:ConsentStallVerdictV1,windowMilliseconds:number=nativeStallWindowV1()):RepoErrorV1{
 if(verdict.state==="stalled")return refuseProcessV1("stalled","execution.stalled",{label,minutes:Math.max(1,Math.round(windowMilliseconds/60000)),state:verdict.processState??"unavailable"});
 return verdict.state==="denied"?refuseProcessV1("consent","execution.consent-denied",{label,folder:verdict.folder,root,place:verdict.place??root}):refuseProcessV1("consent","execution.consent-waiting",{label,folder:verdict.folder,root});
}
