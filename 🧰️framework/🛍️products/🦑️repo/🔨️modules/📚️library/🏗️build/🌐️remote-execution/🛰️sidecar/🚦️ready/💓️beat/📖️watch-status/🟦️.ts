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
