import{lstatSync,readFileSync,type Stats}from"node:fs";
import{opendir,readdir,rm}from"node:fs/promises";
import{dirname,join,relative}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{LOCAL_OUTPUT_POLICY_V1,auditLocalOutputV1,decideLocalOutputRemovalV1,decideLocalOutputTrimV1,localOutputHoldersV1,localOutputTicketStatusV1,localOutputVerdictTextV1,type LocalOutputAuditRowV1,type LocalOutputReasonV1,type LocalOutputStatusV1}from"../../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts";
import{guardTicketOutputV1,ticketOutputVerdictTextV1,type TicketOutputReasonV1,type TrackedPortV1}from"../../../../../🧼️workspace-cleanup/🛡️ticket-output-guard/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const P=schema.definitions.Policy.const;

/** 🧹️ The policy of the sweep: which folders of the tickets, how long idle, when the volume is short. */
export const TICKET_GENERATED_POLICY_V1=P;
/** 🗣️ The bilingual catalog of the sweep. */
export const TICKET_GENERATED_TEXTS_V1=bindCatalogV1("ticket-generated",schema.definitions.Messages.const);
/** 🧾️ What the sweep found in one `🗑️generated` folder: removed, would be removed (dry run), kept with the reason (`open-ticket` for the folder of an open ticket, whose idle entries are removed as rows of their own with the reason `trim` while the folder is over its cap and kept as `held`, `holders-unknown`, `recent`, `tracked` or `writers-live`, `unknown-ticket`, `held`, `holders-unknown`, `recent`, and `tracked`, `tracked-unknown`, `writers-live`, `writers-unknown` of the ownership guard), too big to judge within the budget or the deadline (`unknown`), or not removable (`failed`). */
export type TicketGeneratedFindingV1=Readonly<{path:string;files:number;bytes:number;state:"removed"|"would-remove"|"kept"|"unknown"|"failed";idleHours:number;reason?:LocalOutputReasonV1|TicketOutputReasonV1;pids?:readonly number[];message?:string}>;
export type TicketGeneratedVolumeV1=Readonly<{freeBytes:number|null;totalBytes:number|null}>;

export type TicketGeneratedEntryV1=Readonly<{name:string;path:string;files:number;bytes:number;newestMs:number}>;

const NAMES=new Set(P.names.map(name=>name.normalize("NFC")));

/** 🌡️ Whether the volume is short: free below the larger of `pressureFreeBytes` and `pressureFreeBasisPoints` of its size, so a nearly full disk judges ticket output by the short idle limit. A volume that cannot be measured is not short. */
export function ticketGeneratedPressureV1(volume:TicketGeneratedVolumeV1|null|undefined):boolean{
 if(volume===null||volume===undefined||typeof volume.freeBytes!=="number")return false;
 const total=typeof volume.totalBytes==="number"?volume.totalBytes:0;
 return volume.freeBytes<Math.max(P.pressureFreeBytes,Math.floor(total*P.pressureFreeBasisPoints/10000));
}

