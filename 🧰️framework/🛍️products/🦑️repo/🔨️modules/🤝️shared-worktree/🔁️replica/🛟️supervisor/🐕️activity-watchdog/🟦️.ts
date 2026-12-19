/** 🐕️ The stall watchdog of the boot stage: it judges the activity record of its own origin and restarts the daemon (the child of the stage, never the stage) when the daemon claims work but made no progress for the declared bound, rate limited and with a fleet blocker for every restart and every refused restart. The boot stage loads this file by a dynamic import, so a missing or broken module only means no watchdog.
 * @see ./🧬️schema/🔣️.json
 * @see ../🟦️.ts
 * @see ../../../🩺️attest/🧬️schema/🔣️.json `Activity` */
import {readFileSync,renameSync,writeFileSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const ACTIVITY_WATCHDOG_POLICY_V1=schema.definitions.Policy.const;
const report=schema.definitions.Report.const;
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""));

/** 📄️ The fields of the activity record the watchdog reads. */
export type ActivityRecordV1=Readonly<{stage:string;done:number;total:number;progressMs:number;sinceMs:number;wallMs:number;startedMs:number}>;
export type ActivityVerdictV1="invalid"|"foreign"|"stale"|"paused"|"idle"|"ok"|"stalled";
export type ActivityPolicyV1=Readonly<{stallMs:number;freshMs:number}>;
export type RestartVerdictV1="allowed"|"cooldown"|"budget";

const count=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0;

/** ⏱️ The bound of the stall in milliseconds: `SEMIO_FLEET_BOOT_ACTIVITY_STALL_MS` when it is a non-negative number (0 turns the watchdog off), else the policy. */
export function activityStallLimitV1(environment:Readonly<Record<string,string|undefined>>):number{
 const raw=environment.SEMIO_FLEET_BOOT_ACTIVITY_STALL_MS,value=raw===undefined||raw===""?NaN:Number(raw);
 return Number.isFinite(value)&&value>=0?Math.floor(value):ACTIVITY_WATCHDOG_POLICY_V1.stallMs;
}

/** 🧮️ The verdict on one activity record at `nowMs` of the machine, for the daemon spawned at `spawnMs`. Order of the rules: a record that is no closed record is `invalid`; one written by an earlier daemon (`startedMs` before `spawnMs`) is `foreign`; one older than `freshMs` is `stale` (a writer that stopped is judged by the beat watchdogs); a stage of `pausedStages` is `paused` (an outside cause: the sync switch is off, the store does not answer). With paths left in the queue (`done` < `total`) the daemon claims work and is `stalled` when `progressMs` is `stallMs` behind `wallMs`; with nothing queued the pause of the loop is `idle`, and any other stage is `stalled` only when that one stage stood still for `stallMs` (`sinceMs`). A `stallMs` of 0 never stalls. All times of the record are of the machine itself, so they are only compared with each other and with `nowMs` of the same machine.
 * @see ./🧬️schema/🔣️.json `Verdict` */
export function activityVerdictV1(record:unknown,nowMs:number,spawnMs:number,policy:ActivityPolicyV1=ACTIVITY_WATCHDOG_POLICY_V1):ActivityVerdictV1{
 const value=record as Partial<ActivityRecordV1>|null|undefined;
 if(typeof value!=="object"||value===null||typeof value.stage!=="string"||!count(value.done)||!count(value.total)||!count(value.progressMs)||!count(value.sinceMs)||!count(value.wallMs)||!count(value.startedMs))return "invalid";
 if(value.startedMs<spawnMs)return "foreign";
 if(nowMs-value.wallMs>policy.freshMs)return "stale";
 if((ACTIVITY_WATCHDOG_POLICY_V1.pausedStages as readonly string[]).includes(value.stage))return "paused";
 if(policy.stallMs<=0)return "ok";
 if(value.done<value.total)return value.wallMs-value.progressMs>=policy.stallMs?"stalled":"ok";
 if((ACTIVITY_WATCHDOG_POLICY_V1.idleStages as readonly string[]).includes(value.stage))return "idle";
 return value.wallMs-value.sinceMs>=policy.stallMs?"stalled":"ok";
}

