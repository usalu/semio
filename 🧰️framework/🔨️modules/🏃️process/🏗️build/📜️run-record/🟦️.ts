import{appendFileSync,lstatSync,mkdirSync,readFileSync,realpathSync,renameSync,writeFileSync}from"node:fs";
import{randomBytes}from"node:crypto";
import{basename,dirname,isAbsolute,join,relative,sep}from"node:path";
import{PROCESS_IDENTITY_POLICY_V1,readProcessStartV1,type ProcessStartReadV1}from"../../🔖️identity/🟦️.ts";
import{bindCatalogV1,handleTextV1}from"../🗣️language/📖️catalog/🟦️.ts";
import{machinePathV1}from"../🏠️machine-state/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📜️ The policy of the central run records: where they live below the machine state, the file names and the pattern of a run id.
 * @see ./🧬️schema/🔣️.json */
export const RUN_RECORD_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual catalog of the lines `repo` prints about a run. */
export const RUN_RECORD_TEXTS_V1=bindCatalogV1("run-record",schema.definitions.Messages.const);
export type RunRecordV1=Readonly<{version:1;id:string;command:string;pid:number;startedAtMs:number;state:"running"|"finished";ticket?:string;agent?:string;finishedAtMs?:number;exitCode?:number}>;
type ObservedRunV1=Pick<RunRecordV1,"state"|"pid"|"exitCode">&Partial<Pick<RunRecordV1,"startedAtMs">>;
export type RunEntryV1=Readonly<{name:string;newestMs:number;directory:boolean;record:ObservedRunV1|null}>;
export type RunBoundV1=Readonly<{maximumAgeMilliseconds:number;failedMaximumAgeMilliseconds:number;keepNewest:number;directoryPattern:string}>;
export type RunLanguageV1="en"|"de"|"both";
const idPattern=new RegExp(RUN_RECORD_POLICY_V1.idPattern,"u");

/** 🆔️ The run id: the start time to the millisecond (so ids sort by start), the pid of the starter and six random characters, e.g. `20261130T013045123Z-4242-k3j9x1`. Pure. */
export function runIdV1(atMs:number,pid:number,random:string):string{
 const stamp=new Date(atMs).toISOString().replace(/[-:.]/gu,"");
 const id=`${stamp}-${pid}-${random}`;
 if(!idPattern.test(id))throw Error("A run id of the declared shape required / Eine Lauf-Kennung der deklarierten Form erforderlich: "+id);
 return id;
}

/** 🎲️ Six random characters of `[a-z0-9]` for a run id. */
export function runRandomV1():string{return Array.from(randomBytes(RUN_RECORD_POLICY_V1.randomCharacters),byte=>(byte%36).toString(36)).join("");}

/** 🗂️ The central folder of all runs of this machine: below the machine state (outside the replicated worktree) and so on the volume the machine declares for its state. */
export function runsDirectoryV1(root:string):string{
 const policy=RUN_RECORD_POLICY_V1,routed=machinePathV1(root,...policy.directory);
 const sealed=policy.sealedCheckout;
 if(!sealed.markers.every(name=>lstatSync(join(root,name),{throwIfNoEntry:false})?.isFile()))return routed;
 const physical=realpathSync(root),parent=dirname(physical),id=basename(physical);
 if(basename(parent)!==sealed.directory||id.length!==sealed.idCharacters||!/^[a-f0-9]+$/u.test(id))return routed;
 const entersSource=(directory:string):boolean=>{
  for(let at=directory;;at=dirname(at)){
   let resolved:string;
   try{resolved=realpathSync(at);}catch{if(dirname(at)===at)return true;continue;}
   const suffix=relative(physical,resolved);
   return !isAbsolute(suffix)&&suffix!==".."&&!suffix.startsWith(".."+sep);
  }
 };
 if(!entersSource(routed))return routed;
 const fallback=join(dirname(parent),...policy.directory);
 if(entersSource(fallback))throw Error("Run record storage intersects a sealed checkout");
 return fallback;
}
/** 🗂️ The folder of one run. */
export const runDirectoryV1=(root:string,id:string):string=>{if(!idPattern.test(id))throw Error("A run id of the declared shape required / Eine Lauf-Kennung der deklarierten Form erforderlich: "+id);return join(runsDirectoryV1(root),id);};

