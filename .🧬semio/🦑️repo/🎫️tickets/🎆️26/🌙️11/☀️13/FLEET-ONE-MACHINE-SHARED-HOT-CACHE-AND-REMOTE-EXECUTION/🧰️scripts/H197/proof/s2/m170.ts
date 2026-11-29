import{execFile}from"node:child_process";
import{appendFileSync,mkdirSync,readFileSync,readdirSync,readlinkSync,renameSync,statSync,writeFileSync}from"node:fs";
import{join,relative}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{localOnlyPathV1,localOnlyRefusalV1}from"../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts";
import schema from"./m174.json"with{type:"json"};

/** 🏠️ The policy of the local output worker: who may clear local outputs, after how long, and where the audit log lives.
 * @see ./🧬️schema/🔣️.json */
export const LOCAL_OUTPUT_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual catalog of the verdicts and the audit. */
export const LOCAL_OUTPUT_TEXTS_V1=bindCatalogV1("local-outputs",schema.definitions.Messages.const);
export type LocalOutputReasonV1=(typeof schema.definitions.Reasons.enum)[number];
export type LocalOutputStatusV1="open"|"closed"|"unknown";
export type LocalOutputDecisionInputV1=Readonly<{status:LocalOutputStatusV1;holders:readonly number[]|null;idleMs:number;bytes:number;pressure:boolean}>;
export type LocalOutputDecisionV1=Readonly<{allow:boolean;reason:LocalOutputReasonV1}>;
export type LocalOutputLanguageV1="en"|"de"|"both";

/** 🎫️ Reads the status of a ticket manifest text: only an explicit `closed` closes it; a missing, unreadable or status-less manifest is `unknown` and protects like an open ticket. */
export function localOutputTicketStatusV1(text:string|null):LocalOutputStatusV1{
 if(text===null)return"unknown";
 try{const status=(JSON.parse(text) as{status?:unknown}|null)?.status;return status==="closed"?"closed":typeof status==="string"?"open":"unknown";}catch{return"unknown";}
}

/** ⚖️ The whole decision table, pure: an output of an open or unknown ticket is never removed, a folder with a live process or with processes that cannot be determined is never removed, and a closed ticket's folder goes only after the idle limit that fits (pressure, big, age).
 * @see ./🧪️tests/🟦️.ts */
export function decideLocalOutputRemovalV1(input:LocalOutputDecisionInputV1,policy:typeof LOCAL_OUTPUT_POLICY_V1=LOCAL_OUTPUT_POLICY_V1):LocalOutputDecisionV1{
 if(input.status==="open")return{allow:false,reason:"open-ticket"};
 if(input.status==="unknown")return{allow:false,reason:"unknown-ticket"};
 if(input.holders===null)return{allow:false,reason:"holders-unknown"};
 if(input.holders.length>0)return{allow:false,reason:"held"};
 const[limit,reason]=input.pressure?[policy.pressureIdleMilliseconds,"pressure"as const]:input.bytes>=policy.bigBytes?[policy.bigIdleMilliseconds,"big"as const]:[policy.idleMilliseconds,"age"as const];
 return input.idleMs>=limit?{allow:true,reason}:{allow:false,reason:"recent"};
}

