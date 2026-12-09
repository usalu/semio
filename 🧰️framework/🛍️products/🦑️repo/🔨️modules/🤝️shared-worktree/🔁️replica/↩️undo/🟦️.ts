import {randomBytes} from "node:crypto";
import {link,lstat,mkdir,rename,rm,symlink} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {blobPathV1,copyVerifiedV1,isPathV1,parseHlcV1,readEventSpansV1,readHeadV1,type FleetCursorV1,type FleetEventV1} from "../../📒️journal/🟦️.ts";
import {DELETE_TRASH_RETENTION_MILLISECONDS_V1} from "../🧯️delete-breaker/🟦️.ts";
import {listDeleteBatchesV1,readDeleteBatchV1} from "../🧯️delete-breaker/🗑️ledger/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** ↩️ The request of an undo: the origin whose deletes are taken back, the window of the hlc milliseconds and whether to only count. */
export type UndoRequestV1=Readonly<{origin:string;sinceMs:number;untilMs:number;dryRun:boolean}>;

/** 📊️ What an undo found and did; every path that is not restored is counted under the reason it was left. */
export type UndoReportV1=Readonly<{version:1;dryRun:boolean;cancelled:boolean;scanned:number;candidates:number;present:number;blocked:number;unknown:number;missingBlob:number;mismatch:number;restored:number;links:number}>;

/** 🚦️ Where an undo is: the stage, the paths or segments done and the total. */
export type UndoProgressV1=(stage:"scan"|"restore",done:number,total:number)=>void;

const progressEvery=schema.definitions.Policy.const.progressEvery,dotted=/(?:^|\/)\.\.?(?:\/|$)/u,missing=(error:unknown):boolean=>(error as {code?:string}).code==="ENOENT";

/** 💬️ Renders one catalogue message in one language. */
export function undoTextV1(language:"en"|"de",key:string,variables:Readonly<Record<string,string|number>>={}):string{
 const message=(texts.messages as Readonly<Record<string,Readonly<Record<"en"|"de",string>>>>)[key];
 if(message===undefined)throw Error(`Declared undo message required: ${key}`);
 return message[language].replace(/\{([a-z0-9]+)\}/gu,(_,name:string)=>{const value=variables[name];if(value===undefined)throw Error(`Undo message variable missing: ${name}`);return String(value);});
}

async function blocked(worktree:string,path:string):Promise<boolean>{
 let directory=worktree;
 for(const part of path.split("/").slice(0,-1)){
  directory=join(directory,part);
  const info=await lstat(directory).catch(error=>{if(missing(error))return undefined;throw error;});
  if(info===undefined)return false;
  if(!info.isDirectory())return true;
 }
 return false;
}

async function placeFile(source:string,target:string,sha256:string,executable:boolean,signal:AbortSignal|undefined,dryRun:boolean):Promise<"restored"|"present"|"mismatch">{
 const temporary=dryRun?join(tmpdir(),`undo-${randomBytes(6).toString("hex")}.tmp`):`${target}.undo-${randomBytes(6).toString("hex")}.tmp`;
 if(!dryRun)await mkdir(dirname(target),{recursive:true});
 if(await copyVerifiedV1(source,temporary,sha256,{signal,sync:!dryRun,mode:executable?0o755:0o644})==="corrupt")return "mismatch";
 if(dryRun){await rm(temporary,{force:true});return "restored";}
 try{await link(temporary,target);await rm(temporary,{force:true});return "restored";}
 catch(error){
  if((error as {code?:string}).code==="EEXIST"){await rm(temporary,{force:true});return "present";}
  if(await lstat(target).then(()=>true,inner=>{if(missing(inner))return false;throw inner;})){await rm(temporary,{force:true});return "present";}
  await rename(temporary,target);
  return "restored";
 }
}

type Entry=Readonly<{base:string|null;link:boolean;executable:boolean;target?:string}>;
type Counts={scanned:number;candidates:number;present:number;blocked:number;unknown:number;missingBlob:number;mismatch:number;restored:number;links:number};

async function restoreEntries(storeRoot:string,worktree:string,wanted:readonly (readonly [string,Entry])[],dryRun:boolean,counts:Counts,signal:AbortSignal|undefined,progress:UndoProgressV1|undefined):Promise<void>{
  let done=0;
  for(const [path,event] of wanted){
   signal?.throwIfAborted();
   if(++done%progressEvery===0||done===wanted.length)progress?.("restore",done,wanted.length);
   const target=join(worktree,...path.split("/"));
   if(!isPathV1(path)||dotted.test(path)||await blocked(worktree,path)){counts.blocked++;continue;}
   if(await lstat(target).then(()=>true,error=>{if(missing(error))return false;throw error;})){counts.present++;continue;}
   if(event.link){
    if(!dryRun){
     await mkdir(dirname(target),{recursive:true});
     try{await symlink(event.target!,target);}catch(error){if((error as {code?:string}).code==="EEXIST"){counts.present++;continue;}throw error;}
    }
    counts.restored++;counts.links++;continue;
   }
   if(event.base===null){counts.unknown++;continue;}
   const source=blobPathV1(storeRoot,event.base);
   if(!await lstat(source).then(()=>true,error=>{if(missing(error))return false;throw error;})){counts.missingBlob++;continue;}
   const verdict=await placeFile(source,target,event.base,event.executable,signal,dryRun);
   if(verdict==="restored")counts.restored++;else if(verdict==="present")counts.present++;else counts.mismatch++;
  }
}

