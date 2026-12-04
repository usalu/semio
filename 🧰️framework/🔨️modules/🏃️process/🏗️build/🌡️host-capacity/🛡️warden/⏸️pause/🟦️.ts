/** ⏸️ Carries the local Warden's exact process pauses to independent lease owners. */
import { closeSync,constants,fstatSync,lstatSync,mkdirSync,openSync,readSync,unlinkSync } from "node:fs";
import { join } from "node:path";
import wardenSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { validateJsonSchemaSubset } from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

export type PausedProcessV1=Readonly<{pid:number;start:string}>;
type CompletedWardenPauseV1=Readonly<{suspendedAtMs:number;resumedAtMs:number}>;
export type WardenPauseV1=Readonly<{version:1;subject:PausedProcessV1;warden:PausedProcessV1;suspendedAtMs:number;resumedAtMs?:number;history?:readonly CompletedWardenPauseV1[]}>;
export type WardenPauseTimingV1=Pick<WardenPauseV1,"suspendedAtMs"|"resumedAtMs"|"history">;
export type WardenPauseRejectionV1="unsupported"|"directory"|"receipt"|"subject"|"expired"|"authority"|"not-stopped"|"unreadable";
export type WardenPauseInspectionV1=Readonly<{kind:"accepted";pause:WardenPauseV1}>|Readonly<{kind:"rejected";reason:WardenPauseRejectionV1}>;
const P=schema.definitions.Protocol.const;
export const WARDEN_PAUSE_DIRECTORY_V1=P.directory;

const privateDirectory=(path:string):boolean=>{const stat=lstatSync(path);return stat.isDirectory()&&stat.uid===process.getuid?.()&&(stat.mode&0o077)===0;};

function validReceipt(value:unknown):value is WardenPauseV1{
 if(validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length)return false;
 const pause=value as WardenPauseV1;
 let end=0;
 for(const previous of pause.history??[]){
  if(previous.suspendedAtMs<end||previous.resumedAtMs<previous.suspendedAtMs||previous.resumedAtMs>pause.suspendedAtMs)return false;
  end=previous.resumedAtMs;
 }
 return pause.resumedAtMs===undefined||pause.suspendedAtMs<=pause.resumedAtMs;
}

const sameProcess=(a:PausedProcessV1,b:PausedProcessV1)=>a.pid===b.pid&&a.start===b.start;

/** 🖊️ Publishes a verified pause and its bounded, nonoverlapping history for the same process. */
export function publishWardenPauseV1(root:string,receipt:WardenPauseV1,write:(file:string,text:string)=>void):boolean{
 if(!validReceipt(receipt))return false;
 const directory=join(root,P.directory);mkdirSync(directory,{recursive:true,mode:0o700});
 if(!privateDirectory(directory))return false;
 const file=join(directory,`${receipt.subject.pid}.json`);
 let prior:WardenPauseV1|undefined;
 try{const row=readPhysical(file,0o077);if(validReceipt(row)&&sameProcess(row.subject,receipt.subject)&&sameProcess(row.warden,receipt.warden))prior=row;}catch{}
 if(prior!==undefined){
  if(prior.suspendedAtMs>receipt.suspendedAtMs)return false;
  if(prior.suspendedAtMs===receipt.suspendedAtMs&&prior.resumedAtMs!==undefined&&receipt.resumedAtMs===undefined)return false;
 }
 const {history:recorded,...current}=receipt;
 const history=[...(prior?.history??recorded??[])];
 if(prior?.resumedAtMs!==undefined&&prior.suspendedAtMs<receipt.suspendedAtMs&&prior.resumedAtMs<=receipt.suspendedAtMs)
  history.push({suspendedAtMs:prior.suspendedAtMs,resumedAtMs:prior.resumedAtMs});
 const recent=history.filter(row=>row.resumedAtMs<=receipt.suspendedAtMs&&receipt.suspendedAtMs-row.resumedAtMs<=P.maximumAgeMs).slice(-P.maximumHistory);
 write(file,JSON.stringify(recent.length?{...current,history:recent}:current));
 return true;
}

/** 🔁️ Tries a bounded number of times to publish before custody is released. */
export function publishWardenPauseWithRetryV1(root:string,receipt:WardenPauseV1,write:(file:string,text:string)=>void):boolean{
 for(let attempt=0;attempt<3;attempt++)try{if(publishWardenPauseV1(root,receipt,write))return true;}catch{}
 return false;
}

const readPhysical=(file:string,permissionMask:number):unknown=>{
 const fd=openSync(file,constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
 try{
  const first=fstatSync(fd,{bigint:true});
  if(!first.isFile()||first.uid!==BigInt(process.getuid!())||(first.mode&BigInt(permissionMask))!==0n||
   first.nlink!==1n||first.size<2n||first.size>BigInt(P.maximumBytes))return undefined;
  const data=Buffer.alloc(Number(first.size));
  for(let offset=0;offset<data.length;){const count=readSync(fd,data,offset,data.length-offset,offset);if(!count)return undefined;offset+=count;}
  const last=fstatSync(fd,{bigint:true});
  if(last.size!==first.size||last.mtimeNs!==first.mtimeNs||last.ctimeNs!==first.ctimeNs)return undefined;
  return JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(data));
 }finally{closeSync(fd);}
};