/** 🗣️ The bilingual line `repo` prints for a run: its id and where its output and log are. */
export function runReferenceTextV1(key:"run.started"|"run.finished",values:Readonly<{id:string;path:string;code?:number}>,language:RunLanguageV1="both"):string{
 const one=(lang:"en"|"de")=>handleTextV1(RUN_RECORD_TEXTS_V1,key,lang,key==="run.finished"?{id:values.id,path:values.path,code:values.code??0}:{id:values.id,path:values.path});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

const writeRecord=(directory:string,record:RunRecordV1):void=>{
 const file=join(directory,RUN_RECORD_POLICY_V1.recordFile),temporary=file+"."+process.pid+".tmp";
 writeFileSync(temporary,JSON.stringify(record)+"\n");renameSync(temporary,file);
};

/** 📖️ The record of a run folder, `null` when it is missing or not a record of this version. */
export function readRunRecordV1(directory:string):RunRecordV1|null{
 try{const value=JSON.parse(readFileSync(join(directory,RUN_RECORD_POLICY_V1.recordFile),"utf8")) as RunRecordV1;return value.version===1&&typeof value.id==="string"&&(value.state==="running"||value.state==="finished")?value:null;}catch{return null;}
}

/** ▶️ Opens the record of a run: creates its folder under the central runs folder, writes the record as running and, when a ticket folder is named, one reference line (run id and path, nothing else) below its `🗑️generated` folder. Answers the id, the folder, the output file the caller writes to and the bilingual line to print.
 * @see ./🧪️tests/🟦️.ts */
export function startRunV1(root:string,input:Readonly<{command:string;pid?:number;now?:()=>number;random?:()=>string;ticketFolder?:string;agent?:string}>):Readonly<{id:string;directory:string;outputPath:string;reference:string}>{
 const now=input.now??Date.now,pid=input.pid??process.pid,startedAtMs=now(),id=runIdV1(startedAtMs,pid,(input.random??runRandomV1)()),directory=runDirectoryV1(root,id),outputPath=join(directory,RUN_RECORD_POLICY_V1.outputFile);
 mkdirSync(directory,{recursive:true});
 writeFileSync(outputPath,"",{flag:"a"});
 writeRecord(directory,{version:1,id,command:input.command.slice(0,RUN_RECORD_POLICY_V1.maximumCommandCharacters),pid,startedAtMs,state:"running",...input.ticketFolder===undefined?{}:{ticket:input.ticketFolder},...input.agent===undefined?{}:{agent:input.agent}});
 if(input.ticketFolder!==undefined){
  const folder=join(input.ticketFolder,RUN_RECORD_POLICY_V1.ticketDirectory);
  mkdirSync(folder,{recursive:true});
  appendFileSync(join(folder,RUN_RECORD_POLICY_V1.ticketReferenceFile),JSON.stringify({id,path:directory,at:new Date(startedAtMs).toISOString()})+"\n");
 }
 return Object.freeze({id,directory,outputPath,reference:runReferenceTextV1("run.started",{id,path:directory})});
}

/** ⏹️ Closes the record of a run folder with its exit code; a folder without a record is ignored. Answers the bilingual line to print. */
export function finishRunDirectoryV1(directory:string,input:Readonly<{exitCode:number;now?:()=>number}>):string|undefined{
 const record=readRunRecordV1(directory);
 if(record===null)return undefined;
 writeRecord(directory,{...record,state:"finished",finishedAtMs:(input.now??Date.now)(),exitCode:input.exitCode});
 return runReferenceTextV1("run.finished",{id:record.id,path:directory,code:input.exitCode});
}

/** ⏹️ Closes the record of a run by its id. */
export const finishRunV1=(root:string,id:string,input:Readonly<{exitCode:number;now?:()=>number}>):string|undefined=>finishRunDirectoryV1(runDirectoryV1(root,id),input);

/** ⏹️ Closes the run the launcher opened for this very process (its pid is the pid of the record, so a child process that inherits the variables never closes the run of its parent); answers the line to print, `undefined` when there is nothing to close. */
export function finishRunFromEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,exitCode:number,pid:number=process.pid):string|undefined{
 const directory=environment[RUN_RECORD_POLICY_V1.environmentDirectory];
 if(directory===undefined||directory==="")return undefined;
 const record=readRunRecordV1(directory);
 return record===null||record.pid!==pid||record.state!=="running"?undefined:finishRunDirectoryV1(directory,{exitCode});
}

/** 🔍️ Projects the terminal facts a machine can prove without changing the recorded events. A pid whose birth overlaps or precedes the run is insufficient to prove that it still owns the original run. */
export function projectRunOutcomeV1(record:ObservedRunV1,birth:(pid:number)=>ProcessStartReadV1=readProcessStartV1,bootAtMs=0):"finished"|"lost"|"unverified"{
 if(record.state==="finished")return "finished";
 if(!Number.isSafeInteger(record.pid)||record.pid<1)return "unverified";
 const limit=(record.startedAtMs??Infinity)+PROCESS_IDENTITY_POLICY_V1.toleranceMilliseconds;
 if(bootAtMs>limit)return "lost";
 const seen=birth(record.pid);
 return seen==="gone"||typeof seen==="number"&&seen>limit?"lost":"unverified";
}

/** ⚖️ Which run folders go, pure: it protects unresolved runs and applies the longer failed age to lost runs and missing records.
 * @see ./🧪️tests/🟦️.ts */
export function selectRunRecordsV1(entries:readonly RunEntryV1[],now:number,bound:RunBoundV1,birth:(pid:number)=>ProcessStartReadV1,bootAtMs=0):readonly string[]{
 const pattern=new RegExp(bound.directoryPattern,"u");
 const idle=entries.filter(entry=>entry.directory&&pattern.test(entry.name)&&(entry.record===null||projectRunOutcomeV1(entry.record,birth,bootAtMs)!=="unverified"));
 const newest=[...idle].sort((first,second)=>second.newestMs-first.newestMs||(first.name<second.name?-1:1));
 return newest.filter((entry,index)=>{
  const clean=entry.record?.state==="finished"&&entry.record.exitCode===0;
  return index>=bound.keepNewest&&now-entry.newestMs>(clean?bound.maximumAgeMilliseconds:bound.failedMaximumAgeMilliseconds);
 }).map(entry=>entry.name).sort();
}