/** ↩️ Takes back the deletes of one origin: every path whose last event of `origin` in the window is a delete and which is still missing comes back from the content-addressed blob of the `base` of that delete (copied through a temporary file, checked against the sha256 and published without replacing anything) or, when the delete names a symbolic link, as that link; a path whose ancestor is a file or a link is left alone. Cancellation ends the run with `cancelled`, what is restored stays. */
export async function undoDeletesV1(storeRoot:string,worktree:string,request:UndoRequestV1,options:Readonly<{signal?:AbortSignal;progress?:UndoProgressV1}>={}):Promise<UndoReportV1>{
 const {signal,progress}=options,counts={scanned:0,candidates:0,present:0,blocked:0,unknown:0,missingBlob:0,mismatch:0,restored:0,links:0};
 const report=(cancelled:boolean):UndoReportV1=>({version:1,dryRun:request.dryRun,cancelled,...counts});
 try{
  const last=new Map<string,FleetEventV1>(),head=await readHeadV1(storeRoot,request.origin);
  let cursor:FleetCursorV1|undefined;
  while(head!==undefined&&(cursor===undefined||cursor.segment<head.segment||cursor.segment===head.segment&&cursor.bytes<head.bytes)){
   signal?.throwIfAborted();
   const read=await readEventSpansV1(storeRoot,request.origin,cursor,1,head,undefined,signal);
   for(const event of read.events){
    const ms=parseHlcV1(event.hlc).ms;
    if(ms<request.sinceMs||ms>request.untilMs)continue;
    counts.scanned++;last.set(event.path,event);
   }
   if(read.cursor.segment===cursor?.segment&&read.cursor.bytes===cursor?.bytes)break;
   cursor=read.cursor;
   progress?.("scan",Math.min(cursor.segment,head.segment+1),head.segment+1);
  }
  const wanted=[...last].filter(([,event])=>event.operation==="delete").sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:0);
  counts.candidates=wanted.length;
  await restoreEntries(storeRoot,worktree,wanted.map(([path,event]):[string,Entry]=>[path,{base:event.base??null,link:event.kind==="link",executable:event.executable===true,...event.target===undefined?{}:{target:event.target}}]),request.dryRun,counts,signal,progress);
  return report(false);
 }catch(error){
  if(signal?.aborted)return report(true);
  throw error;
 }
}

/** 🗑️ What a restore from the delete batches of the last 24 h asks for: a path or directory (the newest batch that deleted each path below it wins), or one whole batch by `batch`; without `dryRun` it writes. */
export type RestoreRequestV1=Readonly<{target?:string;batch?:string;dryRun:boolean}>;

/** 🗑️ Restores deleted files from the trash: the audit records of the delete batches in the store name the content-addressed blob of every deleted path, which the reclaim keeps for 24 h, so this works after the journal segments are retired. A path that exists again, or whose ancestor is a file or a link, is left alone; cancellation ends the run with `cancelled`, what is restored stays. */
export async function restoreDeletedV1(storeRoot:string,worktree:string,request:RestoreRequestV1,options:Readonly<{signal?:AbortSignal;progress?:UndoProgressV1;nowMs?:number}>={}):Promise<UndoReportV1>{
 const {signal,progress}=options,counts={scanned:0,candidates:0,present:0,blocked:0,unknown:0,missingBlob:0,mismatch:0,restored:0,links:0};
 const report=(cancelled:boolean):UndoReportV1=>({version:1,dryRun:request.dryRun,cancelled,...counts});
 try{
  const batches=await listDeleteBatchesV1(storeRoot,(options.nowMs??Date.now())-DELETE_TRASH_RETENTION_MILLISECONDS_V1),wanted=new Map<string,Entry>(),target=request.target?.replace(/\/+$/u,"");
  for(const batch of request.batch===undefined?batches:batches.filter(row=>row.id===request.batch)){
   signal?.throwIfAborted();
   const read=await readDeleteBatchV1(storeRoot,batch.origin,batch.id);
   if(read===undefined)continue;
   for(const row of read.rows){
    counts.scanned++;
    if(target!==undefined&&target!==""&&row.path!==target&&!row.path.startsWith(`${target}/`))continue;
    if(!wanted.has(row.path))wanted.set(row.path,{base:row.base,link:row.kind==="link",executable:row.executable===true,...row.target===undefined?{}:{target:row.target}});
   }
   progress?.("scan",batches.indexOf(batch)+1,batches.length);
  }
  counts.candidates=wanted.size;
  await restoreEntries(storeRoot,worktree,[...wanted].sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:0),request.dryRun,counts,signal,progress);
  return report(false);
 }catch(error){
  if(signal?.aborted)return report(true);
  throw error;
 }
}
