import {lstatSync,readdirSync} from "node:fs";
import {rm} from "node:fs/promises";
import {join} from "node:path";
import {readRunOwnerV1,removableRunEntriesV1,runOwnerStateV1,warmRunNameV1,type RunOwnerStateV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️run-owner/🟦️.ts";
import {formatCacheBytesV1,type CacheLanguageV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {bytesBelow} from "../🪦️source-cut-products/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const declared=schema.properties.policy.properties,policy={directory:declared.directory.const,minimumAgeMilliseconds:declared.minimumAgeMilliseconds.const,retentionMilliseconds:declared.retentionMilliseconds.const,maximumHandledPerRun:declared.maximumHandledPerRun.const,activityDirectories:declared.activityDirectories.const as readonly string[],removeRetries:declared.removeRetries.const,messages:declared.messages.properties};
export type ComponentRunReasonV1="foreign"|"live"|"young"|"report"|"unowned"|"deferred";
export type ComponentRunFactV1=Readonly<{name:string;ageMs:number;state:RunOwnerStateV1;trimmable:boolean}>;
export type ComponentRunsVerdictV1=Readonly<{retire:readonly string[];trim:readonly string[];keep:Readonly<Record<string,ComponentRunReasonV1>>}>;

/** 🏃️ Decides what happens to each run directory of `components/runs`: a name that is no run stays, a live owner keeps its run whatever its age, a directory written within the declared age stays, a settled (ended or dead) run with content beyond its report is trimmed to the report, a settled run with only its report and an ownerless run (no readable record, or of another host) are removed once the retention passed without a write; at most the declared number is handled per run (oldest names first, the rest is deferred). Pure.
 * @see ./🧬️schema/🔣️.json */
export function retiredComponentRunsV1(facts:Readonly<{present:readonly ComponentRunFactV1[]}>):ComponentRunsVerdictV1{
 const keep:Record<string,ComponentRunReasonV1>={},retire:string[]=[],trim:string[]=[];
 for(const row of[...facts.present].sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0)){
  const expired=row.ageMs>=policy.retentionMilliseconds;
  if(!warmRunNameV1(row.name))keep[row.name]="foreign";
  else if(row.state==="live")keep[row.name]="live";
  else if(row.ageMs<policy.minimumAgeMilliseconds)keep[row.name]="young";
  else if(row.state==="unknown"&&!expired)keep[row.name]="unowned";
  else if(row.state==="settled"&&!row.trimmable&&!expired)keep[row.name]="report";
  else if(retire.length+trim.length>=policy.maximumHandledPerRun)keep[row.name]="deferred";
  else if(row.state==="settled"&&row.trimmable&&!expired)trim.push(row.name);
  else retire.push(row.name);
 }
 return Object.freeze({retire:Object.freeze(retire),trim:Object.freeze(trim),keep:Object.freeze(keep)});
}

function recencyMs(path:string):number{
 const modified=(entry:string):number=>{try{return lstatSync(entry).mtimeMs;}catch{return 0;}},names=(entry:string):string[]=>{try{return readdirSync(entry);}catch{return [];}};
 let newest=modified(path);
 for(const name of names(path)){
  newest=Math.max(newest,modified(join(path,name)));
  if(policy.activityDirectories.includes(name))for(const child of names(join(path,name)))newest=Math.max(newest,modified(join(path,name,child)));
 }
 return newest;
}

/** 🔭️ The facts of one run directory: its last write, the state its owner record gives it and whether it holds more than its report. */
export function componentRunFactV1(runs:string,name:string,nowMs:number):ComponentRunFactV1{
 const path=join(runs,name);
 return{name,ageMs:Math.max(0,nowMs-recencyMs(path)),state:runOwnerStateV1(readRunOwnerV1(path)),trimmable:removableRunEntriesV1(path).length>0};
}

const text=(language:CacheLanguageV1,id:keyof typeof policy.messages,values:Readonly<Record<string,string|number>>={}):string=>
 Object.entries(values).reduce((line,[key,value])=>line.replaceAll("{"+key+"}",String(value)),policy.messages[id].properties[language].const);

/** 🧹️ Retires the component runs of builds that ended or died below the compiler store `store` (`<store>/components/runs`): reads the facts, keeps what {@link retiredComponentRunsV1} keeps and removes or trims the rest (a dry run only counts); a run whose state or last write changed since the facts were read stays, so a run that starts or writes meanwhile is never touched. Cancellable between runs.
 * @see ./🧬️schema/🔣️.json */
export async function retireComponentRunsV1(store:string,dryRun:boolean,language:CacheLanguageV1,signal:AbortSignal,nowMs:number=Date.now()):Promise<string>{
 const runs=join(store,policy.directory);
 let names:string[];
 try{names=readdirSync(runs);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return text(language,"none");throw error;}
 const facts=names.map(name=>componentRunFactV1(runs,name,nowMs)),verdict=retiredComponentRunsV1({present:facts}),live=facts.filter(row=>row.state==="live"&&warmRunNameV1(row.name)).length;
 if(!verdict.retire.length&&!verdict.trim.length)return text(language,"none");
 if(dryRun)return text(language,"wouldRetire",{count:verdict.retire.length+verdict.trim.length,trimmed:verdict.trim.length,live});
 let freed=0,done=0,trimmed=0;
 const settled=(name:string,before:ComponentRunFactV1):boolean=>{
  const now=componentRunFactV1(runs,name,nowMs);
  return now.state===before.state&&now.state!=="live"&&Math.abs(now.ageMs-before.ageMs)<1&&warmRunNameV1(name);
 };
 for(const [group,whole] of [[verdict.retire,true],[verdict.trim,false]] as const)for(const name of group){
  signal.throwIfAborted();
  const before=facts.find(row=>row.name===name)!,path=join(runs,name);
  if(!settled(name,before))continue;
  if(whole){freed+=bytesBelow(path,{left:1_000_000});await rm(path,{recursive:true,force:true,maxRetries:policy.removeRetries});}
  else{
   for(const child of removableRunEntriesV1(path)){
    const target=join(path,child);
    freed+=bytesBelow(target,{left:1_000_000});
    await rm(target,{recursive:true,force:true,maxRetries:policy.removeRetries});
   }
   trimmed++;
  }
  done++;
 }
 return done===0?text(language,"none"):text(language,"retired",{count:done,trimmed,bytes:formatCacheBytesV1(freed),live});
}
