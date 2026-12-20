import{appendFileSync,existsSync,lstatSync,mkdirSync,readFileSync}from"node:fs";
import{join}from"node:path";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

/** 🧮️ The dependency-free core of `repo serve` (policy, line classification, journal, fold, liveness): it imports only node built-ins, so the detached supervisor starts under bun and under node alike.
 * @see ../🧬️schema/🔣️.json
 */

/** 🛰️ The subcommands, options, phases, deadlines and patterns of `repo serve`.
 * @see ../🧬️schema/🔣️.json */
export const SERVE_POLICY_V1=schema.definitions.Policy.const;
export type ServeLanguageV1="en"|"de";
export type ServePhaseV1="starting"|"building"|"ready"|"failed"|"stopped";
export type ServeFailureV1=typeof SERVE_POLICY_V1.failureReasons[number];
export type ServeEventV1=Readonly<{kind:"started"|"spawned"|"output"|"ready"|"failure-line"|"failed"|"stop-requested"|"exited";atMs:number;name?:string;argv?:readonly string[];supervisorPid?:number;childPid?:number;logFile?:string;url?:string|null;line?:string;reason?:ServeFailureV1;code?:number|null;signal?:string|null}>;
/** 📋️ The one machine-readable record every reader derives from the journal: phase, ready address, first failure and the liveness of the supervisor.
 * @see ./🧬️schema/🔣️.json */
export type ServeRecordV1=Readonly<{version:1;name:string;phase:ServePhaseV1;argv:readonly string[];startedAtMs:number;supervisorPid:number|null;childPid:number|null;logFile:string|null;url:string|null;firstFailure:string|null;failure:ServeFailureV1|null;heartbeatAtMs:number|null;readyAtMs:number|null;endedAtMs:number|null;exitCode:number|null;stopRequested:boolean;logBytes?:number}>;
export type ServeFactsV1=Readonly<{nowMs:number;heartbeatAtMs:number|null;supervisorAlive:boolean}>;

const ANSI=/\u001b\[[0-9;?]*[ -/]*[@-~]|\u001b\][^\u0007]*\u0007/gu,READY=new RegExp(SERVE_POLICY_V1.readyAddress,"u"),FAILURES=SERVE_POLICY_V1.failureLines.map(text=>new RegExp(text,"iu")),NAME=new RegExp(SERVE_POLICY_V1.namePattern,"u");

/** 🧼️ A log line without terminal colour and cursor codes, cut to the line limit. */
export const serveCleanLineV1=(raw:string):string=>raw.replace(ANSI,"").replace(/\r/gu,"").trim().slice(0,SERVE_POLICY_V1.maximumLineCharacters);

/** 🔍️ What one output line says: the local address it prints (or the match of the caller's ready pattern) and whether it reads like a failure. */
export function serveClassifyLineV1(raw:string,readyPattern?:RegExp):Readonly<{line:string;url:string|null;ready:boolean;failure:boolean}>{
 const line=serveCleanLineV1(raw),address=READY.exec(line)?.[0]??null,custom=readyPattern!==undefined&&readyPattern.test(line);
 return{line,url:address,ready:address!==null||custom,failure:FAILURES.some(pattern=>pattern.test(line))};
}

/** 🏷️ A valid serve id: the given name, else the target as a slug (every other character becomes `-`); `undefined` when the name is not allowed. */
export function serveNameV1(target:string,name?:string):string|undefined{
 if(name!==undefined)return NAME.test(name)?name:undefined;
 const slug=target.toLowerCase().replace(/[^a-z0-9._-]+/gu,"-").replace(/^[^a-z0-9]+/u,"").replace(/-+$/u,"").slice(0,64);
 return NAME.test(slug)?slug:undefined;
}

/** ✍️ Appends one event as one line; a line shorter than the pipe buffer is appended atomically, so the supervisor and a stopping reader never tear each other. */
export function appendServeEventV1(directory:string,event:ServeEventV1):void{
 mkdirSync(directory,{recursive:true});
 appendFileSync(join(directory,SERVE_POLICY_V1.journalFile),JSON.stringify(event)+"\n");
}

