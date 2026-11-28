import{randomBytes}from"node:crypto";
import{mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{isAbsolute,join,normalize}from"node:path";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{WatchCancelledErrorV1,scanWatchV1,validateWatchDocumentV1,watchPolicyV1,type WatchEnteredV1,type WatchFindingV1,type WatchLeftV1,type WatchOperationV1,type WatchOutcomeV1,type WatchPolicyV1,type WatchStageV1}from"../🟦️.ts";

/** 🗄️ The registry of running operations: one small JSON file per operation, replaced atomically on every stage change (and at most once per second on a beat), so the watchdog of another process or machine tool reads a whole record or none.
 * @see ../🟦️.ts the records and the scan */
export function watchDirectoryV1(root:string,environment:Readonly<Record<string,string|undefined>>=process.env,policy:WatchPolicyV1=watchPolicyV1):string{
 const named=environment[policy.environment.directory];
 return named!==undefined&&named!==""&&isAbsolute(named)?normalize(named):machinePathV1(root,...policy.store.relative);
}

const identifier=(text:string):string=>text.replace(/[^A-Za-z0-9._:-]+/gu,"_").slice(0,96)||"unknown";
const atomic=(path:string,text:string):void=>{const temporary=`${path}.${randomBytes(4).toString("hex")}.tmp`;writeFileSync(temporary,text,{mode:0o600});renameSync(temporary,path);};

/** 🧭️ The handle an operation keeps: its id, its cancellation signal and the four calls it makes. */
export type WatchHandleV1=Readonly<{
 id:string;signal:AbortSignal;
 stage:(id:string)=>void;
 beat:(progress?:Readonly<{done:number;total:number|null}>)=>void;
 end:(outcome:WatchOutcomeV1)=>void;
 cancel:(reason?:unknown)=>void;
 record:()=>WatchOperationV1;
}>;
export type WatchBeginV1=Readonly<{directory:string;kind:string;agent:string;id?:string;stages?:readonly WatchStageV1[];signal?:AbortSignal;now?:()=>number;pid?:number;policy?:WatchPolicyV1}>;

/** ▶️ Starts an operation: declares its stages (default: the table of its kind) and writes its first record. `stage()` is the cancel-first gate: on a cancelled operation it records the cancellation and throws before the stage is entered. */
export function beginWatchedOperationV1(options:WatchBeginV1):WatchHandleV1{
 const policy=options.policy??watchPolicyV1,now=options.now??Date.now,controller=new AbortController(),kinds=policy.kinds as unknown as Record<string,readonly WatchStageV1[]>;
 const declared=[...options.stages??kinds[options.kind]??[]],id=identifier(options.id??`${options.kind}-${options.pid??process.pid}-${randomBytes(3).toString("hex")}`),file=join(options.directory,`${id}.json`);
 if(options.signal?.aborted)controller.abort(options.signal.reason);else options.signal?.addEventListener("abort",()=>controller.abort(options.signal!.reason),{once:true});
 let record:WatchOperationV1={version:1,id,kind:options.kind,agent:identifier(options.agent),pid:options.pid??process.pid,startedAtMilliseconds:now(),declared,stage:null,beatAtMilliseconds:now(),progress:null,history:[],endedAtMilliseconds:null,outcome:null},written=Number.NEGATIVE_INFINITY;
 const write=():void=>{mkdirSync(options.directory,{recursive:true});atomic(file,JSON.stringify(record));written=now();};
 const leave=(at:number):readonly WatchLeftV1[]=>record.stage===null?record.history:[...record.history,{id:record.stage.id,enteredAtMilliseconds:record.stage.enteredAtMilliseconds,leftAtMilliseconds:at}].slice(-policy.store.maximumHistory);
 const end=(outcome:WatchOutcomeV1):void=>{if(record.endedAtMilliseconds!==null)return;const at=now();record={...record,history:leave(at),stage:null,beatAtMilliseconds:at,endedAtMilliseconds:at,outcome};write();};
 write();
 return{
  id,signal:controller.signal,record:()=>record,
  cancel:reason=>controller.abort(reason),
  end,
  beat(progress){
   const at=now();record={...record,beatAtMilliseconds:at,progress:progress??record.progress};
   if(at-written>=policy.store.beatMinimumIntervalMilliseconds)write();
  },
  stage(stageId){
   if(controller.signal.aborted){const text=policy.texts.cancelled;end("cancelled");throw new WatchCancelledErrorV1(stageId,id,{en:text.en.replace("{stage}",stageId),de:text.de.replace("{stage}",stageId)});}
   const at=now(),row=declared.find(stage=>stage.id===stageId),entered:WatchEnteredV1={id:identifier(stageId),enteredAtMilliseconds:at,budgetMilliseconds:row?.budgetMilliseconds??policy.fallbackBudgetMilliseconds,declared:row!==undefined};
   record={...record,history:leave(at),stage:entered,beatAtMilliseconds:at,progress:null};write();
  },
 };
}

/** 🪜️ Runs one step of an operation, cancel-first: a cancelled operation never enters the stage and `work` is never called; a cancellation during the work ends the operation as cancelled. The caller ends the operation on success or failure. */
export async function runWatchedStepV1<T>(handle:WatchHandleV1,stageId:string,work:(signal:AbortSignal)=>Promise<T>|T):Promise<T>{
 handle.stage(stageId);
 try{return await work(handle.signal);}
 catch(error){if(handle.signal.aborted)handle.end("cancelled");throw error;}
}

export type WatchStepV1<T=unknown>=Readonly<{id:string;run:(signal:AbortSignal)=>Promise<T>|T}>;
/** 🪜️ A whole job: its steps in order, each through `runWatchedStepV1`; the operation ends ok, failed or cancelled. */
export async function runWatchedStepsV1(handle:WatchHandleV1,steps:readonly WatchStepV1[]):Promise<readonly unknown[]>{
 const results:unknown[]=[];
 try{for(const step of steps)results.push(await runWatchedStepV1(handle,step.id,step.run));handle.end("ok");return results;}
 catch(error){handle.end(handle.signal.aborted?"cancelled":"failed");throw error;}
}

/** 📖️ Reads every record of the directory that satisfies the closed schema; unreadable or foreign files are counted, never thrown. */
export function readWatchRecordsV1(directory:string,policy:WatchPolicyV1=watchPolicyV1):Readonly<{records:readonly WatchOperationV1[];invalid:number}>{
 let names:string[]=[];try{names=readdirSync(directory).filter(name=>name.endsWith(".json")).sort();}catch{return{records:[],invalid:0};}
 const records:WatchOperationV1[]=[];let invalid=0;
 for(const name of names.slice(0,policy.store.maximumRecords)){
  try{const value=JSON.parse(readFileSync(join(directory,name),"utf8"));if(validateWatchDocumentV1("Operation",value).length===0)records.push(value as WatchOperationV1);else invalid++;}catch{invalid++;}
 }
 return{records,invalid};
}

/** 🧹️ Removes ended records older than the keep time and temporary files of crashed writers. */
export function pruneWatchV1(directory:string,now:number,policy:WatchPolicyV1=watchPolicyV1):number{
 let removed=0,names:string[]=[];try{names=readdirSync(directory);}catch{return 0;}
 for(const name of names){
  const path=join(directory,name);
  try{
   if(name.endsWith(".tmp")){if(now-statSync(path).mtimeMs>policy.store.endedKeepMilliseconds){rmSync(path,{force:true});removed++;}continue;}
   if(!name.endsWith(".json"))continue;
   const value=JSON.parse(readFileSync(path,"utf8")) as {endedAtMilliseconds?:number|null};
   if(typeof value.endedAtMilliseconds==="number"&&now-value.endedAtMilliseconds>policy.store.endedKeepMilliseconds){rmSync(path,{force:true});removed++;}
  }catch{}
 }
 return removed;
}

/** 🔭️ Whether a process lives (a permission error still means it lives). */
export const watchAliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🩺️ One watchdog pass: read, scan, prune; the findings are what the fleet status names. */
export function scanWatchDirectoryV1(directory:string,options:Readonly<{now?:number;alive?:(pid:number)=>boolean;policy?:WatchPolicyV1;prune?:boolean}>={}):Readonly<{findings:readonly WatchFindingV1[];records:number;invalid:number;pruned:number}>{
 const policy=options.policy??watchPolicyV1,now=options.now??Date.now(),read=readWatchRecordsV1(directory,policy);
 return{findings:scanWatchV1(read.records,now,{alive:options.alive??watchAliveV1,policy}),records:read.records.length,invalid:read.invalid,pruned:options.prune===false?0:pruneWatchV1(directory,now,policy)};
}
