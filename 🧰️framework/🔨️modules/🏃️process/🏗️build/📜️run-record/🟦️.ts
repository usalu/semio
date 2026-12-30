import { refuseProcessV1 } from "../../📖️texts/🟦️.ts";
import{appendFileSync,closeSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,realpathSync,renameSync,statSync,unlinkSync,utimesSync,writeFileSync}from"node:fs";
import{uptime}from"node:os";
import{randomBytes}from"node:crypto";
import{createRequire}from"node:module";
import{basename,dirname,isAbsolute,join,relative,sep}from"node:path";
import{PROCESS_IDENTITY_POLICY_V1,readProcessStartV1,type ProcessStartReadV1}from"../../🔖️identity/🟦️.ts";
import{processPidLivenessV1}from"../../🔖️identity/🫀️pid-existence/🟦️.ts";
import{bindCatalogV1,handleTextV1}from"../🗣️language/📖️catalog/🟦️.ts";
import{machinePathV1}from"../🏠️machine-state/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import { forgetProcessWriterCaptureV1, processWriterCaptureV1 } from "./🧵️tee/🟦️.ts";
import{withWindowsPrivateDirectoryV1,type WindowsPrivateDirectoryV1}from"../../../📁️filesystem/🔐️private-directory/🪟️windows/🟦️.ts";

/** 📜️ The policy of the central run records: where they live below the machine state, the file names and the pattern of a run id.
 * @see ./🧬️schema/🔣️.json */
export const RUN_RECORD_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual catalog of the lines `repo` prints about a run. */
export const RUN_RECORD_TEXTS_V1=bindCatalogV1("run-record",schema.definitions.Messages.const);
export type RunStateV1="running"|"finished"|"failed"|"cancelled"|"abandoned";
export type RunAbandonReasonV1="owner-gone"|"pid-reused"|"boot-changed";
export type RunFirstFailureV1=Readonly<{kind:string;task?:string;line:string}>;
export type RunStreamCaptureV1 = Readonly<
  { route: "unknown"; completeness: "unknown" } |
  { route: "inherited"; completeness: "partial"; reason: "inherited" } |
  { route: "process-writer"; completeness: "partial"; reason: "child-bypass" } |
  { route: "supervisor-pipe"; completeness: "pending" | "complete" } |
  { route: "supervisor-pipe"; completeness: "partial"; reason: "limit" | "write-error" | "relay-error" } |
  { route: "supervisor-pipe"; completeness: "unknown"; reason: "drain-boundary" | "wait-error" | "abandoned" | "unsettled" }
>;
export type RunCaptureV1 = Readonly<{ stdout: RunStreamCaptureV1; stderr: RunStreamCaptureV1 }>;
export type RunRecordV1=Readonly<{version:1;id:string;command:string;pid:number;startedAtMs:number;state:RunStateV1;attemptOf?:Readonly<{runId:string;ordinal:number}>;ticket?:string;agent?:string;finishedAtMs?:number;exitCode?:number;durationMs?:number;signal?:number;result?:readonly string[];reason?:RunAbandonReasonV1;firstFailure?:RunFirstFailureV1;capture?:RunCaptureV1}>;
/** 🔎️ The declared first-failure patterns of every kind of output (cargo, tsc, bun test, panic).
 * @see ./🧬️schema/🔣️.json */
export const RUN_FAILURE_POLICY_V1=schema.definitions.Failure.const;
type ObservedRunV1=Pick<RunRecordV1,"state"|"pid"|"exitCode">&Partial<Pick<RunRecordV1,"startedAtMs">>;
export type RunEntryV1=Readonly<{name:string;newestMs:number;directory:boolean;record:ObservedRunV1|null;bytes?:number}>;
export type RunBoundV1=Readonly<{maximumAgeMilliseconds:number;failedMaximumAgeMilliseconds:number;keepNewest:number;directoryPattern:string;maximumBytes?:number}>;
export type RunLanguageV1="en"|"de"|"both";
const idPattern=new RegExp(RUN_RECORD_POLICY_V1.idPattern,"u");

/** 🆔️ The run id: the start time to the millisecond (so ids sort by start), the pid of the starter and six random characters, e.g. `20261130T013045123Z-4242-k3j9x1`. Pure. */
export function runIdV1(atMs:number,pid:number,random:string):string{
 const stamp=new Date(atMs).toISOString().replace(/[-:.]/gu,"");
 const id=`${stamp}-${pid}-${random}`;
 if(!idPattern.test(id))throw refuseProcessV1("invalid","build.a-run-id-of-the-declared-shape",{id:String(id)});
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
 if(entersSource(fallback))throw refuseProcessV1("failed","build.run-record-storage-intersects-a-sealed-checkout");
 return fallback;
}
/** 🗂️ The folder of one run. */
export const runDirectoryV1=(root:string,id:string):string=>{if(!idPattern.test(id))throw refuseProcessV1("invalid","build.a-run-id-of-the-declared-shape",{id:String(id)});return join(runsDirectoryV1(root),id);};

