import {spawn} from "node:child_process";
import type {CasHostCollectionRequestV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import type {CasPartitionV1} from "../../../../🗄️cas/🌡️partition/🟦️.ts";
import type {CasPolicyV1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧒️ The numbers of the maintenance child, as authored in `./🧬️schema/🔣️.json`. */
export const CACHE_MAINTENANCE_POLICY_V1:Readonly<{beatMilliseconds:number;stallMilliseconds:number;killGraceMilliseconds:number}>=Object.freeze({...schema.definitions.Policy.const});

/** 🧒️ What one maintenance pass is told: the job and where it works. */
export type CacheMaintenanceSpecV1=Readonly<{job:"retire-units";root:string;workspace:string;nowMs:number;intervalMilliseconds:number;unusedMilliseconds?:number}|{job:"remeasure-usage";root:string;nowMs:number}|{job:"relieve-volume";root:string;workspace:string;nowMs:number;targetFreeBytes:number;home:string;tmp:string;uid:number}|{job:"collect-store";root:string;nowMs:number;home:string;automatic:boolean;policy:CasPolicyV1;partition?:CasPartitionV1;usedBytes?:number;incomingBytes?:number}>;
/** 🧒️ One collection of the host store as the child is told it: everything of the guard's request but its signal, which stays with the host. Pure. */
export const cacheMaintenanceCollectSpecV1=(request:Omit<CasHostCollectionRequestV1,"signal">,nowMs:number):CacheMaintenanceSpecV1=>({job:"collect-store",root:request.root,nowMs,home:request.home,automatic:request.automatic,policy:request.policy,...request.partition===undefined?{}:{partition:request.partition},...request.usedBytes===undefined?{}:{usedBytes:request.usedBytes},...request.incomingBytes===undefined?{}:{incomingBytes:request.incomingBytes}});
/** 🧒️ What a job answers: a count, a flag, or a plain record (the collection of the host store with its usage hint). */
export type CacheMaintenanceAnswerV1=number|boolean|Readonly<Record<string,unknown>>;
/** 🧒️ One line of the child's answer on stdout. */
export type CacheMaintenanceLineV1=Readonly<{report:string}|{beat:true}|{result:CacheMaintenanceAnswerV1}|{error:string}>;
/** 🧒️ How a run ended. */
export type CacheMaintenanceVerdictV1="success"|"failure"|"cancelled"|"stalled";

/** 🧒️ How a run ended from what the host saw: stalled beats cancelled beats failure beats success. Pure.
 * @see ./🧪️tests/🐍️.py */
export function cacheMaintenanceVerdictV1(facts:Readonly<{exit:number|null;answered:boolean;aborted:boolean;stalled:boolean}>):CacheMaintenanceVerdictV1{
 return facts.stalled?"stalled":facts.aborted?"cancelled":facts.exit===0&&facts.answered?"success":"failure";
}

/** 🧒️ Whether the child has been silent for the bound (a clock that went back is alive). Pure.
 * @see ./🧪️tests/🐍️.py */
export const cacheMaintenanceStalledV1=(nowMs:number,lastBeatMs:number,stallMilliseconds:number):boolean=>nowMs-lastBeatMs>=stallMilliseconds;

const text=(id:keyof typeof schema.definitions.Texts.const,language:"en"|"de",values:Readonly<Record<string,string|number>>):string=>schema.definitions.Texts.const[id][language].replace(/\{(\w+)\}/gu,(_match,name:string)=>String(values[name]??""));
const both=(id:keyof typeof schema.definitions.Texts.const,values:Readonly<Record<string,string|number>>):string=>`${text(id,"en",values)} / ${text(id,"de",values)}`;

/** 🧒️ Runs one maintenance pass in a fresh child process of the code at `entry` and answers its result: the serving process only reads lines, so a pass that walks the disk for a minute never blocks it. The child's reports reach `report` as they happen, its beats keep it alive (silent for `stallMilliseconds` it is killed), the signal ends it (SIGTERM, then a kill after `killGraceMilliseconds`); a failure, a cancellation and a stall reject with a line in both languages.
 * @see ./🧬️schema/🔣️.json */
export function runCacheMaintenanceV1(spec:CacheMaintenanceSpecV1,options:Readonly<{entry:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal;report?(line:string):void;beat?():void;program?:string;policy?:typeof CACHE_MAINTENANCE_POLICY_V1;now?():number}>):Promise<CacheMaintenanceAnswerV1>{
 const policy=options.policy??CACHE_MAINTENANCE_POLICY_V1,now=options.now??Date.now;
 return new Promise((resolve,reject)=>{
  if(options.signal?.aborted){reject(new Error(both("cancelled",{job:spec.job})));return;}
  const child=spawn(options.program??process.execPath,[options.entry,JSON.stringify(spec)],{env:{...process.env,...options.environment},stdio:["ignore","pipe","inherit"],windowsHide:true});
  let pending="",answer:CacheMaintenanceAnswerV1|undefined,failure:string|undefined,spawnFailure:Error|undefined,aborted=false,stalled=false,lastBeatMs=now(),killTimer:ReturnType<typeof setTimeout>|undefined;
  const stop=():void=>{aborted=true;child.kill("SIGTERM");killTimer??=setTimeout(()=>child.kill("SIGKILL"),policy.killGraceMilliseconds);killTimer.unref?.();};
  const watch=setInterval(()=>{if(!stalled&&cacheMaintenanceStalledV1(now(),lastBeatMs,policy.stallMilliseconds)){stalled=true;child.kill("SIGKILL");}},policy.beatMilliseconds);watch.unref?.();
  options.signal?.addEventListener("abort",stop,{once:true});
  const take=(row:string):void=>{
   let line:CacheMaintenanceLineV1;
   try{line=JSON.parse(row) as CacheMaintenanceLineV1;}catch{return;}
   lastBeatMs=now();
   if("report" in line)options.report?.(line.report);
   else if("beat" in line)options.beat?.();
   else if("result" in line)answer=line.result;
   else if("error" in line)failure=line.error;
  };
  child.stdout.on("data",(chunk:Buffer)=>{pending+=chunk.toString("utf8");let at=pending.indexOf("\n");while(at>=0){take(pending.slice(0,at));pending=pending.slice(at+1);at=pending.indexOf("\n");}});
  child.on("error",error=>{spawnFailure=error;});
  child.on("close",code=>{
   clearInterval(watch);if(killTimer!==undefined)clearTimeout(killTimer);options.signal?.removeEventListener("abort",stop);if(pending!=="")take(pending);
   const verdict=cacheMaintenanceVerdictV1({exit:code,answered:answer!==undefined,aborted,stalled});
   if(verdict==="success")resolve(answer!);
   else if(verdict==="stalled")reject(new Error(both("stalled",{job:spec.job,seconds:Math.round(policy.stallMilliseconds/1000)})));
   else if(verdict==="cancelled")reject(new Error(both("cancelled",{job:spec.job})));
   else reject(spawnFailure??new Error(both("failed",{job:spec.job,error:failure??both("noAnswer",{code:String(code)})})));
  });
 });
}

/** 🧒️ The child's main: runs the job of `spec` through `jobs`, answers one JSON line per event and beats while its event loop turns; the signal aborts the job at its next step. Answers the exit code. */
export async function runCacheMaintenanceChildV1(spec:CacheMaintenanceSpecV1,jobs:Readonly<Record<string,(spec:CacheMaintenanceSpecV1,signal:AbortSignal,report:(line:string)=>void)=>Promise<CacheMaintenanceAnswerV1>>>,write:(line:CacheMaintenanceLineV1)=>void,signal:AbortSignal,beatMilliseconds:number=CACHE_MAINTENANCE_POLICY_V1.beatMilliseconds):Promise<number>{
 const job=jobs[spec.job];
 if(job===undefined){write({error:`unknown job ${spec.job} / unbekannte Aufgabe ${spec.job}`});return 1;}
 const beat=setInterval(()=>write({beat:true}),beatMilliseconds);beat.unref?.();
 try{write({result:await job(spec,signal,line=>write({report:line}))});return 0;}
 catch(error){write({error:String((error as Error)?.message??error)});return 1;}
 finally{clearInterval(beat);}
}