/** 📖️ Reads one bounded receipt from the machine Warden, binding it to the live original process. */
export function inspectWardenPauseV1(root:string,subject:Readonly<{pid:number;start?:string}>,at:number,startOf:(pid:number)=>string,stopped:(pid:number)=>boolean,now:()=>number=()=>at):WardenPauseInspectionV1{
 const reject=(reason:WardenPauseRejectionV1):WardenPauseInspectionV1=>({kind:"rejected",reason});
 if(process.platform==="win32"||!Number.isInteger(subject.pid)||subject.pid<1||subject.pid>4294967295||subject.start==="")return reject("unsupported");
 try{
  const directory=join(root,P.directory);if(!privateDirectory(directory))return reject("directory");
  const pause=readPhysical(join(directory,`${subject.pid}.json`),0o077);
  if(!validReceipt(pause))return reject("receipt");
  if(pause.subject.pid!==subject.pid||subject.start!==undefined&&pause.subject.start!==subject.start||pause.suspendedAtMs>at||startOf(subject.pid)!==pause.subject.start)return reject("subject");
  if(pause.resumedAtMs!==undefined){const checkedAt=pause.resumedAtMs>at?Math.max(at,now()):at;return pause.resumedAtMs>checkedAt||checkedAt-pause.resumedAtMs>P.maximumAgeMs?reject("expired"):{kind:"accepted",pause};}
  if(at-pause.suspendedAtMs>P.maximumAgeMs)return reject("expired");
  const completed=():WardenPauseInspectionV1|undefined=>{
   try{
    const latest=readPhysical(join(directory,`${subject.pid}.json`),0o077),checkedAt=Math.max(at,now());
    if(validReceipt(latest)&&sameProcess(latest.subject,pause.subject)&&latest.suspendedAtMs===pause.suspendedAtMs&&latest.resumedAtMs!==undefined&&latest.resumedAtMs<=checkedAt&&checkedAt-latest.resumedAtMs<=P.maximumAgeMs&&startOf(subject.pid)===latest.subject.start)return {kind:"accepted",pause:latest};
   }catch{}
   return undefined;
  };
  let authority:Partial<PausedProcessV1>|undefined,unreadable=false;
  try{authority=readPhysical(join(root,wardenSchema.definitions.Policy.const.lockFile),0o022) as Partial<PausedProcessV1>|undefined;}catch{unreadable=true;}
  if(authority?.pid!==pause.warden.pid||authority.start!==pause.warden.start||startOf(pause.warden.pid)!==pause.warden.start)return completed()??reject(unreadable?"unreadable":"authority");
  if(stopped(subject.pid))return {kind:"accepted",pause};
  return completed()??reject("not-stopped");
 }catch{return reject("unreadable");}
}

/** 📖️ Returns only a pause whose exact process and Warden proof was accepted. */
export function readWardenPauseV1(root:string,subject:Readonly<{pid:number;start?:string}>,at:number,startOf:(pid:number)=>string,stopped:(pid:number)=>boolean,now:()=>number=()=>at):WardenPauseV1|undefined{
 const result=inspectWardenPauseV1(root,subject,at,startOf,stopped,now);return result.kind==="accepted"?result.pause:undefined;
}

/** ⏱️ Excludes proved suspension time until the first genuine heartbeat expiry. */
export function elapsedOutsideWardenPauseV1(lastSeen:number,at:number,timeout:number,pause?:WardenPauseTimingV1):number{
 let credited=0;
 if(pause!==undefined)for(const interval of [...(pause.history??[]),pause]){
  if(interval.suspendedAtMs>at||interval.suspendedAtMs-lastSeen-credited>=timeout)break;
  credited+=Math.max(0,Math.min(interval.resumedAtMs??at,at)-Math.max(lastSeen,interval.suspendedAtMs));
 }
 return at-lastSeen-credited;
}

/** 🧹️ Retires expired completed receipts without disturbing a live suspension. */
export function retireWardenPauseV1(file:string,at:number):void{
 try{
  const fd=openSync(file,constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
  try{
   const data=Buffer.alloc(P.maximumBytes+1),count=readSync(fd,data,0,data.length,0);
   if(count<2||count>P.maximumBytes)return;
   const row=JSON.parse(data.subarray(0,count).toString("utf8"));
   const last=row.resumedAtMs??row.suspendedAtMs;
   if(typeof last==="number"&&at-last>P.maximumAgeMs)unlinkSync(file);
  }finally{closeSync(fd);}
 }catch{}
}