/** 🗣️ One text of the catalog in one language or both joined by ` / `. */
export function localOutputTextV1(key:string,values:Record<string,string|number>,language:LocalOutputLanguageV1="both"):string{
 const one=(lang:"en"|"de")=>handleTextV1(LOCAL_OUTPUT_TEXTS_V1,key,lang,values);
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

/** 🧾️ The bilingual sentence of a verdict, with the pids when a process holds the folder. */
export function localOutputVerdictTextV1(path:string,decision:LocalOutputDecisionV1,holders:readonly number[]|null,language:LocalOutputLanguageV1="both"):string{
 const reason=localOutputTextV1("reason."+decision.reason,decision.reason==="held"?{pids:(holders??[]).join(", ")}:{},language);
 return localOutputTextV1(decision.allow?"verdict.allow":"verdict.refuse",{path,reason},language);
}

export type LocalOutputAuditRowV1=Readonly<{version:1;at:string;actor:string;path:string;outcome:"allowed"|"refused"|"removed"|"failed"|"would-remove"|"reported";reason:LocalOutputReasonV1|"not-allowed";dryRun:boolean;text:Readonly<{en:string;de:string}>;pids?:readonly number[]}>;

/** 📒️ Appends one row to the audit log of this machine (`.cache/f/local-outputs/audit.jsonl`, local like the outputs themselves, rotated once at `auditMaxBytes`); a log that cannot be written is reported by the return text and never stops the caller. */
export function auditLocalOutputV1(root:string,row:LocalOutputAuditRowV1):string|undefined{
 const file=join(root,...LOCAL_OUTPUT_POLICY_V1.auditPath);
 try{
  mkdirSync(join(file,".."),{recursive:true});
  try{if(statSync(file).size>LOCAL_OUTPUT_POLICY_V1.auditMaxBytes)renameSync(file,file+".1");}catch{}
  appendFileSync(file,JSON.stringify(row)+"\n");
  return undefined;
 }catch(error){return localOutputTextV1("audit.failed",{path:file,message:String((error as Error)?.message??error).slice(0,200)});}
}

export type LocalOutputActorVerdictV1=Readonly<{allow:boolean;reason:"worker"|"ticket-close"|"owner"|"foreign-actor"|"foreign-ticket"|"worker-plan-only"}>;
const ticketSegment=/^[^\d]*(\d+)$/u;
/** 🎫️ The ticket a root-relative path below the tickets lies in, as `YY/MM/DD/SLUG` (the emoji of the year, month and day folders dropped), `undefined` for any other path. Pure. */
export function localOutputTicketOfPathV1(path:string):string|undefined{
 const parts=path.split("\\").join("/").split("/").map(part=>part.normalize("NFC")),at=parts.findIndex((part,index)=>part.endsWith("tickets")&&parts[index-1]?.endsWith("repo")===true);
 if(at<0||parts.length<at+5)return undefined;
 const numbers=parts.slice(at+1,at+4).map(part=>ticketSegment.exec(part)?.[1]);
 return numbers.some(value=>value===undefined)||parts[at+4]===""?undefined:[...numbers,parts[at+4]].join("/");
}
/** ⚖️ Who may clear the local outputs of a ticket, pure: the close of that very ticket (`ticket-close:<ticket>`, the only path that removes the output of a closed ticket) and the owner of that very ticket (`owner:<ticket>`, the only one that removes the output of an open ticket); the local output worker clears the local outputs that belong to no ticket and only reports a ticket's (`worker-plan-only`); any other component, and the close or the owner of another ticket, is refused. Language-agnostic: the Python model beside the tests decides the same rows alike.
 * @see ./🧪️tests/🔐️ownership/🟦️.ts */
export function decideLocalOutputActorV1(actor:string,ticket:string|undefined,policy:typeof LOCAL_OUTPUT_POLICY_V1=LOCAL_OUTPUT_POLICY_V1):LocalOutputActorVerdictV1{
 if(actor===policy.owner)return ticket===undefined?{allow:true,reason:"worker"}:{allow:false,reason:"worker-plan-only"};
 for(const[prefix,reason]of[[policy.closeActorPrefix,"ticket-close"],[policy.ownerActorPrefix,"owner"]]as const)if(actor.startsWith(prefix))return ticket!==undefined&&actor.slice(prefix.length)===ticket?{allow:true,reason}:{allow:false,reason:"foreign-ticket"};
 return{allow:false,reason:"foreign-actor"};
}

/** 🚫️ The typed refusal of a removal of local outputs: which rule refused, who asked, the root-relative path, the ticket and the live writers, with the sentence in both languages. */
export class LocalOutputFaultV1 extends Error{
 readonly code:"foreign-actor"|"foreign-ticket"|"writers-live"|"worker-plan-only";
 readonly actor:string;
 readonly path:string;
 readonly ticket:string|undefined;
 readonly pids:readonly number[];
 readonly text:Readonly<{en:string;de:string}>;
 constructor(code:LocalOutputFaultV1["code"],actor:string,path:string,ticket:string|undefined,pids:readonly number[]){
  const text=Object.freeze(code==="foreign-actor"?{en:localOnlyRefusalV1(actor,path,"en"),de:localOnlyRefusalV1(actor,path,"de")}:{en:localOutputTextV1("fault.refused",{actor,path,reason:localOutputTextV1("reason."+code,{ticket:ticket??"",pids:pids.join(", ")},"en")},"en"),de:localOutputTextV1("fault.refused",{actor,path,reason:localOutputTextV1("reason."+code,{ticket:ticket??"",pids:pids.join(", ")},"de")},"de")});
  super(text.en+" / "+text.de);this.name="LocalOutputFaultV1";this.code=code;this.actor=actor;this.path=path;this.ticket=ticket;this.pids=pids;this.text=text;
 }
}

/** 🚫️ Judges a deletion of a local-only path: nothing happens for a path that is not local-only (`undefined`), the typed fault for an actor that may not clear it (foreign component, foreign ticket) or for a ticket with live writers (everyone but the owner of that ticket), written to the audit log. `writers` are the pids the caller found in the writer registry of the ticket. Paths that are not local-only are not this policy's business.
 * @see ./🧪️tests/🟦️.ts */
export function localOutputFaultOfRemovalV1(root:string,absolute:string,actor:string,options:Readonly<{writers?:readonly number[];at?:()=>number}>={}):LocalOutputFaultV1|undefined{
 const path=relative(root,absolute).split("\\").join("/");
 if(path===""||path.startsWith("..")||!localOnlyPathV1(path))return undefined;
 const ticket=localOutputTicketOfPathV1(path),verdict=decideLocalOutputActorV1(actor,ticket),writers=options.writers??[];
 const code=!verdict.allow?verdict.reason as"foreign-actor"|"foreign-ticket"|"worker-plan-only":writers.length>0&&verdict.reason!=="owner"&&verdict.reason!=="worker"?"writers-live":undefined;
 if(code===undefined)return undefined;
 const fault=new LocalOutputFaultV1(code,actor,path,ticket,writers);
 auditLocalOutputV1(root,{version:1,at:new Date((options.at??Date.now)()).toISOString(),actor,path,outcome:"refused",reason:code,dryRun:false,text:fault.text,...writers.length>0?{pids:writers}:{}});
 return fault;
}

export type LocalOutputLeftoverV1=Readonly<{version:1;atMs:number;complete:boolean;folders:readonly Readonly<{path:string;files:number;bytes:number;idleHours:number;reason:"age"|"big"|"pressure"}>[]}>;
/** 📋️ Writes what the sweep found in closed tickets that `ticket_close` should have removed (`.cache/f/local-outputs/leftover.json`, written aside and renamed, at most `leftoverMaximumFolders` folders, the biggest first); a record that cannot be written is reported by the return text and never stops the sweep.
 * @see ./🧬️schema/🔣️.json */
export function writeLocalOutputLeftoverV1(root:string,record:LocalOutputLeftoverV1):string|undefined{
 const file=join(root,...LOCAL_OUTPUT_POLICY_V1.leftoverPath),folders=[...record.folders].sort((left,right)=>right.bytes-left.bytes||(left.path<right.path?-1:left.path>right.path?1:0)).slice(0,LOCAL_OUTPUT_POLICY_V1.leftoverMaximumFolders);
 try{mkdirSync(join(file,".."),{recursive:true});const temporary=file+"."+process.pid+".tmp";writeFileSync(temporary,JSON.stringify({...record,folders}));renameSync(temporary,file);return undefined;}
 catch(error){return localOutputTextV1("audit.failed",{path:file,message:String((error as Error)?.message??error).slice(0,200)});}
}
/** 📋️ The record of the last sweep when it is valid and not older than `maximumAgeMs`; `undefined` otherwise (no record, damaged, stale: nothing is claimed). */
export function readLocalOutputLeftoverV1(root:string,nowMs:number,maximumAgeMs:number):LocalOutputLeftoverV1|undefined{
 try{
  const record=JSON.parse(readFileSync(join(root,...LOCAL_OUTPUT_POLICY_V1.leftoverPath),"utf8")) as LocalOutputLeftoverV1;
  const valid=record.version===1&&Number.isSafeInteger(record.atMs)&&typeof record.complete==="boolean"&&Array.isArray(record.folders)&&record.folders.length<=LOCAL_OUTPUT_POLICY_V1.leftoverMaximumFolders&&record.folders.every(row=>typeof row.path==="string"&&Number.isSafeInteger(row.files)&&Number.isSafeInteger(row.bytes)&&Number.isSafeInteger(row.idleHours)&&["age","big","pressure"].includes(row.reason));
  return valid&&nowMs-record.atMs<=maximumAgeMs&&record.atMs<=nowMs+60000?record:undefined;
 }catch{return undefined;}
}

/** 🚫️ The refusal line of `localOutputFaultOfRemovalV1` for callers that skip a path and report (`repo clean`): the bilingual sentence, `undefined` when the removal is not refused. */
export function refuseForeignLocalOutputRemovalV1(root:string,absolute:string,actor:string,at:()=>number=Date.now,writers:readonly number[]=[]):string|undefined{
 return localOutputFaultOfRemovalV1(root,absolute,actor,{at,writers})?.message;
}

/** 🔡️ Compares command lines whatever the locale of `ps`: every byte of a multibyte character becomes `?`, which is also what `ps` prints for it in the C locale. */
const asciiMask=(text:string):string=>Buffer.from(text,"utf8").toString("latin1").replace(/[^\u0020-\u007e]/gu,"?");
const withoutSelf=(pids:readonly number[]):number[]=>pids.filter(pid=>pid!==process.pid&&pid!==process.ppid);

/** 🔎️ The live processes that work on a ticket: every process whose command line names the ticket folder (a lane script, its waiter, a runner) found through the process table, asynchronously so that a worker keeps its heartbeat. `null` when the table cannot be read within the time limit or the platform has no reader (the caller then refuses). */
export function ticketProcessesV1(ticketFolder:string,options:Readonly<{timeoutMs?:number;signal?:AbortSignal}>={}):Promise<number[]|null>{
 if(process.platform==="win32")return Promise.resolve(null);
 return new Promise(done=>{
  execFile("ps",["-axww","-o","pid=,command="],{timeout:options.timeoutMs??LOCAL_OUTPUT_POLICY_V1.holderTimeoutMilliseconds,signal:options.signal,maxBuffer:64*2**20,env:{...process.env,LC_ALL:process.platform==="darwin"?"en_US.UTF-8":"C.UTF-8"}},(error,stdout)=>{
   if(error!==null)return done(null);
   const needles=[ticketFolder,ticketFolder.normalize("NFC"),ticketFolder.normalize("NFD")].map(asciiMask),found:number[]=[];
   for(const line of String(stdout).split("\n")){
    const match=/^\s*(\d+)\s(.*)$/u.exec(line);
    if(match!==null&&needles.some(needle=>asciiMask(match[2]!).includes(needle)))found.push(Number(match[1]));
   }
   done(withoutSelf(found));
  });
 });
}

/** 🛡️ Everything alive that works on a ticket's output (the two questions run one after the other, because the `lsof` that answers the second names the folder in its own command line): processes naming the ticket folder plus processes holding a file or a working directory below the output folder. `null` as soon as one of the two cannot answer. */
export async function localOutputHoldersV1(ticketFolder:string,folder:string,options:Readonly<{timeoutMs?:number;signal?:AbortSignal}>={}):Promise<number[]|null>{
 const named=await ticketProcessesV1(ticketFolder,options),opened=named===null?null:await openersV1(folder,options);
 return named===null||opened===null?null:[...new Set([...named,...opened])].sort((a,b)=>a-b);
}

/** 📂️ The live processes that hold a file open below a folder or have it as working directory: `lsof` where it exists, the `/proc` table on Linux, `null` when neither can answer within the time limit. Never blocks the event loop. */
export function openersV1(folder:string,options:Readonly<{timeoutMs?:number;signal?:AbortSignal}>={}):Promise<number[]|null>{
 const timeout=options.timeoutMs??LOCAL_OUTPUT_POLICY_V1.holderTimeoutMilliseconds;
 if(process.platform==="win32")return Promise.resolve(null);
 return new Promise(done=>{
  execFile("lsof",["-nP","-Fp","+D",folder],{timeout,signal:options.signal,maxBuffer:16*2**20},(error,stdout)=>{
   const code=(error as{code?:unknown}|null)?.code;
   if(error===null||code===1)return done(withoutSelf([...String(stdout).matchAll(/^p(\d+)$/gmu)].map(row=>Number(row[1]))));
   if(code==="ENOENT"&&process.platform==="linux")return done(procOpenersV1(folder));
   done(null);
  });
 });
}

/** 🐧️ The Linux fallback of `openersV1`: working directories and open descriptors that lead below the folder. */
export function procOpenersV1(folder:string):number[]|null{
 try{
  const found:number[]=[],inside=(target:string):boolean=>target===folder||target.startsWith(folder+"/");
  for(const name of readdirSync("/proc")){
   if(!/^\d+$/u.test(name))continue;
   try{
    if(inside(readlinkSync(`/proc/${name}/cwd`))){found.push(Number(name));continue;}
    if(readdirSync(`/proc/${name}/fd`).some(fd=>{try{return inside(readlinkSync(`/proc/${name}/fd/${fd}`));}catch{return false;}}))found.push(Number(name));
   }catch{}
  }
  return withoutSelf(found);
 }catch{return null;}
}