function parseServeJournalV1(text:string,completeOnly:boolean):readonly ServeEventV1[]{
 const lines=text.split("\n"),events:ServeEventV1[]=[];
 if(completeOnly)lines.pop();
 for(const line of lines){
  if(line==="")continue;
  try{
   const event=JSON.parse(line) as ServeEventV1;
   if(typeof event.kind==="string"&&typeof event.atMs==="number"){events.push(event);continue;}
  }catch{}
  if(completeOnly)return[];
 }
 return events;
}

/** 📖️ The events of one serve; a torn or foreign line is skipped, a missing journal is no events. */
export function readServeEventsV1(directory:string):readonly ServeEventV1[]{
 try{return parseServeJournalV1(readFileSync(join(directory,SERVE_POLICY_V1.journalFile),"utf8"),false);}catch{return[];}
}

/** 💓️ The last heartbeat of a serve (ephemeral, local only), `null` before the first. */
export function readServeHeartbeatV1(directory:string):number|null{
 try{const value=Number(readFileSync(join(directory,SERVE_POLICY_V1.heartbeatFile),"utf8").trim());return Number.isFinite(value)&&value>0?value:null;}catch{return null;}
}

const isTerminalServePhase=(phase:ServePhaseV1)=>phase==="failed"||phase==="stopped";

function foldServeJournalV1(events:readonly ServeEventV1[],heartbeatAtMs:number|null):ServeRecordV1|undefined{
 const first=events.find(event=>event.kind==="started");
 if(first===undefined)return undefined;
 let phase:ServePhaseV1="starting",url:string|null=null,firstFailure:string|null=null,failure:ServeFailureV1|null=null,childPid:number|null=null,readyAtMs:number|null=null,endedAtMs:number|null=null,exitCode:number|null=null,stopRequested=false;
 for(const event of events){
  if(event.kind==="spawned")childPid=event.childPid??null;
  else if(event.kind==="output"){if(phase==="starting")phase="building";}
  else if(event.kind==="ready"){if(!isTerminalServePhase(phase)&&phase!=="ready"){phase="ready";url=event.url??null;readyAtMs=event.atMs;}}
  else if(event.kind==="failure-line"){if(firstFailure===null&&event.line)firstFailure=event.line;}
  else if(event.kind==="stop-requested")stopRequested=true;
  else if(event.kind==="failed"){if(!isTerminalServePhase(phase)){phase="failed";failure=event.reason??"exited";endedAtMs=event.atMs;if(firstFailure===null&&event.line)firstFailure=event.line;}}
  else if(event.kind==="exited"){
   if(endedAtMs===null)endedAtMs=event.atMs;
   if(exitCode===null)exitCode=event.code??null;
   if(!isTerminalServePhase(phase)){if(stopRequested)phase="stopped";else{phase="failed";failure="exited";if(firstFailure===null&&event.line)firstFailure=event.line;}}
  }
 }
 return Object.freeze({version:1,name:first.name??"",phase,argv:first.argv??[],startedAtMs:first.atMs,supervisorPid:first.supervisorPid??null,childPid,logFile:first.logFile??null,url,firstFailure,failure,heartbeatAtMs,readyAtMs,endedAtMs,exitCode,stopRequested});
}

const serveHeartbeatFreshV1=(record:ServeRecordV1,nowMs:number):boolean=>nowMs-(record.heartbeatAtMs??record.startedAtMs)<=SERVE_POLICY_V1.staleHeartbeatMilliseconds;

/** 🧮️ Folds the events into the record; the first failure and the first ready address win, a terminal phase never changes, and a phase that is still running is `failed` (`supervisor-lost`) once its supervisor is gone or its heartbeat is stale, `stopped` when a stop was asked.
 * @see ./🧪️tests/🟦️.ts */