/** 🚦️ Whether another restart is allowed at `nowMs` given the times of the earlier restarts: `budget` when `maximumPerWindow` restarts happened within `windowMs`, `cooldown` when the latest was less than `cooldownMs` ago (a time in the future counts as recent), else `allowed`. */
export function activityRestartVerdictV1(history:readonly number[],nowMs:number,policy:Readonly<{windowMs:number;maximumPerWindow:number;cooldownMs:number}>=ACTIVITY_WATCHDOG_POLICY_V1):RestartVerdictV1{
 if(history.filter(at=>nowMs-at<policy.windowMs).length>=policy.maximumPerWindow)return "budget";
 return history.some(at=>nowMs-at<policy.cooldownMs)?"cooldown":"allowed";
}

/** 📮️ The fleet-scoped blocker request of one stall: the same fault on many workers is one blocker (the summary names no stage, number or origin), `degrading` after a restart and `blocking` when the limit refused it. */
export function activityBlockerRequestV1(origin:string,state:"restarted"|"limited",detail:Readonly<{stage:string;minutes:number;left:number;total:number;reason:string}>):Readonly<{agent:string;summary:string;detail:string;category:string;severity:string;area:string;suggestion:{summary:string;kind:string;scope:string};evidence:string[]}>{
 const row=report.states[state],evidence=fill(report.evidencePath,{origin});
 const lines=[fill(report.notices[state==="restarted"?"restart":"limited"].en,detail),fill(report.notices[state==="restarted"?"restart":"limited"].de,detail)].join("\n");
 return {agent:report.agent,summary:row.summary,detail:lines,category:report.category,severity:row.severity,area:report.area,suggestion:{summary:`${fill(row.suggestion.en,{...detail,evidence})} / ${fill(row.suggestion.de,{...detail,evidence})}`,kind:report.suggestionKind,scope:report.scope},evidence:[evidence]};
}

/** 🔌️ The effects of one watchdog: the origin and the store it judges, the clock, the time its daemon was spawned, the blockers submission, the log and the restart of the daemon. */
export type ActivityWatchdogPortsV1=Readonly<{root:string;origin:string;store:string;storeMs:number;stallMs:number;spawnMs:number;now():number;submit(request:ReturnType<typeof activityBlockerRequestV1>):unknown;say(line:string):void;restart(reason:string):void}>;

const historyFile=(root:string):string=>join(root,".cache","f","boot",ACTIVITY_WATCHDOG_POLICY_V1.historyFile);

/** 📜️ The times of the earlier restarts (`historyFile`), oldest first and bounded by `historyLimit`; unreadable means none. */
export function readActivityRestartsV1(root:string):number[]{
 try{const value=JSON.parse(readFileSync(historyFile(root),"utf8")) as {restarts?:unknown};return Array.isArray(value.restarts)?value.restarts.filter(count).slice(-ACTIVITY_WATCHDOG_POLICY_V1.historyLimit):[];}catch{return [];}
}

function writeActivityRestartsV1(root:string,restarts:readonly number[]):void{
 const file=historyFile(root),temporary=`${file}.${process.pid}.tmp`;
 try{writeFileSync(temporary,JSON.stringify({version:1,restarts:restarts.slice(-ACTIVITY_WATCHDOG_POLICY_V1.historyLimit)}));renameSync(temporary,file);}catch{}
}

