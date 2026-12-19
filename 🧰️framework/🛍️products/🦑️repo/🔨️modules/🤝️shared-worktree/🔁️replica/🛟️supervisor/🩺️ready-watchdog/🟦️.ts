/** 🩺️ The readiness watchdog of the boot stage: it judges the record `ready.json` of its own origin and, when that record expired although the sidecar `build-agent` (the parent of the readiness role) lives, ends the agent's process tree so the sidecar supervisor of the daemon starts a fresh agent with a fresh role. It never touches the stage or the daemon, is rate limited and files a fleet blocker for every restart and every refused restart. The activity watchdog loads this module by a dynamic import, so a missing or broken module only means no readiness watchdog.
 * @see ./🧬️schema/🔣️.json
 * @see ../🐕️activity-watchdog/🟦️.ts the host of its poll
 * @see ../../🧷️sidecars/🟦️.ts `sidecarRecordExpiredNoteV1`, the same rule inside the daemon */
import {readFileSync,renameSync,writeFileSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {activityRestartVerdictV1} from "../🐕️activity-watchdog/🟦️.ts";
import {signalSidecarTreeV1} from "../../🧷️sidecars/🟦️.ts";

export const READY_WATCHDOG_POLICY_V1=schema.definitions.Policy.const;
const report=schema.definitions.Report.const;
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""));
const count=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0;
const identifier=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>0;

export type ReadyVerdictV1="unknown"|"young"|"fresh"|"agent-down"|"agent-young"|"expired";
export type ReadyAgentV1=Readonly<{pid?:unknown;startedMs?:unknown}>|null;

/** 🧮️ The verdict on the readiness record at `nowMs` of the machine, for the daemon spawned at `spawnMs`, in this order: a record without a time of the machine (`record.field`, a whole non-negative number) is `unknown`; a daemon younger than `expireMs` is `young` (the sidecar healer of the daemon judges while it settles); a record younger than `expireMs` is `fresh` (also one from the future); an agent without a live process (`agentAlive`) or without a pid is `agent-down` (the daemon starts it itself); an agent that started less than `expireMs` ago is `agent-young` (a restart gets the bound to write again); anything else is `expired`. All times are of the machine itself, so they are only compared with each other.
 * @see ./🧬️schema/🔣️.json `Verdict` */
export function readyVerdictV1(input:Readonly<{updatedMs:unknown;agent:ReadyAgentV1;agentAlive:boolean;nowMs:number;spawnMs:number}>,policy:Readonly<{expireMs:number}>=READY_WATCHDOG_POLICY_V1):ReadyVerdictV1{
 if(!count(input.updatedMs))return "unknown";
 if(input.nowMs-input.spawnMs<policy.expireMs)return "young";
 if(input.nowMs-input.updatedMs<policy.expireMs)return "fresh";
 if(input.agent===null||!identifier(input.agent.pid)||!input.agentAlive)return "agent-down";
 if(count(input.agent.startedMs)&&input.nowMs-input.agent.startedMs<policy.expireMs)return "agent-young";
 return "expired";
}

/** 📮️ The fleet-scoped blocker request of one expired record: the same fault on many workers is one blocker (the summary names no origin or number), `degrading` after a restart and `blocking` when the limit refused it. */
export function readyBlockerRequestV1(origin:string,state:"restarted"|"limited",detail:Readonly<{file:string;minutes:number;pid:number;reason:string}>):Readonly<{agent:string;summary:string;detail:string;category:string;severity:string;area:string;suggestion:{summary:string;kind:string;scope:string};evidence:string[]}>{
 const row=report.states[state],notice=report.notices[state==="restarted"?"restart":"limited"],evidence=fill(report.evidencePath,{origin});
 return {agent:report.agent,summary:row.summary,detail:[fill(notice.en,detail),fill(notice.de,detail)].join("\n"),category:report.category,severity:row.severity,area:report.area,suggestion:{summary:`${fill(row.suggestion.en,{...detail,evidence})} / ${fill(row.suggestion.de,{...detail,evidence})}`,kind:report.suggestionKind,scope:report.scope},evidence:[evidence]};
}

/** 🔌️ The effects of one watchdog: the worktree, the origin and the store it judges, the clock, the time its daemon was spawned, the liveness of a process, the end of a process tree, the blockers submission and the log. */
export type ReadyWatchdogPortsV1=Readonly<{root:string;origin:string;store:string;storeMs:number;spawnMs:number;now():number;alive(pid:number):boolean;end(pid:number):void;submit(request:ReturnType<typeof readyBlockerRequestV1>):unknown;say(line:string):void}>;

