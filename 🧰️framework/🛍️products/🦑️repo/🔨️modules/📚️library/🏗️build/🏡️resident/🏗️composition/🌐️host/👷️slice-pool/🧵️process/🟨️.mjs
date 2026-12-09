/** 🧵 A slice load runs in its own process, never in a thread of the service: a thread that is busy in synchronous work cannot be stopped from outside (`Worker.terminate` waits for it to yield, and the process cannot even exit meanwhile), a process can. The process leads its own process group, so one signal from the service's main thread reaches it and everything it started; the kill does not depend on the victim's cooperation (SIGINT, then SIGKILL after the grace period; `taskkill /T` on Windows).
 * @see ../🟨️.mjs */
import {fork} from "node:child_process";
import {appendFileSync,mkdirSync,readdirSync,rmSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {EventEmitter} from "node:events";
import {boundedLinesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import nativeGraph from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧬️schema/graph-plan.json" with {type:"json"};

import {writeFileSync} from "node:fs";
import {SLICE_WORKER_ROLE_V1} from "../🪆️captured/🟨️.mjs";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {createScratchDirectoryV1,removeScratchDirectoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import {processPidExistsV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟨️.mjs";
import {HOST_POLICY_V1} from "../../../../📨️protocol/🎚️policy/🟨️.mjs";
import {SLICE_GRACE_MILLISECONDS_V1,signalProcessTreeV1} from "../🧹️reap/🟨️.mjs";
import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";

export const SLICE_REQUEST_VARIABLE_V1="SEMIO_SLICE_REQUEST";
export const SLICE_SPOOL_VARIABLE_V1="SEMIO_SLICE_SPOOL";

/** 🪵 The durable log of one slice worker: its error stream (the governor lines, the heap summaries) appended to `<machine state>/f/slice-log/<start>-<pid>.log`, the newest `SLICE_LOG_KEEP_V1` kept, because the host service's own stream ends in a log under the temporary directory that its cleaner removes; nothing when the machine state directory is unknown.
 * @param {Readonly<Record<string,string|undefined>>} environment */
export function createSliceLogV1(environment,pid,now=()=>Date.now()){
 const state=environment.SEMIO_MACHINE_STATE_DIRECTORY;if(typeof state!=="string"||state==="")return undefined;
 const directory=join(state,"f","slice-log");
 try{mkdirSync(directory,{recursive:true});const names=readdirSync(directory).sort();for(const name of names.slice(0,Math.max(0,names.length-SLICE_LOG_KEEP_V1+1)))rmSync(join(directory,name),{force:true});}catch{return undefined;}
 const file=join(directory,String(now()).padStart(15,"0")+"-"+pid+".log");
 try{appendFileSync(file,"");}catch{return undefined;}
 return chunk=>{try{appendFileSync(file,chunk);}catch{}};
}
const SLICE_LOG_KEEP_V1=16;

/** 🧾 How much of a worker's last words the pool keeps, and how long it waits for them after the exit (a farm child that inherited the pipe may hold it open). */
const STDERR_TAIL_CHARACTERS_V1=4096,STDERR_DRAIN_MILLISECONDS_V1=500,CAUSE_CHARACTERS_V1=300,MODULE_CAUSE_CHARACTERS_V1=2048;

/** 🧾 The runtime prints its version line after every crash report; it says nothing about the cause, and neither do the stack frames before it. */
const RUNTIME_FOOTER_V1=/^Bun v\d[^\s]*(?:\s.*)?$/u,STACK_FRAME_V1=/^at\s/u;

/** 🗣 The line of a worker's last words that says why it ended: the last line that names an error, else the last line, without colour codes and at most 300 characters (2048 for a missing module: its importer is the path the pool waits for and must not be cut); nothing when the worker said nothing. */
export function workerCauseV1(text){
 const lines=String(text??"").replace(/\u001b\[[0-9;]*m/gu,"").split("\n").map(line=>line.trim()).filter(line=>line!==""&&!RUNTIME_FOOTER_V1.test(line));
 const named=[...lines].reverse().find(line=>/error|cannot find|not found|failed|unexpected|fehler|panic|crash|segmentation|out of memory|abort/iu.test(line));
 const line=named??[...lines].reverse().find(line=>!STACK_FRAME_V1.test(line))??lines.at(-1)??"";
 return line.slice(0,/Cannot find module/u.test(line)?MODULE_CAUSE_CHARACTERS_V1:CAUSE_CHARACTERS_V1);
}

/** 📦 Why the result travels as a file: measured on generated graphs, JSON over the IPC pipe cost 0.9 s for 50 MB, 4 s for 200 MB and 43 s (2 GB peak in both processes) for 600 MB; stringifying into a file in the child and parsing it in the service cost 0.9 s, 2.9 s and 9.5 s.
 * 🚀 Starts the load script at `url` as a process with the request in its environment and an IPC channel; answers a `Worker`-shaped handle (`on("message"|"error"|"exit")`, `pid`, `terminate()`). */
export function createProcessWorkerV1(url,data,env,{spawn=fork,graceMilliseconds=SLICE_GRACE_MILLISECONDS_V1,platform=process.platform,exitDrainBoundMilliseconds=HOST_POLICY_V1.sliceWatchdog.exitDrainBoundMilliseconds,captured=undefined}={}){
 const root=typeof data?.root==="string"&&data.root!==""?data.root:undefined,spool=createScratchDirectoryV1("slice",root===undefined?{}:{root});
 let child;
 const launch=captured===undefined?undefined:capturedSliceLaunchV1(captured);
 try{child=spawn(launch===undefined?(url instanceof URL?fileURLToPath(url):String(url)):launch.module,launch===undefined?[]:launch.arguments,{execPath:launch===undefined?process.execPath:launch.command,...root===undefined?{}:{cwd:root},env:{...env,...launch===undefined?{}:launch.environment,[SLICE_REQUEST_VARIABLE_V1]:JSON.stringify(data),[SLICE_SPOOL_VARIABLE_V1]:spool},detached:platform!=="win32",windowsHide:true,stdio:["ignore","ignore","pipe","ipc"]});}catch(error){removeScratchDirectoryV1(spool);throw error;}
 return observeSliceProcessV1(child,spool,{graceMilliseconds,platform,exitDrainBoundMilliseconds,log:createSliceLogV1({...process.env,...env},child.pid)});
}

/** 🪆️ The private files of the snapshots slice workers start from, one per implementation of this process, removed when the process ends: every worker opens its own descriptor on the same file, so none shares an offset and none needs this process scheduled to read it. */
const snapshotFilesV1=new Map();
function capturedSnapshotFileV1(captured){
 const known=snapshotFilesV1.get(captured.implementation);if(known!==undefined)return known;
 const directory=createScratchDirectoryV1("slice-image"),file=join(directory,"snapshot.json");
 try{writeFileSync(file,captured.text(),{flag:"wx",mode:0o600});}catch(error){removeScratchDirectoryV1(directory);throw error;}
 if(snapshotFilesV1.size===0)process.once("exit",()=>{for(const row of snapshotFilesV1.values())try{rmSync(row.directory,{recursive:true,force:true});}catch{}});
 const row={directory,file};snapshotFilesV1.set(captured.implementation,row);return row;
}
/** 🪆️ How one slice worker starts from the snapshot its parent runs from: the captured loader with the digest of that snapshot and the worker role, the private snapshot file the loader reads, and the variables every captured process gets; so every import and data read of the worker answers from the generation of the parent, never from the live tree. */
export function capturedSliceLaunchV1(captured){
 const [module,...rest]=captured.arguments;
 return Object.freeze({command:captured.command,module,arguments:Object.freeze([...rest,SLICE_WORKER_ROLE_V1]),environment:Object.freeze({...captured.environment,SEMIO_GRAPH_WORKER_SNAPSHOT:capturedSnapshotFileV1(captured).file})});
}

/** 📡️ Adapts both the direct IPC child and the native owner's stream to the slice pool's process contract. */
export function observeSliceProcessV1(child,spool,{terminate,graceMilliseconds=SLICE_GRACE_MILLISECONDS_V1,platform=process.platform,
 exitDrainBoundMilliseconds=HOST_POLICY_V1.sliceWatchdog.exitDrainBoundMilliseconds,log=undefined}={}){
 const pending=new Set();
 let tail="";
 child.stderr?.on("data",chunk=>{try{process.stderr.write(chunk);}catch{}log?.(chunk);tail=(tail+chunk.toString("utf8")).slice(-STDERR_TAIL_CHARACTERS_V1);});
 let exited=child.exitCode!==null||child.signalCode!==null;
 const gone=new Promise(resolve=>{if(exited)resolve();else child.once("exit",()=>{exited=true;resolve();});});
 const closed=new Promise(resolve=>child.once("close",resolve)),disconnected=new Promise(resolve=>child.once("disconnect",resolve)),drained=Promise.race([closed,disconnected]);
 void gone.then(()=>drained).then(()=>Promise.allSettled([...pending])).then(()=>removeScratchDirectoryV1(spool));
 return{
  pid:child.pid,
  stderrTail:()=>tail,
  /** 🫀️ Whether the process still lives, by the exit state of the handle and by its pid, whether or not its `exit` event was ever heard. */
  alive:()=>!exited&&child.exitCode===null&&child.signalCode===null&&processPidExistsV1(child.pid),
  send:message=>{try{return child.connected&&child.send(message);}catch{return false;}},
  on:(event,listener)=>{
   if(event==="message")child.on("message",message=>{
    if(message?.graphFile===undefined){listener(message);return;}
    const{graphFile,...rest}=message;
    if(graphFile!==join(spool,"graph.json")){listener({type:"error",message:"Slice result path does not belong to its worker"});return;}
    const reading=readFile(graphFile,"utf8").then(text=>JSON.parse(text)).then(graph=>listener({...rest,graph}),error=>listener({type:"error",message:"Slice result unreadable: "+String(error?.message??error)}));
    pending.add(reading);void reading.finally(()=>pending.delete(reading));
   });
   else if(event==="exit")child.on("exit",(code,signal)=>{const stderr=Promise.race([closed,new Promise(done=>setTimeout(done,STDERR_DRAIN_MILLISECONDS_V1).unref?.())]),bound=new Promise(done=>setTimeout(done,exitDrainBoundMilliseconds).unref?.());void Promise.race([Promise.all([drained,stderr]),bound]).then(()=>Promise.allSettled([...pending])).then(()=>listener(code,signal));});
   else child.on(event==="error"?event:"never",listener);
  },
  /** 🛑 SIGINT to the group, SIGKILL after the grace period whether or not the process answered; resolves when the process is gone. */
  terminate(){
   if(terminate!==undefined)return terminate();
   if(exited)return gone;
   signalProcessTreeV1(child.pid,"SIGINT",platform);
   const hard=setTimeout(()=>signalProcessTreeV1(child.pid,"SIGKILL",platform),graceMilliseconds);hard.unref?.();
   return gone.then(()=>{clearTimeout(hard);signalProcessTreeV1(child.pid,"SIGKILL",platform);});
  },
 };
}

const native=process.env.SEMIO_SLICE_NATIVE_CHANNEL==="1",nativeControl=new EventEmitter();
const channel=()=>native?nativeControl:process;
const emit=message=>{if(native)process.stdout.write(JSON.stringify(message)+"\n");else process.send?.(message);};
const protocol=nativeGraph.definitions.Protocol.const;
if(native){
 void (async()=>{
  for await(const text of boundedLinesV1(process.stdin,{maximumLineBytes:protocol.controlMaximumFrameBytes,maximumLines:Number.MAX_SAFE_INTEGER})){
   const message=JSON.parse(text);
   if(message?.type!=="settle"&&message?.type!=="slice-report")throw refuseBuildV1("invalid","resident.invalid-graph-worker-control");
   nativeControl.emit("message",message);
  }
 })().catch(()=>undefined).finally(()=>nativeControl.emit("disconnect"));
 process.stdin.unref?.();
}

/** 📥️ Receives the resident supervisor's existing worker control on the current transport. */
export const onSliceWorkerMessageV1=listener=>channel().on("message",listener);

/** 📥 For the load script: the request the service passed (`workerData`) and the channel back (`parentPort`). */
export const workerData=JSON.parse(process.env[SLICE_REQUEST_VARIABLE_V1]??"{}");
export const parentPort={postMessage:message=>{
 const spool=process.env[SLICE_SPOOL_VARIABLE_V1];
 if(message?.type==="done"&&message.graph!==undefined&&spool){const{graph,...rest}=message,file=join(spool,"graph.json");writeFileSync(file,JSON.stringify(graph));emit({...rest,graphFile:file});return;}
 emit(message);
}};

/** 🪢 For the load script: ends the worker and everything it started (its process group on POSIX, its process tree on Windows) the moment the channel to its pool closes. The worker leads its own process group, so a signal to its service never reaches it, and a service that is killed (SIGKILL, out of memory, a crash past its exit hook) runs no sweep: without this a load nobody waits for kept its gigabytes until it finished. Returns the function that unties it.
 * @see ../../../../🧪️tests/🪦️slice-orphan/🟦️.ts */
export function endWithPoolV1({channel:transport=channel(),end=()=>signalProcessTreeV1(process.pid,"SIGKILL")}={}){
 transport.once("disconnect",end);
 return()=>transport.off("disconnect",end);
}

const DATA_STRINGS_V1=Object.freeze(["code","root","entry","source","sha256","vanishedPath"]),DATA_FLAGS_V1=Object.freeze(["replicaUnsettled","unresolvedImport"]);

/** 🏷️ What the load script sends when it fails: message and stack as before, plus the data that names a refused place (`code`, `errno`, `root`, `entry`; the refusal of a `RepoError` keeps its own fields) that an error loses when it crosses the process boundary as text alone. */
export function errorMessageV1(error){
 const data={};
 for(const name of DATA_STRINGS_V1)if(typeof error?.[name]==="string")data[name]=error[name];
 for(const name of DATA_FLAGS_V1)if(error?.[name]===true)data[name]=true;
 if(Array.isArray(error?.watched))data.watched=error.watched.filter(path=>typeof path==="string").slice(0,16);
 if(Number.isInteger(error?.errno))data.errno=error.errno;
 const refusal=error?.name==="RepoError"&&typeof error.code==="string"&&typeof error.key==="string"?{refusal:{code:error.code,key:error.key,values:{...error.values}}}:{};
 return{message:String(error?.message??error),stack:String(error?.stack??""),...Object.keys(data).length?{data}:{},...refusal};
}

/** 🏷️ The error the service rejects with for a message of `errorMessageV1`: text and stack of the child, the data that names the refused place, and (for a `RepoError`) its refusal. */
export function errorOfMessageV1(message){
 return Object.assign(new Error(message.message),{stack:message.stack},message.data??{},message.refusal===undefined?{}:{name:"RepoError",...message.refusal});
}