/** 🗣️ The bilingual line `repo` prints for a run: its id and where its output and log are. */
export function runReferenceTextV1(key:"run.started"|"run.finished",values:Readonly<{id:string;path:string;code?:number}>,language:RunLanguageV1="both"):string{
 const one=(lang:"en"|"de")=>handleTextV1(RUN_RECORD_TEXTS_V1,key,lang,key==="run.finished"?{id:values.id,path:values.path,code:values.code??0}:{id:values.id,path:values.path});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

const writeRecord=(directory:string,record:RunRecordV1,owned?:WindowsPrivateDirectoryV1):void=>{
 const policy=RUN_RECORD_POLICY_V1,name=policy.recordFile+"."+process.pid+".tmp",file=join(directory,policy.recordFile),temporary=join(directory,name);
 const contents=JSON.stringify(record)+"\n";
 if(owned)owned.file(name,Buffer.from(contents));
 const descriptor=owned?undefined:openSync(temporary,"wx",policy.privateStorage.fileMode);
 try{
  if(descriptor!==undefined){try{writeFileSync(descriptor,contents);}finally{closeSync(descriptor);}}
  renameSync(temporary,file);
 }catch(error){try{unlinkSync(temporary);}catch{}throw error;}
};

function appendOutput(directory:string,contents:string,owned?:WindowsPrivateDirectoryV1):void{
 const policy=RUN_RECORD_POLICY_V1;
 try{
  if(owned)owned.file(policy.outputFile,Buffer.from(contents),true);
  else appendFileSync(join(directory,policy.outputFile),contents,{mode:policy.privateStorage.fileMode});
 }catch{}
}

function withExistingRunDirectory<T>(directory:string,body:(owned?:WindowsPrivateDirectoryV1)=>T):T|undefined{
 if(process.platform!=="win32")return body();
 try{return withWindowsPrivateDirectoryV1(directory,false,owned=>{
  owned.verifyFile(RUN_RECORD_POLICY_V1.recordFile);
  return body(owned);
 });}catch(error){
  if(["EACCES","ENOENT"].includes((error as NodeJS.ErrnoException).code??""))return undefined;
  throw error;
 }
}

const activeRunFolderV1=(runs:string)=>join(runs,RUN_RECORD_POLICY_V1.activeDirectory);

function trackRunV1(directory:string,pid:number,startedAtMs:number):void{
 const policy=RUN_RECORD_POLICY_V1,folder=activeRunFolderV1(dirname(directory)),id=basename(directory);
 const bytes=new TextEncoder().encode(JSON.stringify({version:policy.version,pid,startedAtMs})+"\n");
 if(process.platform==="win32"){
  try{withWindowsPrivateDirectoryV1(folder,true,owned=>owned.file(id,bytes));}
  catch(error){
   if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
   withWindowsPrivateDirectoryV1(folder,false,owned=>owned.file(id,bytes));
  }
 }else{
  mkdirSync(folder,{recursive:true,mode:policy.privateStorage.directoryMode});
  if(!lstatSync(folder).isDirectory())throw Error("Physical active run directory required");
  writeFileSync(join(folder,id),bytes,{flag:"wx",mode:policy.privateStorage.fileMode});
 }
}

function forgetRunV1(directory:string):void{
 const folder=activeRunFolderV1(dirname(directory)),id=basename(directory);
 try{
  if(process.platform==="win32")withWindowsPrivateDirectoryV1(folder,false,owned=>{
   owned.verifyFile(id);
   unlinkSync(join(folder,id));
  });
  else if(lstatSync(folder).isDirectory())unlinkSync(join(folder,id));
 }catch{}
}

function retireUnpublishedRunV1(directory:string,birth:(pid:number)=>ProcessStartReadV1,bootAtMs:number):void{
 const policy=RUN_RECORD_POLICY_V1;
 try{lstatSync(join(directory,policy.recordFile));return;}
 catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")return;}
 const folder=activeRunFolderV1(dirname(directory)),id=basename(directory),path=join(folder,id);
 const observe=()=>{
  if(!lstatSync(path).isFile())return;
  const file=openSync(path,"r");
  try{
   const limit=policy.maximumActiveClaimBytes;
   const facts=fstatSync(file);
   if(!facts.isFile()||facts.size>limit)return;
   const bytes=Buffer.alloc(limit+1);
   let count=0;
   while(count<bytes.length){
    const read=readSync(file,bytes,count,bytes.length-count,count);
    if(read===0)break;
    count+=read;
   }
   if(count>limit)return;
   const claim=JSON.parse(bytes.toString("utf8",0,count));
   if(claim===null||typeof claim!=="object"||Object.keys(claim).length!==3||claim.version!==policy.version||
    !Number.isSafeInteger(claim.startedAtMs)||claim.startedAtMs<0)return;
   if(runAbandonReasonV1({state:"running",pid:claim.pid,startedAtMs:claim.startedAtMs},birth,bootAtMs))unlinkSync(path);
  }finally{closeSync(file);}
 };
 try{
  if(process.platform==="win32")withWindowsPrivateDirectoryV1(folder,false,owned=>{owned.verifyFile(id);observe();});
  else if(lstatSync(folder).isDirectory())observe();
 }catch{}
}

/** 📖️ The record of a run folder, `null` when it is missing or not a record of this version. */
export function readRunRecordV1(directory:string):RunRecordV1|null{
 try{const value=JSON.parse(readFileSync(join(directory,RUN_RECORD_POLICY_V1.recordFile),"utf8")) as RunRecordV1;return value.version===1&&typeof value.id==="string"&&(RUN_RECORD_POLICY_V1.states as readonly string[]).includes(value.state)?value:null;}catch{return null;}
}

/** ▶️ Opens the record of a run: creates its folder under the central runs folder, writes the record as running and, when a ticket folder is named, one reference line (run id and path, nothing else) below its `🗑️generated` folder. Answers the id, the folder, the output file the caller writes to and the bilingual line to print.
 * @see ./🧪️tests/🟦️.ts */
export function startRunV1(root:string,input:Readonly<{command:string;pid?:number;now?:()=>number;random?:()=>string;ticketFolder?:string;agent?:string}>):Readonly<{id:string;directory:string;outputPath:string;reference:string}>{
 const now=input.now??Date.now,pid=input.pid??process.pid,startedAtMs=now(),id=runIdV1(startedAtMs,pid,(input.random??runRandomV1)()),directory=runDirectoryV1(root,id),outputPath=join(directory,RUN_RECORD_POLICY_V1.outputFile);
 const policy=RUN_RECORD_POLICY_V1;
 const prepare=(owned?:WindowsPrivateDirectoryV1)=>{
  if(owned)owned.file(policy.outputFile,new Uint8Array());
  else{
   mkdirSync(directory,{mode:policy.privateStorage.directoryMode});
   writeFileSync(outputPath,"",{flag:"ax",mode:policy.privateStorage.fileMode});
  }
  trackRunV1(directory,pid,startedAtMs);
  try{
   writeRecord(directory,{version:1,id,command:input.command.slice(0,policy.maximumCommandCharacters),pid,startedAtMs,state:"running",...input.ticketFolder===undefined?{}:{ticket:input.ticketFolder},...input.agent===undefined?{}:{agent:input.agent}},owned);
  }catch(error){forgetRunV1(directory);throw error;}
 };
 mkdirSync(dirname(directory),{recursive:true});
 if(process.platform==="win32")withWindowsPrivateDirectoryV1(directory,true,prepare);
 else prepare();
 if(input.ticketFolder!==undefined){
  const folder=join(input.ticketFolder,RUN_RECORD_POLICY_V1.ticketDirectory);
  mkdirSync(folder,{recursive:true});
  appendFileSync(join(folder,RUN_RECORD_POLICY_V1.ticketReferenceFile),JSON.stringify({id,path:directory,at:new Date(startedAtMs).toISOString()})+"\n");
 }
 return Object.freeze({id,directory,outputPath,reference:runReferenceTextV1("run.started",{id,path:directory})});
}

type PatternV1=Readonly<{starts?:string;contains?:readonly string[];excludes?:readonly string[];regex?:string}>;
const matchesV1=(line:string,pattern:PatternV1):boolean=>{
 if(pattern.starts!==undefined&&!line.startsWith(pattern.starts))return false;
 let at=0;
 for(const fragment of pattern.contains??[]){const found=line.indexOf(fragment,at);if(found<0)return false;at=found+fragment.length;}
 return !(pattern.excludes??[]).some(fragment=>line.includes(fragment))&&(pattern.regex===undefined||new RegExp(pattern.regex,"u").test(line));
};
const cutV1=(text:string,characters:number):string=>{
 let end=0;
 for(const character of text){
  if(characters--<=0)break;
  end+=character.length;
 }
 return text.slice(0,end);
};
const captureV1=(line:string,task:Readonly<{after:string;until?:string}>):string|undefined=>{
 const found=line.indexOf(task.after);if(found<0)return undefined;
 let rest=line.slice(found+task.after.length);
 if(task.until!==undefined){const end=rest.indexOf(task.until);if(end>=0)rest=rest.slice(0,end);}
 rest=rest.trim();return rest===""?undefined:rest;
};

/** 🔎️ The first failure of the lines of a run: the earliest line any declared pattern matches (cut to the declared characters, a panic carries the message of its next line), the kind of its pattern and the first failing task found by the declared task patterns (on the line itself, after it or before it), `undefined` when no line matches. Pure.
 * @see ./🧬️schema/🔣️.json */
export function firstFailureV1(lines:readonly string[]):RunFirstFailureV1|undefined{
 return scanFailureV1(lines);
}

function scanFailureV1(lines:Iterable<string>):RunFirstFailureV1|undefined{
 const policy=RUN_FAILURE_POLICY_V1;
 const tasks=policy.tasks.map(rule=>({rule,name:undefined as string|undefined}));
 let applicable:typeof tasks=[],kind:string|undefined,summary="",follow=false;
 for(const line of lines){
  const first=kind===undefined;
  if(first){
   for(const task of tasks){
    if(task.rule.scope==="before"&&matchesV1(line,task.rule))task.name=captureV1(line,task.rule)??task.name;
   }
   const pattern=policy.patterns.find(row=>matchesV1(line,row as PatternV1));
   if(pattern===undefined)continue;
   kind=pattern.kind;
   applicable=tasks.filter(({rule})=>(rule.kinds as readonly string[]).includes(pattern.kind));
   follow=(pattern as {followLine?:boolean}).followLine===true;
   summary=cutV1(line.trim(),policy.lineCharacters);
  }else if(follow){
   const room=policy.lineCharacters-Array.from(summary).length;
   if(room>0)summary+=" "+cutV1(line.trim(),room-1);
   follow=false;
  }
  for(const task of applicable){
   const {rule}=task;
   if(task.name===undefined&&(rule.scope==="after"||first&&rule.scope==="same")&&matchesV1(line,rule)){
    task.name=captureV1(line,rule);
   }
  }
  const decisive=applicable.find(({name,rule})=>name!==undefined||rule.scope==="after");
  if(!follow&&(decisive===undefined||decisive.name!==undefined))break;
 }
 if(kind===undefined)return undefined;
 const task=applicable.find(({name})=>name!==undefined)?.name;
 return Object.freeze({kind,line:summary,...task===undefined?{}:{task}});
}

/** 🗣️ The bilingual line naming the first failure of a run: its kind, its task and its first error line; `undefined` without a failure. */
export function firstFailureTextV1(failure:RunFirstFailureV1|undefined,language:RunLanguageV1="both"):string|undefined{
 if(failure===undefined)return undefined;
 const kinds=RUN_FAILURE_POLICY_V1.kinds as Readonly<Record<string,{en:string;de:string}>>;
 const one=(lang:"en"|"de")=>handleTextV1(RUN_RECORD_TEXTS_V1,failure.task===undefined?"run.first-failure-untasked":"run.first-failure",lang,{kind:kinds[failure.kind]?.[lang]??failure.kind,line:failure.line,...failure.task===undefined?{}:{task:failure.task}});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

const tailLinesV1=(file:string,bytes:number):string[]=>{
 let handle:number|undefined;
 try{
  handle=openSync(file,"r");
  const size=fstatSync(handle).size,length=Math.min(size,bytes),buffer=Buffer.alloc(length);
  readSync(handle,buffer,0,length,size-length);
  const lines=buffer.toString("utf8").split("\n");
  if(size>length)lines.shift();
  return lines;
 }catch{return [];}finally{if(handle!==undefined)closeSync(handle);}
};

/** 🧾️ The result lines of a run: the last non-empty lines of its output, each cut to the declared characters. */
export function runResultLinesV1(outputPath:string):readonly string[]{
 const policy=RUN_RECORD_POLICY_V1;
 return tailLinesV1(outputPath,policy.tailReadBytes).map(line=>line.trimEnd()).filter(line=>line!=="").slice(-policy.resultLines).map(line=>cutV1(line,policy.resultLineCharacters));
}

function* failureLinesV1(file:string):Generator<string>{
 const handle=openSync(file,"r"),policy=RUN_RECORD_POLICY_V1;
 try{
  const buffer=Buffer.allocUnsafe(policy.failureReadChunkBytes),prefix=Buffer.allocUnsafe(policy.failureLineMaximumBytes);
  const taskRule=(RUN_FAILURE_POLICY_V1.tasks as readonly Readonly<{kinds:readonly string[];scope:string;starts?:string;after:string}>[]).find(rule=>rule.kinds.includes("bun-test")&&rule.scope==="after"&&rule.starts===rule.after);
  const taskPrefix=Buffer.from(taskRule?.starts??"","utf8"),space=(byte:number)=>byte===32||byte===9||byte===11||byte===12||byte===13;
  let remaining=policy.failureScanBytes,used=0,skipTaskPadding=false;
  while(remaining>0){
   const read=readSync(handle,buffer,0,Math.min(remaining,buffer.length),null);
   if(read===0)break;
   remaining-=read;
   const chunk=buffer.subarray(0,read);
   let from=0;
   while(from<read){
    const newline=chunk.indexOf(10,from),end=newline===-1?read:newline;
    let at=from;
    while(at<end){
     if(skipTaskPadding){while(at<end&&space(chunk[at]!))at++;if(at===end)break;skipTaskPadding=false;}
     const copied=chunk.copy(prefix,used,at,Math.min(end,at+prefix.length-used));
     used+=copied;at+=copied;
     if(at===end)break;
     if(taskPrefix.length>0&&used===prefix.length&&prefix.subarray(0,taskPrefix.length).equals(taskPrefix)&&prefix.subarray(taskPrefix.length,used).every(space)){
      used=taskPrefix.length;skipTaskPadding=true;continue;
     }
     break;
    }
    if(newline===-1)break;
    yield prefix.toString("utf8",0,used);
    used=0;skipTaskPadding=false;
    from=end+1;
   }
  }
  yield prefix.toString("utf8",0,used);
 }finally{closeSync(handle);}
}

/** 🔎️ The first failure in the output file of a run, scanned from its start up to the declared bytes. */
export function runFirstFailureV1(outputPath:string):RunFirstFailureV1|undefined{
 try{return scanFailureV1(failureLinesV1(outputPath));}catch{return undefined;}
}

/** 🧯️ The bilingual diagnosis of a run the host warden killed: the exit codes of a kill by signal (137 for SIGKILL, 143 for SIGTERM), the cancel records the warden wrote, before it signalled, for a process below the run's own pid since the run started, rendered as the English and the German text of the warden (its name, the kind, pid, owner and megabytes of every victim and the reason). `undefined` for any other exit code, for a kill nobody announced and when the warden is unavailable. The warden is loaded on demand, never at startup.
 * @see ../🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts */
export function runKillDiagnosisV1(record:Pick<RunRecordV1,"pid"|"startedAtMs">,exitCode:number,nowMs:number,wardenDirectory?:string):string|undefined{
 if(exitCode!==137&&exitCode!==143)return undefined;
 try{
  const loop=createRequire(import.meta.url)("../🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts") as typeof import("../🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),cancels=loop.readHostWardenCancelsBelowV1(record.pid,record.startedAtMs,wardenDirectory,nowMs);
  return cancels.length===0?undefined:new loop.HostWardenCancelledErrorV1(cancels).message;
 }catch{return undefined;}
}

/** ⏹️ Closes the record of a run folder with its exit code, its duration, the signal that ended it (`signal`, else the shell convention of an exit code of 129 to 159), the result lines of its output and, for a failure, the first failing task with its first error line. A folder without a record is ignored, a record that is no longer running is never rewritten. Answers the bilingual line to print, followed by the first failure and, for a run the host warden killed (exit 137 or 143), by the bilingual diagnosis of {@link runKillDiagnosisV1}, which the run output carries as well.
 * @see ./🧪️tests/🟦️.ts */
type RunFinishInputV1=Readonly<{exitCode:number;signal?:number;now?:()=>number;wardenDirectory?:string}>;
export function finishRunDirectoryV1(directory:string,input:RunFinishInputV1):string|undefined{
 return withExistingRunDirectory(directory,owned=>finishRunInDirectory(directory,input,owned));
}

function finishPendingCapture(capture: RunCaptureV1 | undefined, reason: "abandoned" | "unsettled"): RunCaptureV1 | undefined {
  if (!capture?.stdout || !capture.stderr) return capture;
  const finish = (stream: RunStreamCaptureV1): RunStreamCaptureV1 =>
    stream.completeness === "pending" ? { route: "supervisor-pipe", completeness: "unknown", reason } : stream;
  return { stdout: finish(capture.stdout), stderr: finish(capture.stderr) };
}

function finishRunInDirectory(directory:string,input:RunFinishInputV1,owned?:WindowsPrivateDirectoryV1):string|undefined{
 const record=readRunRecordV1(directory);
 if(record===null||record.state!=="running")return undefined;
 const finishedAtMs=(input.now??Date.now)(),diagnosis=runKillDiagnosisV1(record,input.exitCode,finishedAtMs,input.wardenDirectory),output=join(directory,RUN_RECORD_POLICY_V1.outputFile);
 const signal=input.signal??(input.exitCode>128&&input.exitCode<160?input.exitCode-128:undefined),failure=input.exitCode===0?undefined:runFirstFailureV1(output),result=runResultLinesV1(output);
 const writers = processWriterCaptureV1(directory, record.id, record.pid);
 const capture = finishPendingCapture(record.capture, "unsettled") ?? writers;
 writeRecord(directory,{...record,...capture===undefined?{}:{capture},state:input.exitCode===0?"finished":"failed",finishedAtMs,durationMs:Math.max(0,finishedAtMs-record.startedAtMs),exitCode:input.exitCode,...signal===undefined?{}:{signal},result,...failure===undefined?{}:{firstFailure:failure}},owned);
 forgetRunV1(directory);
 if (writers) forgetProcessWriterCaptureV1(directory);
 const line=runReferenceTextV1("run.finished",{id:record.id,path:directory,code:input.exitCode}),failureLine=firstFailureTextV1(failure),extra=[failureLine,diagnosis].filter((row):row is string=>row!==undefined);
 if(extra.length===0)return line;
 appendOutput(directory,"\n"+line+"\n"+extra.join("\n")+"\n",owned);
 return line+"\n"+extra.join("\n");
}

/** ⏹️ Closes the record of a run by its id. */
export const finishRunV1=(root:string,id:string,input:Readonly<{exitCode:number;signal?:number;now?:()=>number;wardenDirectory?:string}>):string|undefined=>finishRunDirectoryV1(runDirectoryV1(root,id),input);

/** ⏹️ Closes the run the launcher opened for this very process (its pid is the pid of the record, so a child process that inherits the variables never closes the run of its parent); answers the line to print, `undefined` when there is nothing to close. */
export function finishRunFromEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,exitCode:number,pid:number=process.pid,signal?:number):string|undefined{
 const directory=environment[RUN_RECORD_POLICY_V1.environmentDirectory];
 if(directory===undefined||directory==="")return undefined;
 const record=readRunRecordV1(directory);
 return record===null||record.pid!==pid||record.state!=="running"?undefined:finishRunDirectoryV1(directory,{exitCode,...signal===undefined?{}:{signal}});
}

/** 🛑️ Closes the run of this process when a signal ends it: on SIGTERM, SIGHUP and SIGINT (when no other listener takes the signal) the record is finalized with exit code 128 plus the signal number and the signal, then the signal is raised again with its default action, so the exit status stays that of the signal. Answers the function that removes the listeners.
 * @see ./🧪️tests/🟦️.ts */
export function finishRunOnSignalsV1(environment:Readonly<Record<string,string|undefined>>,pid:number=process.pid):()=>void{
 const stops:(()=>void)[]=[];
 for(const [name,number] of [["SIGTERM",15],["SIGHUP",1],["SIGINT",2]] as const){
  const finish=()=>{process.off(name,finish);if(process.listenerCount(name)>0)return;try{finishRunFromEnvironmentV1(environment,128+number,pid,number);}catch{}process.kill(process.pid,name);};
  process.on(name,finish);stops.push(()=>process.off(name,finish));
 }
 return()=>{for(const stop of stops)stop();};
}

/** 🔍️ Projects the terminal facts a machine can prove without changing the recorded events. A pid whose birth overlaps or precedes the run is insufficient to prove that it still owns the original run. */
export function projectRunOutcomeV1(record:ObservedRunV1,birth:(pid:number)=>ProcessStartReadV1=readProcessStartV1,bootAtMs=0):"finished"|"lost"|"unverified"{
 if(record.state!=="running")return "finished";
 if(!Number.isSafeInteger(record.pid)||record.pid<1)return "unverified";
 const limit=(record.startedAtMs??Infinity)+PROCESS_IDENTITY_POLICY_V1.toleranceMilliseconds;
 if(bootAtMs>limit)return "lost";
 const seen=birth(record.pid);
 return seen==="gone"||typeof seen==="number"&&seen>limit?"lost":"unverified";
}

/** ⚖️ Which run folders go, pure: it protects unresolved runs and applies the longer failed age to lost runs and missing records; a folder named in `referenced` (a run an open ticket still points at) never goes; then, when the bound has `maximumBytes`, the folders beyond the newest `keepNewest` that the age left go until the rest fits the byte budget, clean runs first and the oldest first.
 * @see ./🧪️tests/🟦️.ts */
export function selectRunRecordsV1(entries:readonly RunEntryV1[],now:number,bound:RunBoundV1,birth:(pid:number)=>ProcessStartReadV1,bootAtMs=0,referenced:ReadonlySet<string>=new Set()):readonly string[]{
 const pattern=new RegExp(bound.directoryPattern,"u");
 const idle=entries.filter(entry=>entry.directory&&pattern.test(entry.name)&&(entry.record===null||projectRunOutcomeV1(entry.record,birth,bootAtMs)!=="unverified"));
 const newest=[...idle].sort((first,second)=>second.newestMs-first.newestMs||(first.name<second.name?-1:1));
 const cleanOf=(entry:RunEntryV1)=>entry.record?.state==="finished"&&entry.record.exitCode===0;
 const aged=new Set(newest.filter((entry,index)=>index>=bound.keepNewest&&!referenced.has(entry.name)&&now-entry.newestMs>(cleanOf(entry)?bound.maximumAgeMilliseconds:bound.failedMaximumAgeMilliseconds)).map(entry=>entry.name));
 const gone=new Set(aged);
 if(bound.maximumBytes!==undefined){
  let total=newest.reduce((sum,entry)=>sum+(aged.has(entry.name)?0:entry.bytes??0),0);
  const beyond=newest.filter((entry,index)=>index>=bound.keepNewest&&!aged.has(entry.name)&&!referenced.has(entry.name)).reverse();
  for(const entry of [...beyond.filter(cleanOf),...beyond.filter(entry=>!cleanOf(entry))]){
   if(total<=bound.maximumBytes)break;
   gone.add(entry.name);total-=entry.bytes??0;
  }
 }
 return [...gone].sort();
}

/** 🔗️ The run ids a ticket's reference file (`run-references.jsonl`, one JSON object per line with the run `id`) names; a line that is not such an object is skipped.
 * @see ./🧪️tests/🟦️.ts */
export function runReferencedIdsV1(text:string):readonly string[]{
 const ids:string[]=[];
 for(const line of text.split("\n")){try{const row=JSON.parse(line) as {id?:unknown};if(typeof row?.id==="string")ids.push(row.id);}catch{}}
 return ids;
}

/** 🪦️ Why a running record has no owner any more, pure: its pid is gone, its pid was born after the run started (the pid was reused by another process) or the machine booted after the run started; `undefined` for a record that is not running and for an owner that lives or cannot be told (an unreadable process table never abandons). The process start time, not the pid alone, names the owner.
 * @see ./🧪️tests/🟦️.ts */
export function runAbandonReasonV1(record:ObservedRunV1,birth:(pid:number)=>ProcessStartReadV1=readProcessStartV1,bootAtMs=0):RunAbandonReasonV1|undefined{
 if(record.state!=="running"||!Number.isSafeInteger(record.pid)||record.pid<1)return undefined;
 const limit=(record.startedAtMs??Infinity)+PROCESS_IDENTITY_POLICY_V1.toleranceMilliseconds;
 if(bootAtMs>limit)return "boot-changed";
 const seen=birth(record.pid);
 return seen==="gone"?"owner-gone":typeof seen==="number"&&seen>limit?"pid-reused":undefined;
}

/** 🗣️ The bilingual line `repo` prints for an abandoned run. */
export function runAbandonedTextV1(record:Pick<RunRecordV1,"id"|"pid"|"startedAtMs"|"finishedAtMs"|"reason">,path:string,language:RunLanguageV1="both"):string{
 const one=(lang:"en"|"de")=>handleTextV1(RUN_RECORD_TEXTS_V1,"run.abandoned",lang,{id:record.id,pid:String(record.pid),reason:handleTextV1(RUN_RECORD_TEXTS_V1,`run.abandoned.${record.reason??"owner-gone"}` as "run.abandoned.owner-gone",lang,{}),seconds:String(Math.round(((record.finishedAtMs??record.startedAtMs)-record.startedAtMs)/1000)),path});
 return language==="both"?one("en")+" / "+one("de"):one(language);
}

/** 🪦️ Finalizes the record of a run whose owner is gone as `abandoned`: its duration up to now, the reason, the last lines of its output as `result` and the first failure found in it; the record of a run that is not running, or whose owner lives, is left as it is. Answers the finalized record, `undefined` when nothing changed. A line saying so is appended to the run output.
 * @see ./🧪️tests/🟦️.ts */
type RunAbandonInputV1=Readonly<{now?:()=>number;birth?:(pid:number)=>ProcessStartReadV1;bootAtMs?:number}>;
export function abandonRunDirectoryV1(directory:string,input:RunAbandonInputV1={}):RunRecordV1|undefined{
 return withExistingRunDirectory(directory,owned=>abandonRunInDirectory(directory,input,owned));
}

function abandonRunInDirectory(directory:string,input:RunAbandonInputV1,owned?:WindowsPrivateDirectoryV1):RunRecordV1|undefined{
 const record=readRunRecordV1(directory);
 if(record===null||record.id!==basename(directory))return undefined;
 if(record.state!=="running"){forgetRunV1(directory);return undefined;}
 const reason=runAbandonReasonV1(record,input.birth,input.bootAtMs);
 if(reason===undefined)return undefined;
 const finishedAtMs=(input.now??Date.now)(),output=join(directory,RUN_RECORD_POLICY_V1.outputFile),failure=runFirstFailureV1(output);
 const capture = finishPendingCapture(record.capture, "abandoned");
 const settled:RunRecordV1={...record,...capture===undefined?{}:{capture},state:"abandoned",finishedAtMs,durationMs:Math.max(0,finishedAtMs-record.startedAtMs),reason,result:runResultLinesV1(output),...failure===undefined?{}:{firstFailure:failure}};
 writeRecord(directory,settled,owned);
 forgetRunV1(directory);
 appendOutput(directory,"\n"+runAbandonedTextV1(settled,directory)+"\n",owned);
 return settled;
}

/** 👁️ The process table as the reaper reads it: a pid the kernel does not know is gone without any process spawn (a dead pid would otherwise cost one `ps` each), a live pid is judged by its start time. */
export const runOwnerBirthV1=(pid:number):ProcessStartReadV1=>processPidLivenessV1(pid)==="absent"?"gone":readProcessStartV1(pid);

/** 🧹️ Recovers tracked active records in newest-first order, or audits the full ledger when forced. A recent completed sweep skips automatic recovery.
 * @see ./🧪️tests/🟦️.ts */
export function reapAbandonedRunsV1(root:string,input:Readonly<{now?:()=>number;birth?:(pid:number)=>ProcessStartReadV1;bootAtMs?:number;force?:boolean;directory?:string}>={}):readonly RunRecordV1[]{
 const policy=RUN_RECORD_POLICY_V1,runs=input.directory??runsDirectoryV1(root),now=input.now??Date.now,birth=input.birth??runOwnerBirthV1,marker=join(runs,policy.reapMarkerFile);
 if(input.force!==true){try{if(now()-statSync(marker).mtimeMs<policy.reapIntervalMilliseconds)return [];}catch{}}
 const force=input.force===true;
 let names:string[];
 try{
  names=readdirSync(force?runs:activeRunFolderV1(runs),{withFileTypes:true})
   .filter(entry=>(force?entry.isDirectory():entry.isFile())&&idPattern.test(entry.name)).map(entry=>entry.name).sort().reverse();
 }catch{return [];}
 const bootAtMs=input.bootAtMs??Math.round(now()-uptime()*1000),abandoned:RunRecordV1[]=[];
 for(const name of names){
  const folder=join(runs,name),settled=abandonRunDirectoryV1(folder,{now,birth,bootAtMs});
  if(settled!==undefined)abandoned.push(settled);
  else retireUnpublishedRunV1(folder,birth,bootAtMs);
 }
 try{writeFileSync(marker,"");utimesSync(marker,new Date(now()),new Date(now()));}catch{}
 return abandoned;
}

/** 📋️ The records of the central runs folder, newest first, after the abandoned ones were finalized: what `repo runs` and the status listings show, so a dead run never reads `running`. */
export function listRunsV1(root:string,input:Readonly<{now?:()=>number;birth?:(pid:number)=>ProcessStartReadV1;bootAtMs?:number;limit?:number;directory?:string}>={}):readonly RunRecordV1[]{
 const runs=input.directory??runsDirectoryV1(root);
 reapAbandonedRunsV1(root,{...input,force:true,directory:runs});
 let names:string[];
 try{names=readdirSync(runs).filter(name=>idPattern.test(name)).sort().reverse();}catch{return [];}
 const rows:RunRecordV1[]=[];
 for(const name of names.slice(0,input.limit??names.length)){const record=readRunRecordV1(join(runs,name));if(record!==null)rows.push(record);}
 return rows;
}