export function foldServeEventsV1(events:readonly ServeEventV1[],facts:ServeFactsV1):ServeRecordV1|undefined{
 const record=foldServeJournalV1(events,facts.heartbeatAtMs);
 if(record===undefined||isTerminalServePhase(record.phase)||(facts.supervisorAlive&&serveHeartbeatFreshV1(record,facts.nowMs)))return record;
 return Object.freeze({...record,phase:record.stopRequested?"stopped":"failed",failure:record.stopRequested?record.failure:"supervisor-lost",endedAtMs:facts.nowMs});
}

/** 🫀️ Whether a process exists (`EPERM` means it exists but belongs to someone else). */
export function serveProcessAliveV1(pid:number|null):boolean{
 if(pid===null||!Number.isSafeInteger(pid)||pid<=0)return false;
 try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}
}

const positivePid=(pid:number|undefined):boolean=>Number.isSafeInteger(pid)&&(pid??0)>0;

/** 🧾️ Reads complete journal evidence for a single launch, independently of supervisor liveness. */
export function readServeStopObservationV1(directory:string):Readonly<{record:ServeRecordV1;exited:boolean}>|undefined{
 const path=join(directory,SERVE_POLICY_V1.journalFile);
 let events:readonly ServeEventV1[];
 try{
  const file=lstatSync(path);
  if(!file.isFile()||file.size>SERVE_POLICY_V1.maximumJournalBytes)return undefined;
  events=parseServeJournalV1(readFileSync(path,"utf8"),true);
 }catch{return undefined;}
 const started=events[0];
 if(started?.kind!=="started"||!Number.isSafeInteger(started.atMs)||started.atMs<0||!positivePid(started.supervisorPid)||typeof started.name!=="string"||!NAME.test(started.name)||!Array.isArray(started.argv)||started.argv.length===0||!started.argv.every(word=>typeof word==="string"))return undefined;
 let spawned=false,exited=false;
 for(const event of events.slice(1)){
  if(exited||event.kind==="started"||!Number.isSafeInteger(event.atMs)||event.atMs<started.atMs)return undefined;
  if(event.kind==="spawned"){
   if(spawned||!positivePid(event.childPid))return undefined;
   spawned=true;
  }else if(event.kind==="exited"){
   if((event.code!==null&&!Number.isSafeInteger(event.code))||(event.signal!==undefined&&event.signal!==null&&typeof event.signal!=="string"))return undefined;
   exited=true;
  }
 }
 const record=foldServeJournalV1(events,readServeHeartbeatV1(directory));
 return record===undefined?undefined:{record:serveRecordWithLogBytesV1(directory,record),exited};
}

/** 💓️ Whether the observed launch's supervisor is present and recent enough for cooperative shutdown. */
export function serveSupervisorResponsiveV1(record:ServeRecordV1,nowMs:number,alive:(pid:number|null)=>boolean):boolean{
 return serveHeartbeatFreshV1(record,nowMs)&&alive(record.supervisorPid);
}

function serveRecordWithLogBytesV1(directory:string,record:ServeRecordV1):ServeRecordV1{
 const file=join(directory,SERVE_POLICY_V1.logFile);
 let logBytes=0;
 try{const facts=lstatSync(file);if(facts.isFile())logBytes=facts.size;}catch{}
 return Object.freeze({...record,logFile:record.logFile===null?null:file,logBytes});
}

/** 📋️ The record of one serve from its folder and the live process table, with the size of its log; `undefined` for a serve that never started. */
export function readServeRecordV1(directory:string,nowMs:number,alive:(pid:number|null)=>boolean=serveProcessAliveV1):ServeRecordV1|undefined{
 const events=readServeEventsV1(directory),started=events.find(event=>event.kind==="started");
 if(started===undefined)return undefined;
 const record=foldServeEventsV1(events,{nowMs,heartbeatAtMs:readServeHeartbeatV1(directory),supervisorAlive:alive(started.supervisorPid??null)});
 return record===undefined?undefined:serveRecordWithLogBytesV1(directory,record);
}

/** 🗒️ Whether a serve has a folder at all (a start that died before its first event leaves only the folder). */
export const serveExistsV1=(directory:string):boolean=>existsSync(directory);