/** 🐕️ One check of the watchdog: reads the activity record of the origin from the store (bounded by `storeMs`), judges it and, on a stall, restarts the daemon when the rate limit allows it (and records the time before it does) and reports the blocker either way; after its restart order a watchdog only answers `stalled` (the daemon is stopping, a second order would only meet the cool-down), and each state is reported once per daemon. Answers the verdict; never throws. */
export function createActivityWatchdogV1(ports:ActivityWatchdogPortsV1):()=>Promise<ActivityVerdictV1>{
 let reported:"restarted"|"limited"|undefined;
 return async()=>{
  try{
   if(ports.stallMs<=0)return "ok";
   if(reported==="restarted")return "stalled";
   const path=join(ports.store,"v1","origins",ports.origin,"activity.json");
   const raw=await Promise.race([readFile(path,"utf8"),new Promise<never>((_,fail)=>{setTimeout(()=>{fail(Error("store did not answer"));},ports.storeMs).unref?.();})]);
   const record=JSON.parse(raw) as ActivityRecordV1,now=ports.now(),verdict=activityVerdictV1(record,now,ports.spawnMs,{stallMs:ports.stallMs,freshMs:ACTIVITY_WATCHDOG_POLICY_V1.freshMs});
   if(verdict!=="stalled")return verdict;
   const history=readActivityRestartsV1(ports.root),allowed=activityRestartVerdictV1(history,now),state=allowed==="allowed"?"restarted":"limited";
   const detail={stage:record.stage,minutes:Math.round((record.wallMs-(record.done<record.total?record.progressMs:record.sinceMs))/60000),left:record.total-record.done,total:record.total,reason:allowed};
   if(reported!==state){
    reported=state;
    ports.say(`${fill(report.notices[state==="restarted"?"restart":"limited"].en,detail)} / ${fill(report.notices[state==="restarted"?"restart":"limited"].de,detail)}`);
    setImmediate(()=>{try{const outcome=ports.submit(activityBlockerRequestV1(ports.origin,state,detail));if(outcome instanceof Promise)outcome.catch(()=>{});}catch{}});
   }
   if(allowed==="allowed"){writeActivityRestartsV1(ports.root,[...history,now]);ports.restart(`${detail.stage} without progress for ${detail.minutes} min`);}
   return verdict;
  }catch{return "invalid";}
 };
}

/** 🏭️ The watchdog of a running boot stage: the blockers of the worktree `root` get the reports (the blockers domain is loaded only when a stall is reported). The same poll also runs the readiness watchdog (`🩺️ready-watchdog`, loaded by a dynamic import on its first turn and never more often than its own `pollMs`), so a boot stage that already runs this module judges the readiness record of its machine without a new boot stage; a missing or broken readiness module costs nothing.
 * @see ../🩺️ready-watchdog/🟦️.ts */
export function createRealActivityWatchdogV1(input:Readonly<{root:string;origin:string;store:string;storeMs:number;environment:Readonly<Record<string,string|undefined>>;spawnMs:number;say(line:string):void;restart(reason:string):void}>):()=>Promise<ActivityVerdictV1>{
 const activity=createActivityWatchdogV1({...input,stallMs:activityStallLimitV1(input.environment),now:Date.now,submit:async request=>{const {Blockers}=await import("../../../../🚧️blockers/🟦️.ts");return new Blockers(input.root,input.origin).report({...request,evidence:[...request.evidence]});}});
 let ready:Promise<Readonly<{poll:()=>Promise<unknown>;pollMs:number}>|undefined>|undefined,readyAt=-Infinity;
 return async()=>{
  const verdict=await activity();
  try{
   ready??=import("../🩺️ready-watchdog/🟦️.ts").then(module=>({poll:module.createRealReadyWatchdogV1({root:input.root,origin:input.origin,store:input.store,storeMs:input.storeMs,spawnMs:input.spawnMs,say:input.say}),pollMs:module.READY_WATCHDOG_POLICY_V1.pollMs})).catch(()=>undefined);
   const loaded=await ready,now=Date.now();
   if(loaded!==undefined&&now-readyAt>=loaded.pollMs){readyAt=now;await loaded.poll();}
  }catch{}
  return verdict;
 };
}
