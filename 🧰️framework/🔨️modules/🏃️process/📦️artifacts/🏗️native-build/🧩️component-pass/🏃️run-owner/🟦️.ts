import {hostname} from "node:os";
import {readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {ownProcessIdentityV1,processHolderAliveV1,type ProcessIdentityV1} from "../../../../🔖️identity/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const declared=schema.properties.policy.properties,policy={ownerFile:declared.ownerFile.const,temporarySuffix:declared.temporarySuffix.const,kept:declared.keptDirectories.const as readonly string[],runPattern:new RegExp(declared.runPattern.const,"u")};

/** 🏷️ Who owns one warm run directory: the owning process by pid and creation time, its host and when the run ended (`endedMs` is absent while it runs).
 * @see ./🧬️schema/🔣️.json */
export type RunOwnerV1=Readonly<{version:1;pid:number;startMs:number;host:string;endedMs?:number}>;
/** 🧭️ What an owner record says of its run: `live` (the owning process still exists on this host and the run did not end), `settled` (the run ended or its process is gone), `unknown` (another host, or a record that cannot be read as one). */
export type RunOwnerStateV1="live"|"settled"|"unknown";

/** 🔎️ Whether `name` is the name of a warm run directory. */
export const warmRunNameV1=(name:string):boolean=>policy.runPattern.test(name);
/** 🧺️ What a run directory holds beyond its owner record and the folders a finished run keeps: the work an ended run no longer needs. */
export function removableRunEntriesV1(root:string):string[]{
 try{return readdirSync(root).filter(name=>name!==policy.ownerFile&&!policy.kept.includes(name));}catch{return [];}
}

function store(root:string,owner:RunOwnerV1):void{
 const path=join(root,policy.ownerFile),temporary=path+policy.temporarySuffix;
 writeFileSync(temporary,JSON.stringify(owner));
 renameSync(temporary,path);
}

/** 📝️ Records the calling process (or `identity`) as the owner of the run directory `root`, atomically. */
export function writeRunOwnerV1(root:string,identity:ProcessIdentityV1=ownProcessIdentityV1()):void{store(root,{version:1,pid:identity.pid,startMs:identity.startMs,host:hostname()});}

/** 📖️ The owner record of `root`, `null` when it is absent or not a record. */
export function readRunOwnerV1(root:string):RunOwnerV1|null{
 try{
  const value=JSON.parse(readFileSync(join(root,policy.ownerFile),"utf8")) as Partial<Record<keyof RunOwnerV1,unknown>>;
  const valid=value.version===1&&Number.isSafeInteger(value.pid)&&(value.pid as number)>0&&typeof value.host==="string"&&value.host.length>0&&Number.isSafeInteger(value.startMs)&&(value.startMs as number)>=0&&(value.endedMs===undefined||Number.isSafeInteger(value.endedMs));
  return valid?value as RunOwnerV1:null;
 }catch{return null;}
}

/** 🧭️ The state of a run from its owner record: an absent or unreadable record and a record of another host are `unknown`, an ended run or a vanished or reused process is `settled`. */
export function runOwnerStateV1(owner:RunOwnerV1|null,host:string=hostname(),alive:(owner:RunOwnerV1)=>boolean=owner=>processHolderAliveV1(owner)):RunOwnerStateV1{
 if(owner===null||owner.host!==host)return "unknown";
 return owner.endedMs!==undefined||!alive(owner)?"settled":"live";
}

/** 🏁️ Ends the run directory `root`: marks the owner record ended, then removes everything but the report folder and the record. Never throws, the run's own outcome is not this cleanup's to change; returns whether everything went. */
export function endRunV1(root:string,nowMs:number=Date.now()):boolean{
 let clean=true;
 const owner=readRunOwnerV1(root);
 try{store(root,{...(owner??{version:1,pid:process.pid,startMs:0,host:hostname()}),endedMs:nowMs});}catch{clean=false;}
 for(const name of removableRunEntriesV1(root))try{rmSync(join(root,name),{recursive:true,force:true,maxRetries:3});}catch{clean=false;}
 return clean;
}