const historyFile=(root:string):string=>join(root,".cache","f","boot",READY_WATCHDOG_POLICY_V1.historyFile);

/** 📜️ The times of the earlier restarts (`historyFile`), oldest first and bounded by `historyLimit`; unreadable means none. */
export function readReadyRestartsV1(root:string):number[]{
 try{const value=JSON.parse(readFileSync(historyFile(root),"utf8")) as {restarts?:unknown};return Array.isArray(value.restarts)?value.restarts.filter(count).slice(-READY_WATCHDOG_POLICY_V1.historyLimit):[];}catch{return [];}
}

function writeReadyRestartsV1(root:string,restarts:readonly number[]):void{
 const file=historyFile(root),temporary=`${file}.${process.pid}.tmp`;
 try{writeFileSync(temporary,JSON.stringify({version:1,restarts:restarts.slice(-READY_WATCHDOG_POLICY_V1.historyLimit)}));renameSync(temporary,file);}catch{}
}

const readJson=(file:string):unknown=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};

/** 🔍️ One check of the watchdog: reads `ready.json` of the origin from the store (bounded by `storeMs`) and the record of the agent, judges them and, on `expired`, ends the agent when the rate limit allows it (recording the time first) and reports the blocker either way; each state is reported once per boot stage, and a restart inside the cool-down of an earlier one is only answered (the agent that was ended is still coming back). Answers the verdict; never throws.
 * @see ./🧬️schema/🔣️.json */
export function createReadyWatchdogV1(ports:ReadyWatchdogPortsV1):()=>Promise<ReadyVerdictV1>{
 let reported:"restarted"|"limited"|undefined;
 return async()=>{
  try{
   const path=join(ports.store,"v1","origins",ports.origin,READY_WATCHDOG_POLICY_V1.record.file);
   const raw=await Promise.race([readFile(path,"utf8"),new Promise<never>((_,fail)=>{setTimeout(()=>{fail(Error("store did not answer"));},ports.storeMs).unref?.();})]);
   const record=JSON.parse(raw) as Record<string,unknown>,agent=readJson(join(ports.root,...READY_WATCHDOG_POLICY_V1.agent.split("/"))) as ReadyAgentV1|undefined,now=ports.now();
   const known=typeof agent==="object"&&agent!==null?agent:null,pid=known!==null&&identifier(known.pid)?known.pid:0;
   const verdict=readyVerdictV1({updatedMs:record[READY_WATCHDOG_POLICY_V1.record.field],agent:known,agentAlive:pid>0&&ports.alive(pid),nowMs:now,spawnMs:ports.spawnMs});
   if(verdict!=="expired")return verdict;
   const history=readReadyRestartsV1(ports.root),allowed=activityRestartVerdictV1(history,now,READY_WATCHDOG_POLICY_V1),state=allowed==="allowed"?"restarted":"limited";
   const detail={file:READY_WATCHDOG_POLICY_V1.record.file,minutes:Math.round((now-(record[READY_WATCHDOG_POLICY_V1.record.field] as number))/60000),pid,reason:allowed};
   if(allowed==="cooldown")return verdict;
   if(reported!==state){
    reported=state;
    const notice=report.notices[state==="restarted"?"restart":"limited"];
    ports.say(`${fill(notice.en,detail)} / ${fill(notice.de,detail)}`);
    setImmediate(()=>{try{const outcome=ports.submit(readyBlockerRequestV1(ports.origin,state,detail));if(outcome instanceof Promise)outcome.catch(()=>{});}catch{}});
   }
   if(allowed==="allowed"){writeReadyRestartsV1(ports.root,[...history,now]);ports.end(pid);}
   return verdict;
  }catch{return "unknown";}
 };
}

/** 🏭️ The watchdog of a running boot stage: the agent tree ends with SIGTERM and, when it still lives after `graceMs`, with SIGKILL (`taskkill /T` on Windows); the blockers of the worktree `root` get the reports (the blockers domain is loaded only when one is reported). */
export function createRealReadyWatchdogV1(input:Readonly<{root:string;origin:string;store:string;storeMs:number;spawnMs:number;say(line:string):void}>):()=>Promise<ReadyVerdictV1>{
 const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
 return createReadyWatchdogV1({...input,now:Date.now,alive,end:pid=>{signalSidecarTreeV1(pid,"SIGTERM");setTimeout(()=>{if(alive(pid))signalSidecarTreeV1(pid,"SIGKILL");},READY_WATCHDOG_POLICY_V1.graceMs).unref();},submit:async request=>{const {Blockers}=await import("../../../../🚧️blockers/🟦️.ts");return new Blockers(input.root,input.origin).report({...request,evidence:[...request.evidence]});}});
}
