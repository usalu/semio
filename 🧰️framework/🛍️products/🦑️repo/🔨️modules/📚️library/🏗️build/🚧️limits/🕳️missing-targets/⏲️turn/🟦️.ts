import {spawn} from "node:child_process";
import {statSync} from "node:fs";
import {availableParallelism,loadavg,setPriority} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {readTopologyV1} from "../../../../../🤝️shared-worktree/🗺️topology/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {healthBusyV1} from "../../../🏥️compile-health/🏃️round/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import {missingTargetsTextV1} from "../🟦️.ts";

export type MissingTargetsTurnRequestV1=Readonly<{root:string;origin:string;store:string;environment:NodeJS.ProcessEnv;write:(line:string)=>void;signal:AbortSignal}>;
export type MissingTargetsTurnV1="not-hub"|"recent"|"busy"|"ran"|"failed";
/** 🔌️ The seams of a turn; tests replace them. */
export type MissingTargetsTurnPortsV1=Readonly<{hub?:(origin:string)=>boolean;now?:()=>number;busy?:()=>Promise<boolean>;run?:(request:MissingTargetsTurnRequestV1)=>Promise<void>;sleep?:(milliseconds:number,signal:AbortSignal)=>Promise<void>}>;

/** 🏠️ Whether the machine holds the fleet store of its group: only there the scan runs. */
export const missingTargetsHubV1=(origin:string):boolean=>readTopologyV1().groups.some(group=>group.roles.store===origin);

const roomless=async(environment:NodeJS.ProcessEnv):Promise<boolean>=>loadavg()[0]!/availableParallelism()>policy.schedule.maximumLoadPerCore||await healthBusyV1(environment);

/** 🏃️ Runs the scan in a process of its own at the lowest priority, forwards its lines, and ends it on the signal or at the time limit. */
export function missingTargetsRunV1(request:MissingTargetsTurnRequestV1,script:string=fileURLToPath(new URL("../📜️script.ts",import.meta.url))):Promise<void>{
 return new Promise((done,refused)=>{
  const child=spawn(process.execPath,[script,"scan","--root="+request.root,"--store="+request.store,"--origin="+request.origin,"--json"],{cwd:request.root,env:request.environment,stdio:["ignore","ignore","pipe"],signal:AbortSignal.any([request.signal,AbortSignal.timeout(policy.schedule.timeoutSeconds*1000)])});
  if(child.pid!==undefined)try{setPriority(child.pid,policy.schedule.priority);}catch{}
  let rest="",last="";
  child.stderr!.setEncoding("utf8").on("data",(chunk:string)=>{const lines=(rest+chunk).split("\n");rest=lines.pop()!;for(const line of lines){last=line;request.write(line);}});
  child.on("error",refused);
  child.on("close",code=>code===0?done():refused(Error(last||`exit ${code}`)));
 });
}

/** ⏲️ One turn: on the hub, when the last report is older than the interval and the machine has room, scan and publish. */
export async function missingTargetsTurnV1(request:MissingTargetsTurnRequestV1,ports:MissingTargetsTurnPortsV1={}):Promise<MissingTargetsTurnV1>{
 if(!(ports.hub??missingTargetsHubV1)(request.origin))return "not-hub";
 const record=join(request.store,...policy.store.directory,request.origin,policy.store.recordFile),written=statSync(record,{throwIfNoEntry:false})?.mtimeMs;
 if(written!==undefined&&(ports.now??Date.now)()-written<policy.schedule.intervalMinutes*60_000)return "recent";
 const say=(key:"turn.busy"|"turn.failed",values:Record<string,string>={})=>{for(const language of ["en","de"] as const)request.write(missingTargetsTextV1(language,key,values));};
 try{
  if(await (ports.busy??(()=>roomless(request.environment)))()){say("turn.busy");return "busy";}
  await (ports.run??missingTargetsRunV1)(request);
  return "ran";
 }catch(error){
  if(!request.signal.aborted)say("turn.failed",{reason:String((error as Error).message??error).slice(0,300)});
  return "failed";
 }
}

/** 🔁️ Takes turns until `over` aborts; a scan that is running then finishes first. */
export async function missingTargetsLoopV1(request:MissingTargetsTurnRequestV1,over:AbortSignal,ports:MissingTargetsTurnPortsV1={}):Promise<void>{
 const stop=AbortSignal.any([over,request.signal]),sleep=ports.sleep??sleepUnlessAborted;
 do{
  if(await missingTargetsTurnV1(request,ports)==="not-hub")return;
  if(!stop.aborted)await sleep(policy.schedule.pollSeconds*1000,stop);
 }while(!stop.aborted);
}
