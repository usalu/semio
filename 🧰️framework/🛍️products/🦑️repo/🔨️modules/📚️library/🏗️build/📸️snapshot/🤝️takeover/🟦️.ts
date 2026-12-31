import {randomBytes} from "node:crypto";
import {mkdirSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {processIdentityForPidV1,processRecordAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The declared rules of using a lane of another name. @see ./🧬️schema/🔣️.json */
export const SNAPSHOT_TAKEOVER_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

const records=(base:string):string=>join(base,".reuse");

/** 🙋️ Says that this process waits for the snapshot a task recorded under `key` right now; the returned call takes it back. A process that ended without taking it back no longer counts. */
export function snapshotReuseWaitV1(base:string,key:string,pid:number=process.pid):()=>void{
 const file=join(records(base),`${key}.${pid}-${randomBytes(4).toString("hex")}.waiting`);
 mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify({pid,startMs:processIdentityForPidV1(pid).startMs}));
 return ()=>rmSync(file,{force:true});
}

/** 🎣️ Whether the record of `key` still keeps its lane: it is younger than `freshMilliseconds`, or a living process waits for it now. */
export function snapshotReuseWantedV1(base:string,key:string,nowMs:number,freshMilliseconds:number):boolean{
 if(nowMs-(statSync(join(records(base),key+".json"),{throwIfNoEntry:false})?.mtimeMs??0)<freshMilliseconds)return true;
 let names:string[];try{names=readdirSync(records(base));}catch{return false;}
 return names.some(name=>{
  if(!name.startsWith(key+".")||!name.endsWith(".waiting"))return false;
  try{const {pid,startMs}=JSON.parse(readFileSync(join(records(base),name),"utf8")) as {pid?:unknown;startMs?:unknown};return processRecordAliveV1(pid,startMs);}catch{return false;}
 });
}
