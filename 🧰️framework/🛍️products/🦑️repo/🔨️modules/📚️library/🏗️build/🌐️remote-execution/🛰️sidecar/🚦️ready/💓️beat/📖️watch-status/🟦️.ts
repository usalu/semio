import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {readBoundedRecordV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {dirname,join} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,maximumBytes=schema.definitions.WorkerReadPolicy.const.maximumStatusBytes;
type WatchStatus=Readonly<{state?:string;stage?:string|null}>;

async function readStatus(file:string):Promise<WatchStatus|undefined>{
 const record=await readBoundedRecordV1(file,maximumBytes);
 if(record===undefined)return undefined;
 const value=JSON.parse(record.text);
 return value!==null&&typeof value==="object"?value as WatchStatus:undefined;
}

/** 📖️ Leaves at most one network read in flight. Its cached public status expires while local supervision keeps polling. */
export function createReadyWatchStatusV1(file:string,input:Readonly<{now?:()=>number;read?:(file:string)=>Promise<WatchStatus|undefined>}> = {}):(available:boolean)=>WatchStatus|undefined{
 const now=input.now??Date.now,read=input.read??readStatus;
 let pending=false,value:WatchStatus|undefined,readAt=-Infinity;
 return available=>{
  if(!available)return undefined;
  if(!pending){
   pending=true;
   void Promise.resolve().then(()=>read(file)).then(result=>{value=result;readAt=now();},()=>{value=undefined;}).finally(()=>{pending=false;});
  }
  return now()-readAt<policy.storeWriteDeadlineMilliseconds?value:undefined;
 };
}

/** 📝️ Publishes the diagnostic alongside readiness without delaying local child handback on a network volume. */
export async function publishReadyWedgeV1(statusFile:string,atMs:number,note:unknown):Promise<void>{
 const directory=dirname(statusFile),file=join(directory,"ready-wedge.json"),stage=`${file}.${process.pid}.${atMs}.tmp`;
 try{
  await mkdir(directory,{recursive:true});
  await writeFile(stage,JSON.stringify(note),{flag:"wx"});
  await rename(stage,file);
 }catch{await rm(stage,{force:true}).catch(()=>undefined);}
}

/** 🩺️ Keeps the readiness record honest while the readiness role cannot even start (an import of a half-replicated tree fails, the process dies before its loop runs): the record that exists is rewritten as `backoff` / `loop-failed` with the exit status, the number of crashes in a row and the next start, and its `updatedMs` is renewed, so the worker shows why it is not ready instead of an expired record. A missing or unreadable record stays missing (the first loop writes it); the write never throws.
 * @see ../../../🟦️.ts `runReadyV1` which writes the same refusal from inside the loop */
export async function publishReadyCrashV1(statusFile:string,input:Readonly<{atMs:number;code:number;count:number;seconds:number;cause?:string}>):Promise<boolean>{
 const stage=`${statusFile}.${process.pid}.${input.atMs}.crash.tmp`;
 try{
  const record=await readBoundedRecordV1(statusFile,maximumBytes);
  if(record===undefined)return false;
  const value=JSON.parse(record.text) as Record<string,unknown>;
  if(value===null||typeof value!=="object"||Array.isArray(value))return false;
  const fill=(language:"en"|"de"):string=>((schema.definitions.Texts.const[language] as Record<string,string>)["loop-failed"]??"loop-failed").replace(/\{(\w+)\}/gu,(_all,name:string)=>String({message:`readiness role ended with status ${input.code}${input.cause===undefined||input.cause===""?"":`: ${input.cause}`}`,seconds:input.seconds,count:input.count}[name]??""));
  const next={...value,state:"backoff",ready:false,refusal:{code:"loop-failed",en:fill("en"),de:fill("de")},nextAttemptMs:input.atMs+input.seconds*1000,updatedMs:input.atMs};
  await writeFile(stage,JSON.stringify(next),{flag:"wx"});
  await rename(stage,statusFile);
  return true;
 }catch{await rm(stage,{force:true}).catch(()=>undefined);return false;}
}
