import {linkSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {IDLE_ADMISSION_POLICY_V1,idleCollectorAdmissionPlanV1} from "../🟦️.ts";
import {ownProcessIdentityV1,processHolderAliveV1,type ProcessIdentityV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

/** 🔌️ What the lease of the idle collector needs from the world, replaceable by a test: who this process is and whether a recorded holder still lives (pid plus creation time, the liveness of the lane pool). */
export type IdleCollectorPortsV1=Readonly<{self?:ProcessIdentityV1;alive?(holder:ProcessIdentityV1):boolean}>;

/** 🔒️ The answer of one try to become the idle collector of this machine: the lease (released when the pass ends) or the live holder that keeps it. */
export type IdleCollectorLeaseV1=Readonly<{acquired:true;release():void}>|Readonly<{acquired:false;holder:ProcessIdentityV1}>;

const FOLDER_V1="idle-gc",FILE_V1="holder.json";

const readHolderV1=(file:string):Readonly<{text:string;holder:ProcessIdentityV1|undefined}>|undefined=>{
 let text:string;try{text=readFileSync(file,"utf8");}catch{return undefined;}
 try{const row=JSON.parse(text) as Partial<ProcessIdentityV1>;return{text,holder:Number.isSafeInteger(row.pid)&&row.pid!>0&&Number.isSafeInteger(row.startMs)&&row.startMs!>0?{pid:row.pid!,startMs:row.startMs!}:undefined};}
 catch{return{text,holder:undefined};}
};

/** 👁️ The live idle collector recorded in `directory`, `undefined` when there is none or its process is gone or another one now (a stale record never blocks). Read-only: the spawner asks it before it starts a child. */
export function liveIdleCollectorV1(directory:string,ports:IdleCollectorPortsV1={}):ProcessIdentityV1|undefined{
 const found=readHolderV1(join(directory,FOLDER_V1,FILE_V1));
 return found?.holder!==undefined&&(ports.alive??processHolderAliveV1)(found.holder)?found.holder:undefined;
}

/** 🔒️ Makes this process the one idle collector of the machine, or says who is: one record per machine (`directory` is the machine-wide gate directory, shared by every checkout) with pid and creation time, created whole and atomically by a hard link so a reader never sees half of it; a record whose process is gone or reused by another is replaced, a live one refuses at once, never waits. `release` removes only a record that is still ours.
 * @see ../🧪️tests/🟦️.ts */
export function tryAcquireIdleCollectorV1(directory:string,ports:IdleCollectorPortsV1={}):IdleCollectorLeaseV1{
 const self=ports.self??ownProcessIdentityV1(),alive=ports.alive??processHolderAliveV1,folder=join(directory,FOLDER_V1),file=join(folder,FILE_V1),mine=JSON.stringify({pid:self.pid,startMs:self.startMs}),staging=join(folder,FILE_V1+"."+self.pid+"."+Math.random().toString(36).slice(2));
 mkdirSync(folder,{recursive:true});writeFileSync(staging,mine);
 try{
  for(let attempt=0;attempt<3;attempt++){
   try{linkSync(staging,file);return Object.freeze({acquired:true as const,release:()=>{if(readHolderV1(file)?.text===mine)rmSync(file,{force:true});}});}
   catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
   const found=readHolderV1(file);
   if(found===undefined)continue;
   if(found.holder!==undefined&&alive(found.holder))return Object.freeze({acquired:false as const,holder:found.holder});
   if(readHolderV1(file)?.text===found.text)rmSync(file,{force:true});
  }
  const last=readHolderV1(file)?.holder;
  return Object.freeze({acquired:false as const,holder:last??self});
 }finally{rmSync(staging,{force:true});}
}

/** 🛌️ Whether a tool-stripped argument list is the background collector of idle moments (`cache gc --idle`): the only collection that runs alone per machine and never queues at the capacity gate; the explicit `cache gc` of a user or an agent is not. */
export const idleCollectorInvocationV1=(args:readonly string[]):boolean=>args[0]==="cache"&&args[1]==="gc"&&args.includes("--idle");

/** 🚦️ Leaves a busy host free for foreground work when either command entry invokes the idle collector, as long as the disk is above its reserve; below the reserve (`belowReserve`) the collection is queued at the gate with a priority class instead, because a busy host must never starve the collection that frees the disk. Answers `skipped` when the host had no room and the collection did not start, so the caller can exit non-zero with the reason.
 * @see ../🧪️tests/🟦️.ts
 * @see ../🧬️schema/🔣️.json */
export async function withIdleCollectorAdmissionV1(args:readonly string[],run:(options:Readonly<{immediate?:true}>)=>Promise<void>,write:(line:string)=>void,belowReserve:()=>boolean|Promise<boolean>=()=>false):Promise<"ran"|"skipped">{
 if(!idleCollectorInvocationV1(args)){await run({});return "ran";}
 const plan=idleCollectorAdmissionPlanV1(await belowReserve()),variable=IDLE_ADMISSION_POLICY_V1.admission.priorityEnvironment,before=process.env[variable];
 if(plan.priority!==undefined)process.env[variable]=plan.priority;
 try{await run(plan.immediate?{immediate:true}:{});return "ran";}catch(error){
  const{hostCapacityNotAdmittedV1}=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts");
  if(!hostCapacityNotAdmittedV1(error))throw error;
  write(String((error as Error).message));
  return "skipped";
 }finally{if(plan.priority!==undefined){if(before===undefined)delete process.env[variable];else process.env[variable]=before;}}
}
