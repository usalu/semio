import {readdirSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {lstat,readdir,rm} from "node:fs/promises";
import {join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {snapshotTextV1} from "../📖️texts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import type {SnapshotPolicyV1} from "../🪨️lane-store/🟦️.ts";

const rules=policy as SnapshotPolicyV1;
/** 📐️ The declared numbers of the progress mark. @see ./🧬️schema/🔣️.json */
export const SNAPSHOT_BEAT_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
const beatFileV1=(base:string,limits:SnapshotPolicyV1):string=>join(base,limits.incremental.lane+".beat");

/** 💓️ The mark of a program that copies from or into the persistent snapshot: call it as often as there is progress, it writes at most once per `beatMilliseconds`: the time of the one file `<base>/<lane>.beat`, and of this process's reader registrations, so a long copy that goes on is not voided by its age. Nothing is read back and a crashed writer only stops marking. */
export function snapshotBeatV1(base:string,limits:SnapshotPolicyV1=rules,now:()=>number=Date.now,every:number=SNAPSHOT_BEAT_POLICY_V1.beatMilliseconds):()=>void{
 let marked=Number.NEGATIVE_INFINITY;
 const touch=(path:string,at:Date):boolean=>{try{utimesSync(path,at,at);return true;}catch{return false;}};
 return ()=>{
  const time=now();
  if(time-marked<every)return;
  marked=time;
  const at=new Date(time),file=beatFileV1(base,limits);
  if(!touch(file,at)){try{writeFileSync(file,"");}catch{}touch(file,at);}
  const readers=join(base,limits.incremental.lane+".readers");
  try{for(const name of readdirSync(readers))if(name.startsWith(process.pid+"-"))touch(join(readers,name),at);}catch{}
 };
}

/** 🔎️ The mark as a waiter sees it: it only matters whether it changed since the last look, so no clock of another process is trusted. */
export const snapshotBeatSeenV1=(base:string,limits:SnapshotPolicyV1=rules):string=>{try{return String(statSync(beatFileV1(base,limits),{bigint:true}).mtimeNs);}catch{return "";}};

/** ⏳️ Counts a wait by progress, not by its length: true once `stallMilliseconds` have passed since the mark last changed (or since the wait began).
 * @see ./🧪️tests/🐍️.py the independent model */
export function snapshotStallClockV1(mark:()=>string,stallMilliseconds:number,now:()=>number):()=>boolean{
 let seen=mark(),since=now();
 return ()=>{
  const current=mark();
  if(current!==seen){seen=current;since=now();}
  return now()-since>stallMilliseconds;
 };
}

/** 🛑️ The error of a waiter whose copiers showed no progress, in English and German. */
export const snapshotStalledErrorV1=(seconds:number):Error=>new Error("snapshot-base-lock-busy: "+snapshotTextV1("en","wait.stalled",{seconds})+" / "+snapshotTextV1("de","wait.stalled",{seconds}));

/** 🕰️ The timer a test replaces. */
export type SnapshotAliveClockV1=Readonly<{start:(tick:()=>void,milliseconds:number)=>()=>void}>;
const aliveClock:SnapshotAliveClockV1={start:(tick,milliseconds)=>{const timer=setInterval(tick,milliseconds);return ()=>clearInterval(timer);}};

/** 🫀️ Runs `work` and marks while it runs: for a wait or a child process that reports nothing, where being alive is the progress. */
export async function snapshotWhileAliveV1<T>(work:()=>Promise<T>,mark:()=>void,clock:SnapshotAliveClockV1=aliveClock):Promise<T>{
 const stop=clock.start(mark,SNAPSHOT_BEAT_POLICY_V1.beatMilliseconds);
 try{return await work();}finally{stop();}
}

/** 🧹️ Removes a folder a few entries at a time and marks after each few, so a long removal shows that it goes on; links are removed and never followed, a cancellation ends it between two batches, an absent folder is nothing to do. */
export async function snapshotRemoveMarkedV1(directory:string,mark:()=>void,signal?:AbortSignal,batch:number=64):Promise<void>{
 signal?.throwIfAborted();
 const held=await lstat(directory).catch(()=>undefined);
 if(held===undefined)return;
 if(held.isDirectory()){
  const rows=await readdir(directory,{withFileTypes:true}),files=rows.filter(row=>!row.isDirectory());
  for(let at=0;at<files.length;at+=batch){
   signal?.throwIfAborted();
   await Promise.all(files.slice(at,at+batch).map(row=>rm(join(directory,row.name),{force:true})));
   mark();
  }
  for(const row of rows)if(row.isDirectory())await snapshotRemoveMarkedV1(join(directory,row.name),mark,signal,batch);
 }
 await rm(directory,{recursive:true,force:true});
 mark();
}