/** 📂️ Every `🗑️generated` folder of a ticket below the tickets of `root` (`levels` folders down: year, month, day, ticket, the folder), links never followed, sorted. */
export async function ticketGeneratedFoldersV1(root:string):Promise<readonly string[]>{
 const base=join(root,...P.directory),found:string[]=[];
 const walk=async(path:string,level:number):Promise<void>=>{
  let entries;try{entries=await readdir(path,{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   if(!entry.isDirectory()||entry.isSymbolicLink())continue;
   const child=join(path,entry.name);
   if(level===P.levels){if(NAMES.has(entry.name.normalize("NFC")))found.push(child);}
   else await walk(child,level+1);
  }
 };
 await walk(base,1);
 return Object.freeze(found.sort());
}

/** 🕰️ Measures one folder: the newest modification time of any entry and its files and bytes, stopping at the first entry newer than `activeAfterMs` (a lane still writes there) or when the budget or the signal ends the walk (`complete` false). A pure read.
 * @see ./🧪️tests/🟦️.ts */
export async function ticketGeneratedIdleV1(folder:string,activeAfterMs:number,options:Readonly<{budget:number;signal?:AbortSignal;yieldEvery?:number}>):Promise<Readonly<{active:boolean;complete:boolean;newestMs:number;files:number;bytes:number}>>{
 let budget=options.budget,files=0,bytes=0,newest=0,counted=0;
 const every=options.yieldEvery??P.yieldEvery,stack=[folder];
 const result=(active:boolean,complete:boolean)=>Object.freeze({active,complete,newestMs:newest,files,bytes});
 try{const own=lstatSync(folder);newest=own.mtimeMs;if(own.mtimeMs>activeAfterMs)return result(true,true);}catch{return result(false,false);}
 while(stack.length>0){
  const path=stack.pop()!;
  let directory;try{directory=await opendir(path);}catch{continue;}
  for await(const entry of directory){
   if(budget--<=0||options.signal?.aborted===true)return result(false,false);
   if(++counted%every===0)await new Promise<void>(done=>setImmediate(done));
   const full=join(path,entry.name);
   let stats;try{stats=lstatSync(full);}catch{continue;}
   newest=Math.max(newest,stats.mtimeMs);
   if(stats.mtimeMs>activeAfterMs)return result(true,true);
   if(stats.isDirectory())stack.push(full);else{files++;bytes+=stats.size;}
  }
 }
 return result(false,true);
}

/** 📏️ Measures every entry of a `🗑️generated` folder (a lane folder, a log, a file) on its own: the files below it, their physical bytes (allocated blocks on a POSIX host, the size on Windows, so a sparse image counts what it holds) and the newest modification time of anything in it. Links are never followed. `complete` is false when the budget or the signal ended the walk, and the entries are then not a basis for any decision. A pure read.
 * @see ./🧪️tests/🟦️.ts */
export async function ticketGeneratedEntriesV1(folder:string,options:Readonly<{budget:number;signal?:AbortSignal;yieldEvery?:number}>):Promise<Readonly<{complete:boolean;files:number;entries:readonly TicketGeneratedEntryV1[]}>>{
 let budget=options.budget,files=0,counted=0;
 const every=options.yieldEvery??P.yieldEvery,found:TicketGeneratedEntryV1[]=[],physical=(stats:Stats)=>process.platform==="win32"||typeof stats.blocks!=="number"?stats.size:stats.blocks*512;
 let names:string[];try{names=await readdir(folder);}catch{return Object.freeze({complete:false,files:0,entries:Object.freeze([])});}
 for(const name of names.sort()){
  const path=join(folder,name);let top;try{top=lstatSync(path);}catch{continue;}
  let count=0,bytes=0,newest=top.mtimeMs;
  const stack=top.isDirectory()?[path]:[];
  if(!top.isDirectory()){count=1;bytes=physical(top);}
  while(stack.length>0){
   const current=stack.pop()!;let directory;try{directory=await opendir(current);}catch{continue;}
   for await(const entry of directory){
    if(budget--<=0||options.signal?.aborted===true)return Object.freeze({complete:false,files,entries:Object.freeze(found)});
    if(++counted%every===0)await new Promise<void>(done=>setImmediate(done));
    const full=join(current,entry.name);let stats;try{stats=lstatSync(full);}catch{continue;}
    newest=Math.max(newest,stats.mtimeMs);
    if(stats.isDirectory())stack.push(full);else{count++;bytes+=physical(stats);}
   }
  }
  files+=count;
  found.push(Object.freeze({name,path,files:count,bytes,newestMs:newest}));
 }
 return Object.freeze({complete:true,files,entries:Object.freeze(found)});
}

/** 🧹️ The local output worker for ticket output: judges every `🗑️generated` folder of every ticket and removes only what the policy of the local outputs allows (the closed ticket, no live process naming the ticket or holding a file below the folder, idle for the limit that fits). The ownership guard (`../../../../../🧼️workspace-cleanup/🛡️ticket-output-guard/🟦️.ts`) runs last and refuses, even in a dry run, a folder with a file git tracks (or whose tracked files git could not list) and a folder of a ticket with a live registered writer; `actor` says whether the sweep or a requested collection asks. A ticket without a readable manifest is never touched, and an open ticket's folder never goes as a whole, whatever the pressure on the volume: only while that folder holds more physical bytes than `openCapBytes`, its idle entries (lane folders, logs, files) go, the longest rested first, each only after `openEntryIdleMilliseconds` (the pressure limit on a short volume), with nothing holding it (a process naming the entry or holding a file below it, or one that cannot be determined, keeps it), never one with a tracked file or a live registered writer of the ticket, and the trim stops as soon as the folder is within the cap; `requested` (a collection somebody asked this worker for) applies the rules of a short volume at once to the closed tickets, so the same age rule that the disk-low sweep uses decides, measured or not. The folder is judged by its newest entry, a folder too big for the entry budget or the deadline is kept as `unknown`, a failing removal never stops the next, the signal cancels between folders and `dryRun` only reports. Every decision is appended to the audit log of the machine and each removal is reported in both languages. `.gitignore` and the boundary policy keep these folders out of the shared worktree, so removing one deletes nothing on any other machine.
 * @see ./🧪️tests/🟦️.ts */
export async function sweepTicketGeneratedV1(root:string,options:Readonly<{now?:()=>number;volume?:()=>TicketGeneratedVolumeV1|null;requested?:boolean;dryRun?:boolean;signal?:AbortSignal;entryBudget?:number;yieldEvery?:number;deadlineMilliseconds?:number;language?:"en"|"de"|"both";report?(line:string):void;remove?(path:string):Promise<void>;status?(ticketFolder:string):LocalOutputStatusV1;holders?(ticketFolder:string,folder:string,signal?:AbortSignal):Promise<readonly number[]|null>;audit?(row:LocalOutputAuditRowV1):void;actor?:"sweep"|"collect";limits?:typeof LOCAL_OUTPUT_POLICY_V1;tracked?:TrackedPortV1;writers?:(root:string,ticketFolder:string)=>readonly number[]|null}>={}):Promise<readonly TicketGeneratedFindingV1[]>{
 const actor=options.actor??"sweep",now=options.now??Date.now,volume=options.volume?.()??null,pressure=options.requested===true||ticketGeneratedPressureV1(volume),started=now(),deadline=options.deadlineMilliseconds??P.sweepDeadlineMilliseconds;
 const language=options.language??"both",free=pressure&&typeof volume?.freeBytes==="number"?formatDiskBytesV1(volume.freeBytes):"",erase=options.remove??((path:string)=>rm(path,{recursive:true,force:true,maxRetries:2}));
 const statusOf=options.status??((ticketFolder:string)=>{try{return localOutputTicketStatusV1(readFileSync(join(ticketFolder,"🎫️ticket.json"),"utf8"));}catch{return"unknown"as const;}});
 const holdersOf=options.holders??((ticketFolder:string,folder:string,signal?:AbortSignal)=>localOutputHoldersV1(ticketFolder,folder,{signal}));
 const audit=options.audit??((row:LocalOutputAuditRowV1)=>{auditLocalOutputV1(root,row);});
 const limits=options.limits??LOCAL_OUTPUT_POLICY_V1;
 const why=(reason:string,lang:"en"|"de")=>{const key=reason==="trim"?"sweep.trim":reason==="pressure"?options.requested===true?"sweep.requested":"sweep.pressure":"sweep.age";return handleTextV1(TICKET_GENERATED_TEXTS_V1,key,lang,key==="sweep.pressure"?{free}:key==="sweep.trim"?{cap:formatDiskBytesV1(limits.openCapBytes)}:{});};
 const say=(lang:"en"|"de",key:string,values:Record<string,string|number>,reason?:string)=>handleTextV1(TICKET_GENERATED_TEXTS_V1,key,lang,{...values,...reason===undefined?{}:{why:why(reason,lang)}});
 const text=(key:string,values:Record<string,string|number>,reason?:string)=>language==="both"?say("en",key,values,reason)+" / "+say("de",key,values,reason):say(language,key,values,reason);
 let budget=options.entryBudget??P.entryBudget;
 const findings:TicketGeneratedFindingV1[]=[],folders=await ticketGeneratedFoldersV1(root),shortest=pressure?limits.pressureIdleMilliseconds:limits.bigIdleMilliseconds;
 const record=(row:TicketGeneratedFindingV1,outcome:LocalOutputAuditRowV1["outcome"],reason:LocalOutputReasonV1|"not-allowed",pids?:readonly number[],guarded?:Readonly<{actor?:string;status:LocalOutputStatusV1;verdict:Parameters<typeof ticketOutputVerdictTextV1>[3];tracked:readonly string[]|null;writers:readonly number[]|null}>)=>{
  const verdict=(lang:"en"|"de")=>guarded!==undefined?ticketOutputVerdictTextV1(guarded.actor??actor,row.path,guarded.status,guarded.verdict,guarded,lang):outcome==="failed"?say(lang,"sweep.failed",{path:row.path,message:row.message??""}):localOutputVerdictTextV1(row.path,{allow:outcome!=="refused",reason:reason as LocalOutputReasonV1},pids??null,lang);
  audit({version:1,at:new Date(now()).toISOString(),actor:LOCAL_OUTPUT_POLICY_V1.owner,path:row.path,outcome,reason,dryRun:options.dryRun===true,text:{en:verdict("en"),de:verdict("de")},...pids===undefined?{}:{pids}});
 };
 const trimOpen=async(folder:string,ticketFolder:string,at:number):Promise<"done"|"incomplete">=>{
  const measured=await ticketGeneratedEntriesV1(folder,{budget,signal:options.signal,...options.yieldEvery===undefined?{}:{yieldEvery:options.yieldEvery}});
  budget=Math.max(0,budget-measured.files);
  if(!measured.complete)return"incomplete";
  let total=measured.entries.reduce((sum,entry)=>sum+entry.bytes,0);
  for(const entry of[...measured.entries].sort((left,right)=>left.newestMs-right.newestMs||(left.name<right.name?-1:1))){
   options.signal?.throwIfAborted();
   const idleMs=Math.max(0,at-entry.newestMs),idleHours=Math.floor(idleMs/3600000),path=relative(root,entry.path),row={path,files:entry.files,bytes:entry.bytes,idleHours};
   const early=decideLocalOutputTrimV1({status:"open",holders:[],idleMs,folderBytes:total,pressure},limits);
   if(early.reason==="under-cap")break;
   if(!early.allow)continue;
   const holders=await holdersOf(entry.path,entry.path,options.signal),final=decideLocalOutputTrimV1({status:"open",holders,idleMs,folderBytes:total,pressure},limits);
   if(!final.allow){const kept={...row,state:"kept"as const,reason:final.reason,...holders===null||holders.length===0?{}:{pids:holders}};findings.push(kept);record(kept,"refused",final.reason,holders??undefined);continue;}
   const owned=await guardTicketOutputV1({root,ticketFolder,folder:entry.path,actor:"trim",status:"open",signal:options.signal,...options.tracked===undefined?{}:{tracked:options.tracked},...options.writers===undefined?{}:{writers:options.writers}});
   if(!owned.verdict.allow){const kept={...row,state:"kept"as const,reason:owned.verdict.reason,...owned.writers===null||owned.writers.length===0?{}:{pids:owned.writers}};findings.push(kept);record(kept,"refused","not-allowed",undefined,{actor:"trim",status:"open",...owned});continue;}
   const values={path,files:entry.files,bytes:formatDiskBytesV1(entry.bytes),hours:idleHours};
   if(options.dryRun===true){const would={...row,state:"would-remove"as const,reason:final.reason};findings.push(would);record(would,"would-remove",final.reason);options.report?.(text("sweep.would-remove",values,final.reason));total-=entry.bytes;continue;}
   try{await erase(entry.path);const done={...row,state:"removed"as const,reason:final.reason};findings.push(done);record(done,"removed",final.reason);options.report?.(text("sweep.removed",values,final.reason));total-=entry.bytes;}
   catch(error){const message=String((error as Error)?.message??error).slice(0,200),failed={...row,state:"failed"as const,message};findings.push(failed);record(failed,"failed","not-allowed");options.report?.(text("sweep.failed",{path,message}));}
  }
  return"done";
 };
 for(const[index,folder]of folders.entries()){
  options.signal?.throwIfAborted();
  const path=relative(root,folder);
  if(now()-started>=deadline){
   for(const rest of folders.slice(index))findings.push({path:relative(root,rest),files:0,bytes:0,idleHours:0,state:"unknown"});
   options.report?.(text("sweep.deadline",{seconds:Math.round(deadline/1000),done:index,left:folders.length-index}));
   break;
  }
  const ticketFolder=dirname(folder),status=statusOf(ticketFolder);
  if(status!=="closed"){
   const reason=status==="open"?"open-ticket"as const:"unknown-ticket"as const,row={path,files:0,bytes:0,idleHours:0,state:"kept"as const,reason};
   if(status==="open"){
    const trimmed=await trimOpen(folder,ticketFolder,now());
    if(trimmed==="incomplete"){findings.push({...row,state:"unknown"});continue;}
   }
   findings.push(row);record(row,"refused",reason);continue;
  }
  const at=now(),measured=await ticketGeneratedIdleV1(folder,at-shortest,{budget,signal:options.signal,...options.yieldEvery===undefined?{}:{yieldEvery:options.yieldEvery}});
  budget=Math.max(0,budget-measured.files);
  const idleMs=Math.max(0,at-measured.newestMs),idleHours=Math.floor(idleMs/3600000),row={path,files:measured.files,bytes:measured.bytes,idleHours};
  if(measured.active){const kept={...row,state:"kept"as const,reason:"recent"as const};findings.push(kept);record(kept,"refused","recent");continue;}
  if(!measured.complete){findings.push({...row,state:"unknown"});continue;}
  const early=decideLocalOutputRemovalV1({status,holders:[],idleMs,bytes:measured.bytes,pressure});
  if(!early.allow){const kept={...row,state:"kept"as const,reason:early.reason};findings.push(kept);record(kept,"refused",early.reason);continue;}
  const holders=await holdersOf(ticketFolder,folder,options.signal),final=decideLocalOutputRemovalV1({status,holders,idleMs,bytes:measured.bytes,pressure});
  if(!final.allow){const kept={...row,state:"kept"as const,reason:final.reason,...holders===null||holders.length===0?{}:{pids:holders}};findings.push(kept);record(kept,"refused",final.reason,holders??undefined);continue;}
  const owned=await guardTicketOutputV1({root,ticketFolder,folder,actor,status,signal:options.signal,...options.tracked===undefined?{}:{tracked:options.tracked},...options.writers===undefined?{}:{writers:options.writers}});
  if(!owned.verdict.allow){const kept={...row,state:"kept"as const,reason:owned.verdict.reason,...owned.writers===null||owned.writers.length===0?{}:{pids:owned.writers}};findings.push(kept);record(kept,"refused","not-allowed",undefined,{status,...owned});continue;}
  const values={path,files:measured.files,bytes:formatDiskBytesV1(measured.bytes),hours:idleHours};
  if(options.dryRun===true){const would={...row,state:"would-remove"as const,reason:final.reason};findings.push(would);record(would,"would-remove",final.reason);options.report?.(text("sweep.would-remove",values,final.reason));continue;}
  try{await erase(folder);const done={...row,state:"removed"as const,reason:final.reason};findings.push(done);record(done,"removed",final.reason);options.report?.(text("sweep.removed",values,final.reason));}
  catch(error){const message=String((error as Error)?.message??error).slice(0,200),failed={...row,state:"failed"as const,message};findings.push(failed);record(failed,"failed","not-allowed");options.report?.(text("sweep.failed",{path,message}));}
 }
 return Object.freeze(findings);
}

/** 📮️ Runs the sweep in the background of a worker, the first time `firstDelayMilliseconds` after the start and then every `intervalMilliseconds`, at most one at a time; a failing sweep is dropped and the next interval tries again. A sweep that outlives twice its own deadline (a removal or a process table that hangs) is abandoned: its signal is aborted, a bilingual line says so and the next tick starts afresh, so a hold that cannot lift never ends the sweeps of the machine. A machine whose volume is short sweeps with the short idle limit.
 * @see ./🧪️tests/🟦️.ts */
export function createTicketGeneratedSweepV1(input:Readonly<{root:string;now?:()=>number;volume?:()=>TicketGeneratedVolumeV1|null;report?(line:string):void;signal?:AbortSignal;sweep?:typeof sweepTicketGeneratedV1}>):Readonly<{tick():Promise<boolean>}>{
 const now=input.now??Date.now,run=input.sweep??sweepTicketGeneratedV1,startedAt=now(),abandonAfter=P.sweepDeadlineMilliseconds*2;
 let running:Readonly<{since:number;abort:AbortController}>|undefined,lastAt:number|undefined;
 const line=(key:string,values:Record<string,string|number>)=>handleTextV1(TICKET_GENERATED_TEXTS_V1,key,"en",values)+" / "+handleTextV1(TICKET_GENERATED_TEXTS_V1,key,"de",values);
 return Object.freeze({async tick():Promise<boolean>{
  const at=now();
  if(running!==undefined){
   if(at-running.since<abandonAfter)return false;
   running.abort.abort(new Error("abandoned"));
   input.report?.(line("sweep.abandoned",{seconds:Math.round((at-running.since)/1000)}));
   running=undefined;
  }
  if(lastAt===undefined?at-startedAt<P.firstDelayMilliseconds:at-lastAt<P.intervalMilliseconds)return false;
  const abort=new AbortController(),mine={since:at,abort},link=()=>abort.abort(input.signal?.reason);
  input.signal?.addEventListener("abort",link,{once:true});
  running=mine;
  try{
   await Promise.race([run(input.root,{now,...input.volume===undefined?{}:{volume:input.volume},...input.report===undefined?{}:{report:input.report},signal:abort.signal}),new Promise<never>((_,reject)=>abort.signal.addEventListener("abort",()=>reject(abort.signal.reason),{once:true}))]);
   if(running===mine)lastAt=now();
   return true;
  }catch{if(running===mine)lastAt=now();return false;}
  finally{input.signal?.removeEventListener("abort",link);if(running===mine)running=undefined;}
 }});
}
