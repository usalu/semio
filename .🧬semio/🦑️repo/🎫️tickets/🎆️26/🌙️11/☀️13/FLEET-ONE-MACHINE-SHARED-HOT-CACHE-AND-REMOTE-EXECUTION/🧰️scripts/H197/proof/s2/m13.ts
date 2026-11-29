import{mkdirSync,readFileSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import schema from"./m16.json"with{type:"json"};

const P=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;
/** 🕰️ The authored bound of the wait for a quiet partition.
 * @see ./🧬️schema/🔣️.json */
export const HOST_BUDGET_QUIET_POLICY_V1=P;
export type QuietHolderV1=Readonly<{kind:"process"|"lease"|"command";name:string;pid?:number}>;
export type QuietRecordV1=Readonly<{image:string;state:"waiting"|"timed-out";sinceMs:number;atMs:number;deadlineMs:number;polls:number;holders:readonly QuietHolderV1[]}>;
export type QuietAttemptV1=Readonly<{status:"held"|"retired"|"refused"|"not-due";holders?:readonly QuietHolderV1[]}>;
export type QuietOutcomeV1=Readonly<{kind:"retired"|"timed-out"|"cancelled"|"refused"|"not-due";polls:number;waitedMs:number;holders:readonly QuietHolderV1[]}>;
export type QuietWaitV1=Readonly<{image:string;directory:string;attempt:()=>Promise<QuietAttemptV1>;now:()=>number;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal;maximumWaitMs?:number;pollMs?:number;announce?:(kind:"waiting"|"retired"|"timedOut"|"cancelled",parameters:Readonly<Record<string,string|number>>)=>void;progress?:(waitedMs:number,maximumMs:number)=>void}>;

const fileOf=(directory:string):string=>join(directory,P.file);
/** 📖️ The announced waits of a directory (the images directory beside the plan); a missing, damaged or foreign file holds none. */
export function readQuietRetiresV1(directory:string):readonly QuietRecordV1[]{
 try{const file=JSON.parse(readFileSync(fileOf(directory),"utf8")) as{version?:number;waits?:Record<string,QuietRecordV1>};return file.version===1&&file.waits!==undefined?Object.values(file.waits).filter(row=>typeof row?.image==="string"&&Number.isSafeInteger(row.sinceMs)&&Array.isArray(row.holders)):[];}catch{return[];}
}
function write(directory:string,image:string,record:QuietRecordV1|undefined):void{
 try{
  const waits={...Object.fromEntries(readQuietRetiresV1(directory).map(row=>[row.image,row]))};if(record===undefined)delete waits[image];else waits[image]=record;
  if(Object.keys(waits).length===0){rmSync(fileOf(directory),{force:true});return;}
  mkdirSync(directory,{recursive:true});const temporary=fileOf(directory)+"."+process.pid+".tmp";writeFileSync(temporary,JSON.stringify({version:1,waits}));renameSync(temporary,fileOf(directory));
 }catch{}
}
/** 👥️ The holders as one line for people, at most `holdersShown` names. */
export function quietHoldersTextV1(holders:readonly QuietHolderV1[],language:"en"|"de"):string{
 if(holders.length===0)return texts.nobody[language];
 const shown=holders.slice(0,P.holdersShown).map(row=>row.name+(row.pid===undefined?"":" ("+row.pid+")"));
 return shown.join(", ")+(holders.length>shown.length?", +"+(holders.length-shown.length):"");
}
/** 🕰️ Waits, within a bound, for a moment in which nothing holds the partition of an oversized image so that its final retirement can run: asks `attempt` at once and then every poll interval until it retires, is refused or is not due, announces the wait in the record `repo doctor` reads (removed again when the wait ends, kept as `timed-out` with the last holders when the bound passes), reports progress and ends at once when the signal aborts. Pure but for the injected clock, sleep and the record file.
 * @see ./🧬️schema/🔣️.json */
export async function waitForQuietRetireV1(input:QuietWaitV1):Promise<QuietOutcomeV1>{
 const maximum=input.maximumWaitMs??P.maximumWaitMilliseconds,poll=input.pollMs??P.pollMilliseconds,since=input.now();let polls=0,holders:readonly QuietHolderV1[]=[];
 const say=(kind:"waiting"|"retired"|"timedOut"|"cancelled",waited:number)=>input.announce?.(kind,{image:input.image,minutes:Math.max(1,Math.round(waited/60000)),seconds:Math.round(waited/1000),holders:quietHoldersTextV1(holders,"en"),holdersDe:quietHoldersTextV1(holders,"de")});
 for(;;){
  if(input.signal?.aborted){write(input.directory,input.image,undefined);say("cancelled",input.now()-since);return{kind:"cancelled",polls,waitedMs:input.now()-since,holders};}
  const attempt=await input.attempt();polls++;holders=attempt.holders??[];const waited=input.now()-since;
  if(attempt.status!=="held"){write(input.directory,input.image,undefined);if(attempt.status==="retired"&&polls>1)say("retired",waited);return{kind:attempt.status,polls,waitedMs:waited,holders:[]};}
  const record=(state:"waiting"|"timed-out"):QuietRecordV1=>({image:input.image,state,sinceMs:since,atMs:input.now(),deadlineMs:since+maximum,polls,holders:holders.slice(0,50)});
  if(waited>=maximum){write(input.directory,input.image,record("timed-out"));say("timedOut",waited);return{kind:"timed-out",polls,waitedMs:waited,holders};}
  write(input.directory,input.image,record("waiting"));if(polls===1)say("waiting",waited);input.progress?.(waited,maximum);
  try{await input.sleep(Math.min(poll,maximum-waited),input.signal);}catch{}
 }
}
/** 📣️ The line of an announcement in one language (`holdersDe` carries the German holder text). */
export function quietLineV1(kind:"waiting"|"retired"|"timedOut"|"cancelled",parameters:Readonly<Record<string,string|number>>,language:"en"|"de"):string{
 return texts[kind][language].replace(/\{(\w+)\}/g,(_,name:string)=>String(language==="de"&&name==="holders"?parameters.holdersDe??parameters.holders:parameters[name]));
}
/** 🩺️ The announced waits that are current for the doctor: a record not touched for the stale bound belongs to a process that is gone and is ignored. */
export function currentQuietRetiresV1(directory:string,nowMs:number):readonly QuietRecordV1[]{return readQuietRetiresV1(directory).filter(row=>nowMs-row.atMs<P.staleAfterMilliseconds);}
