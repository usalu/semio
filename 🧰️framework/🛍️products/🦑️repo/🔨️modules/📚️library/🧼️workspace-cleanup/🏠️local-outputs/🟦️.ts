import{execFile,spawn}from"node:child_process";
import{appendFileSync,mkdirSync,readdirSync,readlinkSync,renameSync,statSync}from"node:fs";
import{join,relative}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{localOnlyPathV1,localOnlyRefusalV1}from"../../../🤝️shared-worktree/🚧️boundary/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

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

/** ⚖️ The whole decision table, pure: an output of an unknown ticket is never removed, nor is one of an open ticket unless the volume is short and the folder idle for `abandonedOpenIdleMilliseconds` (an abandoned ticket must not keep a full worker from building), a folder with a live process or with processes that cannot be determined is never removed, and a closed ticket's folder goes only after the idle limit that fits (pressure, big, age).
 * @see ./🧪️tests/🟦️.ts */
export function decideLocalOutputRemovalV1(input:LocalOutputDecisionInputV1,policy:typeof LOCAL_OUTPUT_POLICY_V1=LOCAL_OUTPUT_POLICY_V1):LocalOutputDecisionV1{
 if(input.status==="unknown")return{allow:false,reason:"unknown-ticket"};
 if(input.status==="open"&&!(input.pressure&&input.idleMs>=policy.abandonedOpenIdleMilliseconds))return{allow:false,reason:"open-ticket"};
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

export type LocalOutputAuditRowV1=Readonly<{version:1;at:string;actor:string;path:string;outcome:"allowed"|"refused"|"removed"|"failed"|"would-remove";reason:LocalOutputReasonV1|"not-allowed";dryRun:boolean;text:Readonly<{en:string;de:string}>;pids?:readonly number[]}>;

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

/** 🚫️ A deletion of a local-only path by anyone but the worker: nothing is deleted, the refusal is written to the audit log and returned as a bilingual line. Paths that are not local-only are not this policy's business (`undefined`).
 * @see ./🧪️tests/🟦️.ts */
export function refuseForeignLocalOutputRemovalV1(root:string,absolute:string,actor:string,at:()=>number=Date.now):string|undefined{
 const path=relative(root,absolute).split("\\").join("/");
 if(path===""||path.startsWith("..")||!localOnlyPathV1(path))return undefined;
 const text=Object.freeze({en:localOnlyRefusalV1(actor,path,"en"),de:localOnlyRefusalV1(actor,path,"de")});
 auditLocalOutputV1(root,{version:1,at:new Date(at()).toISOString(),actor,path,outcome:"refused",reason:"foreign-actor",dryRun:false,text});
 return text.en+" / "+text.de;
}

/** 🔡️ Compares command lines whatever the locale of `ps`: every byte of a multibyte character becomes `?`, which is also what `ps` prints for it in the C locale. */
const asciiMask=(text:string):string=>Buffer.from(text,"utf8").toString("latin1").replace(/[^\u0020-\u007e]/gu,"?");
const withoutSelf=(pids:readonly number[]):number[]=>pids.filter(pid=>pid!==process.pid&&pid!==process.ppid);

/** 🧾️ The pids of a `ps -axww -o pid=,command=` table whose command line names the ticket folder, whatever the normalization or locale of the names; this process and its parent never count. Pure: the process table is the only input. */
export function ticketProcessesInTableV1(table:string,ticketFolder:string):number[]{
 const needles=[ticketFolder,ticketFolder.normalize("NFC"),ticketFolder.normalize("NFD")].map(asciiMask),found:number[]=[];
 for(const line of table.split("\n")){
  const match=/^\s*(\d+)\s(.*)$/u.exec(line);
  if(match!==null&&needles.some(needle=>asciiMask(match[2]!).includes(needle)))found.push(Number(match[1]));
 }
 return withoutSelf(found);
}

/** 🔎️ The live processes that work on a ticket: every process whose command line names the ticket folder (a lane script, its waiter, a runner) found through the process table, asynchronously so that a worker keeps its heartbeat. `null` when the table cannot be read within the time limit or the platform has no reader (the caller then refuses). */
export function ticketProcessesV1(ticketFolder:string,options:Readonly<{timeoutMs?:number;signal?:AbortSignal}>={}):Promise<number[]|null>{
 if(process.platform==="win32")return Promise.resolve(null);
 return new Promise(done=>{
  execFile("ps",["-axww","-o","pid=,command="],{timeout:options.timeoutMs??LOCAL_OUTPUT_POLICY_V1.holderTimeoutMilliseconds,signal:options.signal,maxBuffer:64*2**20,env:{...process.env,LC_ALL:process.platform==="darwin"?"en_US.UTF-8":"C.UTF-8"}},(error,stdout)=>{
   done(error!==null?null:ticketProcessesInTableV1(String(stdout),ticketFolder));
  });
 });
}

/** 🛡️ Everything alive that works on a ticket's output (the two questions run one after the other, because the `lsof` that answers the second names the folder in its own command line): processes naming the ticket folder plus processes holding a file or a working directory below the output folder. `null` as soon as one of the two cannot answer. */
export async function localOutputHoldersV1(ticketFolder:string,folder:string,options:Readonly<{timeoutMs?:number;signal?:AbortSignal}>={}):Promise<number[]|null>{
 const named=await ticketProcessesV1(ticketFolder,options),opened=named===null?null:await openersV1(folder,options);
 return named===null||opened===null?null:[...new Set([...named,...opened])].sort((a,b)=>a-b);
}

/** 📂️ The live processes that hold a file open below a folder or have it as working directory: `lsof` where it exists, the `/proc` table on Linux, `null` when neither can answer within the time limit. A file instead of a folder names its own holders. Never blocks the event loop. */
export function openersV1(folder:string,options:Readonly<{timeoutMs?:number;signal?:AbortSignal}>={}):Promise<number[]|null>{
 const timeout=options.timeoutMs??LOCAL_OUTPUT_POLICY_V1.holderTimeoutMilliseconds;
 if(process.platform==="win32")return Promise.resolve(null);
 return new Promise(done=>{
  execFile("lsof",["-nP","-Fp",...statSync(folder,{throwIfNoEntry:false})?.isFile()?["--",folder]:["+D",folder]],{timeout,signal:options.signal,maxBuffer:16*2**20},(error,stdout)=>{
   const code=(error as{code?:unknown}|null)?.code;
   if(error===null||code===1)return done(withoutSelf([...String(stdout).matchAll(/^p(\d+)$/gmu)].map(row=>Number(row[1]))));
   if(code==="ENOENT"&&process.platform==="linux")return done(procOpenersV1(folder));
   done(null);
  });
 });
}

/** 📜️ Every path a live process holds open or works in, from ONE `lsof` listing of the machine, so asking about many folders costs what asking about one costs; `null` when it cannot be asked within the time limit. Never blocks the event loop. */
export function openPathsV1(options:Readonly<{timeoutMs?:number;signal?:AbortSignal}>={}):Promise<readonly (readonly [number,string])[]|null>{
 if(process.platform==="win32")return Promise.resolve(null);
 return new Promise(done=>{
  const child=spawn("lsof",["-nP","-Fpn"],{timeout:options.timeoutMs??LOCAL_OUTPUT_POLICY_V1.holderTimeoutMilliseconds,signal:options.signal,stdio:["ignore","pipe","ignore"]}),rows:[number,string][]=[];
  let holder=0,rest="",failed=false;
  child.stdout.setEncoding("utf8").on("data",(chunk:string)=>{
   const lines=(rest+chunk).split("\n");rest=lines.pop()!;
   for(const line of lines)if(line.startsWith("p"))holder=Number(line.slice(1));else if(line.startsWith("n/")&&holder!==process.pid&&holder!==child.pid)rows.push([holder,line.slice(1)]);
  });
  child.once("error",()=>{failed=true;});
  child.once("close",(code,signal)=>done(!failed&&signal===null&&(code===0||code===1)&&rows.length>0?rows:null));
 });
}

/** 🔎️ The processes of one listing that hold a folder or something below it. */
export const holdersBelowV1=(rows:readonly (readonly [number,string])[],folder:string):number[]=>[...new Set(rows.filter(([,path])=>path===folder||path.startsWith(folder+"/")).map(([holder])=>holder))].sort((a,b)=>a-b);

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
