import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import type {RemoteExecutionDigestV1} from "../../🟦️.ts";

/** 📓️ One unfinished operation of the scheduler as its journal keeps it: what is needed to know it again after a restart (identity, action, platform, requester, bounds) and, while it executes, for how long it has run and the machine that runs it (the machine registers again with the task it kept running and the operation is bound to it). */
export type SchedulerJournalRowV1=Readonly<{id:string;instance:string;action:RemoteExecutionDigestV1;platform:readonly Readonly<{name:string;value:string}>[];timeoutSeconds:number;stage:"QUEUED"|"EXECUTING";attempt:number;failures:number;offload:boolean;doNotCache?:true;requester?:string;submittedBy?:string;peakMegabytes?:number;runningMilliseconds?:number;worker?:Readonly<{name:string;origin:string}>}>;

/** 📓️ The journal file: its rows and the wall time it was written. */
export type SchedulerJournalV1=Readonly<{version:1;savedAtMs:number;writer?:number;operations:readonly SchedulerJournalRowV1[]}>;

/** 💾️ Writes the journal atomically (temporary name, then rename), so a process that dies in the middle leaves the earlier journal whole. Never throws: a journal that cannot be written costs only the restore. */
export function writeSchedulerJournalV1(path:string,operations:readonly SchedulerJournalRowV1[],nowMs:number=Date.now(),writer:number=process.pid):void{
 const temporary=`${path}.${process.pid}.tmp`;
 try{mkdirSync(dirname(path),{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,savedAtMs:nowMs,writer,operations} satisfies SchedulerJournalV1));renameSync(temporary,path);}
 catch{try{rmSync(temporary,{force:true});}catch{}}
}

/** 📖️ Reads the journal of the process that was replaced: its rows when the file is whole and no older than `maximumAgeMilliseconds`, else none (a journal of an earlier life describes work nobody waits for any more). */
export function readSchedulerJournalV1(path:string,nowMs:number,maximumAgeMilliseconds:number):readonly SchedulerJournalRowV1[]{
 try{
  const row=JSON.parse(readFileSync(path,"utf8")) as Partial<SchedulerJournalV1>;
  if(row.version!==1||!Array.isArray(row.operations)||typeof row.savedAtMs!=="number"||nowMs-row.savedAtMs>maximumAgeMilliseconds)return [];
  return row.operations.filter(operation=>typeof operation?.id==="string"&&typeof operation.action?.hash==="string"&&(operation.stage==="QUEUED"||operation.stage==="EXECUTING"));
 }catch{return [];}
}

/** 🤝️ Whether a successor of a hand-over owns the journal now: it was written by another living process after this one started, so this one (still serving until the successor's listener takes over) must not overwrite what its successor keeps. A journal of a dead writer, or of before this process started, is no claim. */
export function schedulerJournalSupersededV1(path:string,self:Readonly<{pid:number;startedMs:number}>,alive:(pid:number)=>boolean=pid=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}}):boolean{
 try{
  const row=JSON.parse(readFileSync(path,"utf8")) as Partial<SchedulerJournalV1>;
  return typeof row.writer==="number"&&row.writer!==self.pid&&typeof row.savedAtMs==="number"&&row.savedAtMs>self.startedMs&&alive(row.writer);
 }catch{return false;}
}

/** 🤝️ Where the process that is being replaced leaves its final operation table for its successor: next to the journal, named by the writer. */
export const schedulerHandoffPathV1=(journalPath:string,pid:number):string=>journalPath.replace(/\.json$/u,"")+`.handoff.${pid}.json`;

/** 📤️ Leaves the final operation table of a process that was handed over (`writer` is its pid): written atomically like the journal, whole or not there at all. Never throws. */
export function writeSchedulerHandoffV1(path:string,operations:readonly SchedulerJournalRowV1[],nowMs:number,writer:number):void{writeSchedulerJournalV1(path,operations,nowMs,writer);}

/** 📥️ The rows of the final table of the replaced process: the rows, then the file is removed so that nobody takes it twice; none when the file is missing, damaged or older than `maximumAgeMilliseconds`. */
export function takeSchedulerHandoffV1(path:string,nowMs:number,maximumAgeMilliseconds:number):readonly SchedulerJournalRowV1[]|undefined{
 try{readFileSync(path);}catch{return undefined;}
 const rows=readSchedulerJournalV1(path,nowMs,maximumAgeMilliseconds);
 try{rmSync(path,{force:true});}catch{}
 return rows;
}

/** 🤝️ The pid that wrote the journal (the process this one replaces), `undefined` when there is no journal or no writer in it. */
export function readSchedulerJournalWriterV1(path:string):number|undefined{
 try{const row=JSON.parse(readFileSync(path,"utf8")) as Partial<SchedulerJournalV1>;return typeof row.writer==="number"?row.writer:undefined;}catch{return undefined;}
}
