import {processPidExistsV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"
import{OWNER_WAVE_ENVIRONMENT_V1}from"../../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/📣️publisher/🥇️priority/🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{execFile,spawn}from"node:child_process";
import{createHash}from"node:crypto";
import{closeSync,fstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,readSync,readdirSync,renameSync,rmSync,statSync,utimesSync,writeFileSync}from"node:fs";
import{availableParallelism,tmpdir}from"node:os";
import{join}from"node:path";
import{wantedTextV1,readReadRecordV1,readReadWatchCheckpointV1,type ReadCapacityPauseV1,type ReadRecordV1,type ReadWatchCheckpointV1,type ReadWatchObservationV1}from"../../../../🪪️graph-state/🙋️wanted/🟦️.ts";
import{createGraphReadWatchV1,graphReadEndTextV1,graphReadStopRowV1,wantedServerPolicyV1,type WantedInferV1,type WantedServerPolicyV1}from"../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import{GRAPH_WAVE_POLICY_V1,renderGraphWaveTextV1}from"../../../../🕸️graph/📈️wave-row/🟨️.mjs";
import type{GraphWaveRowV1}from"../../../../🕸️graph/📈️wave-row/🟨️.mjs";
import{readMemoryActionV1,type ReadMemorySampleV1}from"../🔬️stall/🌳️tree/🟦️.ts";
import{ownerCostContextV1,recordOwnerCostFileV1,waveEvidenceV1}from"../../../../🪪️graph-state/🙋️wanted/💰️cost/🟦️.ts";
import{clearWidthV1,writeWidthV1}from"../../../../🕸️graph/🕰️generations/🧭️steering/🟨️.mjs";
import{classifyReadFailureV1,readSizingPolicyV1}from"../../../../🪪️graph-state/🙋️wanted/⏱️backoff/🟦️.ts";
import{refreshRanMillisecondsV1,type RefreshYieldReasonV1}from"../../../../🪪️graph-state/🙋️wanted/🚦️yield/🟦️.ts";
import capacitySchema from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with{type:"json"};
import{GRAPH_READ_BOUND_POLICY_V1,createGraphReadBoundV1,type GraphReadBoundPolicyV1}from"./📏️bound/🟦️.ts";

/** 📁️ Local files of one graph read beneath the graph server directory. The runner owns its record and log. The observer refreshes the heartbeat and checkpoints its progress on detach. */
export const GRAPH_READ_FILES_V1=Object.freeze({record:"read-record.json",log:"read.log",watch:"read-watch",stop:"read-stop.json",checkpoint:"read-checkpoint.json",refusal:"read-refusal.json"});

/** 🔭️ Everything a graph read of the server needs (`memoryMegabytes`: the size of the capacity request, measured from the peak of the read before, so the gate admits or queues the read at what it really needs; `cancels`: the warden cancels of the process tree of a read, which tell a memory kill from another failure): the command, the directory of the tree, the environment of the read, why it runs, the cancellation of the server (which only lets go of the read, see {@link followGraphReadV1}), the language, where the read keeps its files and the hooks of the server. */
export type GraphReadCapacityWaitV1=Readonly<{id:string;scope:string;arrivedAtMs:number;reservedMegabytes:number;bookedAtMs?:number}>;
export type GraphReadCancelV1=Readonly<{megabytes:number;atMs:number}>;
export type GraphReadInputV1=Readonly<{memoryMegabytes?:number;cancels?:(pids:readonly number[],sinceMs:number)=>Promise<readonly GraphReadCancelV1[]>;command:string;cwd:string;environment:Readonly<Record<string,string|undefined>>;reason:"request"|"refresh";signal:AbortSignal|undefined;language:"en"|"de";directory?:string;steerDirectory?:string;costPath?:string;costCeilingMegabytes?:number;policy?:WantedServerPolicyV1;now?:()=>number;say?:(line:string)=>void;onWave?:(row:GraphWaveRowV1)=>void;diagnose?:(input:Readonly<{pid:number;silentMilliseconds:number;lastOutput:string}>)=>Promise<readonly string[]>;reachMegabytes?:()=>Promise<number|undefined>|number|undefined;yields?:(ranMilliseconds:number)=>Promise<RefreshYieldReasonV1|undefined>;capacityWait?:(record:ReadRecordV1,signal:AbortSignal,prior?:ReadCapacityPauseV1)=>Promise<GraphReadCapacityWaitV1|undefined>;measure?:(pid:number)=>Promise<ReadMemorySampleV1|undefined>;shed?:(pids:readonly number[])=>void;senderPid?:number;cores?:number;boundPolicy?:GraphReadBoundPolicyV1}>;

/** 🧭️ Keeps native process and ledger inspection out of the graph observer's event loop. */
export function graphReadCapacityProbeV1(environment:GraphReadInputV1["environment"]):NonNullable<GraphReadInputV1["capacityWait"]>{
 const script=join(import.meta.dir,"⏳️wait","📜️script.ts");
 return (record,signal,prior)=>new Promise(resolve=>{
  if(record.read===null||signal.aborted)return resolve(undefined);
  execFile(process.execPath,[script,String(record.read),String(record.runner),String(record.startedMs),...(prior===undefined?[]:[prior.id,prior.scope,String(prior.arrivedAtMs)])],{signal,env:{...environment,TZ:"UTC",LC_ALL:"C"},windowsHide:true,maxBuffer:2048,timeout:7500,killSignal:"SIGKILL"},(error,output)=>{
   if(error||signal.aborted)return resolve(undefined);
   try{const value=JSON.parse(output) as GraphReadCapacityWaitV1;resolve(value);}catch{resolve(undefined);}
  });
 });
}

const lives=(pid:number):boolean=>processPidExistsV1(pid);
const filesOf=(directory:string)=>({record:join(directory,GRAPH_READ_FILES_V1.record),log:join(directory,GRAPH_READ_FILES_V1.log),watch:join(directory,GRAPH_READ_FILES_V1.watch),stop:join(directory,GRAPH_READ_FILES_V1.stop),checkpoint:join(directory,GRAPH_READ_FILES_V1.checkpoint),refusal:join(directory,GRAPH_READ_FILES_V1.refusal)});

/** 🗂️ Keeps the log of the read that ended: `read.log` becomes `read.<modification time>.log` and only the newest `keep` of those stay, so a new read never truncates the evidence of the previous one. */
export function rotateGraphReadLogV1(directory:string,keep:number):string|undefined{
 const log=join(directory,GRAPH_READ_FILES_V1.log);let moved:string|undefined;
 try{const at=Math.round(statSync(log).mtimeMs);if(statSync(log).size>0){moved=join(directory,`read.${at}.log`);renameSync(log,moved);}}catch{}
 try{const old=readdirSync(directory).filter(name=>/^read\.\d+\.log$/u.test(name)).sort((a,b)=>Number(b.slice(5,-4))-Number(a.slice(5,-4)));for(const name of old.slice(Math.max(0,keep)))rmSync(join(directory,name),{force:true});}catch{}
 return moved;
}
const recordOf=(directory:string):ReadRecordV1|undefined=>{try{return readReadRecordV1(JSON.parse(readFileSync(filesOf(directory).record,"utf8")));}catch{return undefined;}};
const wait=(milliseconds:number):Promise<void>=>new Promise<void>(done=>{setTimeout(done,milliseconds);});
const INTERRUPTED_STATUS=130,REPLAY_BYTES=4*1048576,MAXIMUM_READ_OFFSET=BigInt(Number.MAX_SAFE_INTEGER);
const matchesRead=(left:ReadRecordV1|ReadWatchCheckpointV1,right:ReadRecordV1)=>left.runner===right.runner&&left.read===right.read&&left.startedMs===right.startedMs;
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const checkpointPrefix=(fd:number,offset:number):Buffer|undefined=>{
 const bytes=Buffer.allocUnsafe(Math.min(offset,4096));
 return readSync(fd,bytes,0,bytes.length,offset-bytes.length)===bytes.length&&(offset===0||bytes.at(-1)===10)?bytes:undefined;
};
const readCheckpoint=(files:ReturnType<typeof filesOf>,record:ReadRecordV1,policy:WantedServerPolicyV1,at:number):Readonly<{row:ReadWatchCheckpointV1;tail:string}>|undefined=>{
 let checkpointFd:number|undefined,logFd:number|undefined;
 try{
  checkpointFd=openSync(files.checkpoint,"r");const file=fstatSync(checkpointFd),config=policy.readProgress;
  if(!file.isFile()||file.size===0||file.size>4096+config.maximumPhases*128+config.maximumOwners*(config.maximumResourceCharacters+64))return;
  const text=Buffer.allocUnsafe(file.size);
  if(readSync(checkpointFd,text,0,text.length,0)!==text.length)return;
  const row=readReadWatchCheckpointV1(JSON.parse(text.toString("utf8")));
  if(row===undefined||!matchesRead(row,record)||!Number.isSafeInteger(row.offset))return;
  const {progressAt,generation,phases,owners}=row.observation;
  const pause=row.capacityPause;
  if(pause!==undefined&&(!Number.isSafeInteger(pause.progressAtMs)||!Number.isSafeInteger(pause.throughMs)||!Number.isSafeInteger(pause.creditedMs)||pause.progressAtMs!==progressAt||pause.throughMs>at||pause.throughMs<progressAt||pause.arrivedAtMs<record.startedMs||pause.arrivedAtMs>pause.throughMs||pause.creditedMs>pause.throughMs-progressAt))return;
  if(!Number.isSafeInteger(progressAt)||progressAt<record.startedMs||progressAt>at||generation!==null&&!Number.isSafeInteger(generation))return;
  if(phases.length>config.maximumPhases+Number(phases.some(phase=>phase.name==="owners:ledger"))||owners.length>config.maximumOwners||new Set(phases.map(phase=>phase.name)).size!==phases.length||new Set(owners.map(owner=>owner.name)).size!==owners.length)return;
  if(phases.some(({done,total})=>!Number.isSafeInteger(total)||done>total)||owners.some(({name,rows})=>name.length>config.maximumResourceCharacters||!Number.isSafeInteger(rows)||encodeURIComponent(decodeURIComponent(name))!==name))return;
  logFd=openSync(files.log,"r");const log=fstatSync(logFd,{bigint:true}),offset=BigInt(row.offset);
  if(!log.isFile()||String(log.dev)!==row.device||String(log.ino)!==row.inode||log.size<offset||log.size>MAXIMUM_READ_OFFSET||log.size-offset>BigInt(REPLAY_BYTES))return;
  const bytes=checkpointPrefix(logFd,row.offset);
  if(bytes!==undefined&&digest(bytes)===row.prefix)return{row,tail:bytes.toString("utf8")};
 }catch{}finally{if(logFd!==undefined)try{closeSync(logFd);}catch{}if(checkpointFd!==undefined)try{closeSync(checkpointFd);}catch{}}
};
type ReadPositionV1=Readonly<{offset:number;device:bigint;inode:bigint}>;
const writeCheckpoint=(files:ReturnType<typeof filesOf>,first:ReadRecordV1,position:ReadPositionV1,observation:ReadWatchObservationV1,capacityPause?:ReadCapacityPauseV1):void=>{
 const temporary=files.checkpoint+"."+process.pid+".tmp";let fd:number|undefined;
 try{
  fd=openSync(files.log,"r");const log=fstatSync(fd,{bigint:true});
  if(log.dev!==position.device||log.ino!==position.inode||log.size<BigInt(position.offset))return;
  const bytes=checkpointPrefix(fd,position.offset);
  if(bytes===undefined)return;
  const row:ReadWatchCheckpointV1={version:1,runner:first.runner,read:first.read,startedMs:first.startedMs,offset:position.offset,device:String(position.device),inode:String(position.inode),prefix:digest(bytes),observation,...capacityPause===undefined?{}:{capacityPause}};
  writeFileSync(temporary,JSON.stringify(row)+"\n");renameSync(temporary,files.checkpoint);
 }catch{try{rmSync(temporary,{force:true});}catch{}}finally{if(fd!==undefined)try{closeSync(fd);}catch{}}
};


/** 👁️ The read of `directory` that a process can attach to: a runner that lives and beat within the last 20 beats, or a read that ended while nobody watched and ended less than `readOrphanMilliseconds` ago (its result is still wanted). Anything else is a leftover and is removed. */
export function liveGraphReadV1(directory:string,policy:WantedServerPolicyV1=wantedServerPolicyV1,now:()=>number=Date.now):ReadRecordV1|undefined{
 const record=recordOf(directory);
 if(record===undefined)return undefined;
 const fresh=record.status===null?lives(record.runner)&&now()-record.beatMs<policy.readBeatMilliseconds*20:record.endedMs!==null&&now()-record.endedMs<policy.readOrphanMilliseconds;
 if(!fresh)rmSync(filesOf(directory).record,{force:true});
 return fresh?record:undefined;
}

/** 🎫️ The command of a read: `repo show projects`, behind `repo capacity run --memory=<sized>` when the size of the request is known, so the capacity gate books, queues or refuses exactly that memory and the read inherits the grant. */
export function graphReadCommandV1(input:Pick<GraphReadInputV1,"command"|"memoryMegabytes"|"language">):readonly string[]{
 return input.memoryMegabytes===undefined?[input.command,"show","projects"]:[input.command,"capacity","run",`--memory=${input.memoryMegabytes}`,`--language=${input.language}`,"--",input.command,"show","projects"];
}

const PEAK_PATTERN=/peak footprint (\d+) MB/gu;
/** 📈️ The largest `peak footprint N MB` figure the read wrote to its log (the lines of the memory governor), in megabytes; 0 when it wrote none. */
export function graphReadLogPeakMegabytesV1(log:string):number{
 let fd:number|undefined,peak=0;
 try{
  fd=openSync(log,"r");const size=fstatSync(fd).size,chunk=Buffer.allocUnsafe(1048576);let carry="";
  for(let offset=0;offset<size;){
   const count=readSync(fd,chunk,0,chunk.length,offset);if(count<=0)break;
   const text=carry+chunk.toString("latin1",0,count);offset+=count;
   for(const found of text.matchAll(PEAK_PATTERN))peak=Math.max(peak,Number(found[1]));
   carry=text.slice(-64);
  }
 }catch{}finally{if(fd!==undefined)try{closeSync(fd);}catch{}}
 return peak;
}

const wardenCancelsV1=async(pids:readonly number[],sinceMs:number):Promise<readonly GraphReadCancelV1[]>=>{
 try{
  const{readHostWardenCancelsSinceV1}=await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");
  return readHostWardenCancelsSinceV1(sinceMs).filter(record=>pids.some(pid=>record.pid===pid||record.ancestors.includes(pid)));
 }catch{return[];}
};

/** 🚫️ The typed refusal the capacity gate wrote for this read (`repo capacity run` writes \`{"kind":"unreachable","requestedMegabytes":N,"grantableMegabytes":M}\` to \`SEMIO_CAPACITY_REFUSAL_FILE\` when no release can ever give the request what it asked for): the megabytes the host can grant, \`undefined\` without a valid refusal. */
export function readGraphReadRefusalV1(file:string):number|undefined{
 try{
  const value=JSON.parse(readFileSync(file,"utf8")) as{kind?:unknown;grantableMegabytes?:unknown};
  return value.kind==="unreachable"&&typeof value.grantableMegabytes==="number"&&Number.isSafeInteger(value.grantableMegabytes)&&value.grantableMegabytes>=0?value.grantableMegabytes:undefined;
 }catch{return undefined;}
}

/** 🧾️ Adds what the server learns from an ended read: its cause (a warden cancel of its process tree is a memory kill whatever the status, else the stop the server ordered, else status 137, else a failure) and the largest footprint it measured (its log, its tree samples, the warden record of its kill), so the next attempt waits by the backoff of that cause and asks the gate for what the read needed. A read that was asked to end (`yielded` = `asked`) did not fail and waits for nothing, unless the warden records that it was the one who asked. */
export async function settleGraphReadV1(input:Pick<GraphReadInputV1,"cancels">,directory:string,first:ReadRecordV1,result:WantedInferV1):Promise<WantedInferV1>{
 if(!result.ok&&(result.detail==="detached"||result.yielded!==undefined&&result.yielded!=="asked"))return result;
 let peak=Math.max(result.peakMegabytes??0,graphReadLogPeakMegabytesV1(filesOf(directory).log)),cause=result.cause;
 if(!result.ok){
  const cancels=await(input.cancels??wardenCancelsV1)([first.runner,...first.read===null?[]:[first.read]],first.startedMs).catch(()=>[]);
  if(result.yielded==="asked"){if(cancels.length===0)return result;const{yielded:_,...stopped}=result;result=stopped;}
  peak=Math.max(peak,...cancels.map(row=>row.megabytes));
  cause??=classifyReadFailureV1({status:result.status,wardenKilled:cancels.length>0});
 }
 const grantable=result.ok?undefined:readGraphReadRefusalV1(filesOf(directory).refusal);
 return{...result,...cause===undefined?{}:{cause},...peak>0?{peakMegabytes:peak}:{},...grantable===undefined?{}:{grantableMegabytes:grantable}};
}

/** ⏳️ The policy one read runs under: a background refresh ends after `refreshMaximumMilliseconds` of the schema policy (`Server` in `../../../../../🪪️graph-state/🙋️wanted/🧬️schema/🔣️.json`), a request after `inferMaximumMilliseconds`; the watch stops it with the verdict `too-long` and the runner ends it by its own hard maximum, so a refresh that no progress line proves stuck is cancelled and reported. */
export function graphReadPolicyV1(policy:WantedServerPolicyV1,reason:"request"|"refresh"):WantedServerPolicyV1{
 return reason==="refresh"?{...policy,inferMaximumMilliseconds:policy.refreshMaximumMilliseconds}:policy;
}

/** 🚀️ Starts the runner of a read in a session of its own and returns its first record (the runner has started the read and knows its pid): the runner and the read outlive this process. */
async function startGraphReadV1(input:GraphReadInputV1,directory:string,declared:WantedServerPolicyV1):Promise<ReadRecordV1>{
 const policy=graphReadPolicyV1(declared,input.reason);
 mkdirSync(directory,{recursive:true});
 const files=filesOf(directory),runner=join(import.meta.dir,"..","🏃️runner","🟦️.ts");
 rmSync(files.record,{force:true});rmSync(files.stop,{force:true});rmSync(files.checkpoint,{force:true});rmSync(files.refusal,{force:true});if(input.steerDirectory!==undefined)clearWidthV1(input.steerDirectory);rotateGraphReadLogV1(directory,policy.readLogsKept);writeFileSync(files.watch,"");
 const environment={...input.environment,...input.reason==="refresh"?{[capacitySchema.definitions.Protocol.const.priorityEnvironment]:"batch"}:{},SEMIO_BUILD_GRAPH_POLICY:"fresh",SEMIO_GRAPH_FLEET_READ:"off",SEMIO_GRAPH_BACKGROUND:"1",[OWNER_WAVE_ENVIRONMENT_V1]:"waited",SEMIO_LEASE_PRIORITY:input.reason==="request"?"interactive":"background",SEMIO_GRAPH_WAVE_ROWS:"1",SEMIO_GRAPH_READ_MAXIMUM_MILLISECONDS:String(policy.inferMaximumMilliseconds+60_000),SEMIO_CAPACITY_REFUSAL_FILE:files.refusal,...input.steerDirectory===undefined?{}:{SEMIO_GRAPH_STEER_DIRECTORY:input.steerDirectory}},env=Object.fromEntries(Object.entries(environment).filter((entry):entry is[string,string]=>entry[1]!==undefined));
 const command=graphReadCommandV1(input),child=spawn(process.execPath,[runner,files.record,files.log,files.watch,String(policy.readOrphanMilliseconds),String(policy.readBeatMilliseconds),input.cwd,input.reason,...command],{cwd:input.cwd,detached:true,stdio:"ignore",windowsHide:true,env});
 let failed:string|undefined;child.on("error",error=>{failed=error.message;});child.on("exit",code=>{if(code!==0&&code!==null)failed=`runner exit ${code}`;});child.unref();
 for(let waited=0;waited<30_000;waited+=25){
  const record=recordOf(directory);
  if(record!==undefined&&record.runner===child.pid&&record.read!==null)return record;
  if(failed!==undefined)throw Error(failed);
  await wait(25);
 }
 throw refuseBuildV1("invalid","remote-execution.the-read-runner-did-not-report-its");
}

/** 🔭️ Follows one read through its record and its log until it ends: every tick it reads the new output of the log (waves are progress, as before), touches the watch file, asks for the stall, the maximum, the memory overrun and the diagnosis, and stops the read through its runner (SIGINT, the runner kills after ten seconds, this process after fifteen) when the watch says so. The cancellation of the server does NOT stop the read: it lets go, the answer is `detached`, and the next process of the server attaches to the same read (`adoptGraphReadV1`); a read that was attached to starts from the output it wrote, without telling the waves again. The answer is the exit status the runner recorded, or `1` when the runner vanished without one. */
function followGraphReadV1(input:GraphReadInputV1,directory:string,first:ReadRecordV1,declared:WantedServerPolicyV1,attached:boolean):Promise<WantedInferV1>{
 const policy=graphReadPolicyV1(declared,input.reason);
 const now=input.now??Date.now,files=filesOf(directory);
 const handoff=attached?readCheckpoint(files,first,policy,now()):undefined;
 let restoring=handoff?.row,offset=restoring?.offset??0,complete=offset,tail=handoff?.tail??"",position:ReadPositionV1|undefined;
 let replaying=attached,ended:"stalled"|"too-long"|"memory-overrun"|"yielded"|undefined,yieldedFor:RefreshYieldReasonV1|undefined,yielding=false,yieldAt=-Infinity,overrun:Readonly<{footprintMegabytes:number;grantMegabytes:number;availableMegabytes:number}>|undefined,shedAt:number|undefined,sampling=false,dumpedAt=-Infinity,record=first,stopped=false,done=false;
 let resizedTo:number|undefined;
 let graphBeganMs:number|undefined,preparingMs:number|undefined,waited=!attached,prepared=!attached;
 const createWatch=(observation?:ReadWatchObservationV1)=>createGraphReadWatchV1(policy,now,row=>{if(replaying||done)return;try{input.onWave?.(row);}catch{}input.say?.(renderGraphWaveTextV1(row,input.language));const proof=waveEvidenceV1(row);if(proof!==undefined&&input.costPath!==undefined)recordOwnerCostFileV1(input.costPath,{name:proof.name,kind:"wave",megabytes:proof.megabytes,seconds:row.seconds,rows:0,stopped:false,atMs:now()},input.costCeilingMegabytes??ownerCostContextV1().ceilingMegabytes);},first.startedMs,observation);
 let capacityPause=restoring?.capacityPause,reverifyCapacity=capacityPause!==undefined,sampledAt=-Infinity,capacityProbe:AbortController|undefined,reservation:number|undefined;
 let watch=createWatch(restoring?.observation),decoder=new TextDecoder("utf-8",{ignoreBOM:offset>0});
 const pump=():boolean=>{
  position=undefined;
  let fd:number;try{fd=openSync(files.log,"r");}catch{return false;}
  try{
   const info=fstatSync(fd,{bigint:true});
   if(!info.isFile()||info.size>MAXIMUM_READ_OFFSET)return false;
   const size=Number(info.size);
   if(restoring!==undefined&&(String(info.dev)!==restoring.device||String(info.ino)!==restoring.inode||size<offset||size-restoring.offset>REPLAY_BYTES)){
    restoring=undefined;watch=createWatch();capacityPause=undefined;reverifyCapacity=false;offset=0;complete=0;tail="";decoder=new TextDecoder();
   }
   if(size<offset){offset=0;complete=0;decoder=new TextDecoder();}
   if(replaying&&restoring===undefined&&offset===0&&size>REPLAY_BYTES)offset=size-REPLAY_BYTES;
   while(offset<size){
    const buffer=Buffer.allocUnsafe(Math.min(1048576,size-offset)),count=readSync(fd,buffer,0,buffer.length,offset);
    if(count<=0)return false;
    const bytes=buffer.subarray(0,count),end=bytes.lastIndexOf(10);
    if(end>=0)complete=offset+end+1;
    offset+=count;const text=decoder.decode(bytes,{stream:true});watch.feed(text);tail=(tail+text).slice(-4096);
   }
   position={offset:complete,device:info.dev,inode:info.ino};restoring=undefined;return true;
  }catch{return false;}finally{try{closeSync(fd);}catch{}}
 };
 let boundStop:Readonly<{en:string;de:string}>|undefined;
 const pid=():number=>record.read??record.runner;
 const reasonText=(language:"en"|"de"):string=>ended==="yielded"?wantedTextV1(yieldedFor==="landing"?"yieldedLanding":"yieldedInteractive",language):ended==="memory-overrun"?boundStop!==undefined?boundStop[language]:wantedTextV1("memoryOverrun",language,{footprint:overrun?.footprintMegabytes??0,times:((overrun?.footprintMegabytes??0)/Math.max(1,overrun?.grantMegabytes??1)).toFixed(1),grant:Math.round(overrun?.grantMegabytes??0),available:overrun?.availableMegabytes??0,minutes:(watch.silentMilliseconds()/60000).toFixed(1)}):graphReadEndTextV1(ended==="too-long"?"too-long":"stalled",language,policy);
 const shedChildren=(pids:readonly number[]):void=>{for(const child of pids)try{process.kill(child,"SIGTERM");}catch{}};
 const stop=():void=>{
  if(done||stopped)return;stopped=true;
  try{
   const verdict=ended??"stalled",sender=input.senderPid??process.pid,row=graphReadStopRowV1(watch,verdict,record.runner,record.read,now(),{senderPid:sender,reason:{en:reasonText("en"),de:reasonText("de")}});
   writeFileSync(files.stop,JSON.stringify(row)+"\n");
   input.say?.(wantedTextV1("readStopped",input.language,{pid:pid(),rule:row.sender.rule,sender,reason:input.language==="de"?row.reason.de:row.reason.en,silent:Math.round(row.silentMilliseconds/1000),generation:row.generation??"-",counters:JSON.stringify(row.counters)}));
  }catch{}
  try{process.kill(record.runner,"SIGINT");}catch{}
  setTimeout(()=>{if(record.status===null&&lives(record.runner)){try{process.kill(record.runner,"SIGKILL");}catch{}if(record.read!==null)try{process.kill(record.read,"SIGKILL");}catch{}}},15_000).unref();
 };
 const boundPolicy=input.boundPolicy??GRAPH_READ_BOUND_POLICY_V1,bounding=input.measure===undefined?undefined:createGraphReadBoundV1({language:input.language,cores:input.cores??availableParallelism(),now,policy:boundPolicy,ports:{
  publish:width=>{if(input.steerDirectory!==undefined)try{writeWidthV1(input.steerDirectory,width,now());}catch{}},
  shed:pids=>(input.shed??shedChildren)(pids),
  say:line=>input.say?.(line),
  stop:reason=>{boundStop=reason;ended="memory-overrun";stop();},
 }});
 let boundSampling=false,boundAt=now(),peakMegabytes=0;
 const observePeak=(sample:ReadMemorySampleV1):void=>{peakMegabytes=Math.max(peakMegabytes,Math.ceil(sample.parentMegabytes+sample.children.reduce((sum,child)=>sum+child.megabytes,0)));};
 if(attached)input.say?.(wantedTextV1(first.status===null?"adopted":"adoptedEnded",input.language,{pid:pid(),seconds:Math.round((now()-first.startedMs)/1000),status:first.status??0}));
 return new Promise<WantedInferV1>(resolve=>{
  const finish=(result:WantedInferV1,keep:boolean):void=>{
   if(done)return;done=true;capacityProbe?.abort();clearInterval(timer);input.signal?.removeEventListener("abort",detach);
   if(!keep){rmSync(files.record,{force:true});rmSync(files.checkpoint,{force:true});if(input.steerDirectory!==undefined)try{clearWidthV1(input.steerDirectory);}catch{}}
   resolve(result);
  };
  const detach=():void=>{
   const current=recordOf(directory);
   if(!stopped&&position!==undefined&&current?.status===null&&matchesRead(first,current))writeCheckpoint(files,first,position,watch.observation(),capacityPause?.progressAtMs===watch.progressAt()?capacityPause:undefined);
   input.say?.(wantedTextV1("detached",input.language,{pid:pid()}));
   finish({ok:false,status:1,seconds:(now()-first.startedMs)/1000,generation:watch.generation(),detail:"detached"},true);
  };
  const reached=():Readonly<{reached?:number}>=>{const done=watch.observation().phases.find(phase=>phase.name==="owners:ledger")?.done;return done===undefined?{}:{reached:done};};
  const answer=(status:number):WantedInferV1=>({...reached(),...ended==="yielded"?{yielded:yieldedFor}:{},...status===INTERRUPTED_STATUS&&ended===undefined&&input.reason==="refresh"?{yielded:"asked" as const}:{},...resizedTo===undefined?{}:{grantableMegabytes:resizedTo},...ended===undefined||ended==="yielded"?{}:{cause:classifyReadFailureV1({status,stopped:ended,wardenKilled:false})},...peakMegabytes>0?{peakMegabytes}:{},ok:status===0&&ended===undefined,status,seconds:(now()-first.startedMs)/1000,generation:watch.generation(),detail:ended!==undefined?reasonText(input.language):status===INTERRUPTED_STATUS&&input.reason==="refresh"?wantedTextV1("yieldedAsked",input.language):status===0?input.reason:tail.trim().split("\n").filter(line=>!line.includes(GRAPH_WAVE_POLICY_V1.marker)).at(-1)?.slice(0,200)??""});
  const tick=():void=>{
   if(done)return;
   const current=recordOf(directory);
   if(current!==undefined&&!matchesRead(first,current)){finish({ok:false,status:1,seconds:(now()-first.startedMs)/1000,generation:watch.generation(),detail:"detached"},true);return;}
   record=current??record;
   const caughtUp=pump();if(done)return;
   replaying=restoring!==undefined;
   try{const at=new Date();utimesSync(files.watch,at,at);}catch{try{writeFileSync(files.watch,"");}catch{}}
   if(record.status!==null){pump();finish(answer(record.status),false);return;}
   if(!lives(record.runner)){pump();finish(answer(1),false);return;}
   const at=now(),verdict=watch.verdict(at);if(!caughtUp&&restoring!==undefined&&verdict!=="too-long")return;
   const progressAt=watch.progressAt(),silent=at-progressAt;
   if(capacityPause?.progressAtMs!==progressAt)capacityPause=undefined;
   const activeBefore=silent-(capacityPause?.creditedMs??0),eligible=ended===undefined&&verdict!=="too-long"&&caughtUp&&input.capacityWait!==undefined&&(reverifyCapacity||reservation!==undefined||activeBefore>=Math.max(policy.stallDumpMilliseconds,policy.inferStallMilliseconds-30_000));
   if(eligible&&capacityProbe===undefined&&at-sampledAt>=Math.max(policy.readPollMilliseconds,Math.min(10_000,policy.stallDumpMilliseconds))){
    sampledAt=at;reverifyCapacity=false;
    const probe=capacityProbe=new AbortController(),read=record,timeout=setTimeout(()=>{probe.abort();if(capacityProbe===probe){capacityProbe=undefined;reservation=undefined;}},8000);timeout.unref();
    void input.capacityWait!(read,probe.signal,capacityPause).then(wait=>{
     if(done||probe.signal.aborted||capacityProbe!==probe||!matchesRead(read,record))return;
     const confirmedAt=now(),baseline=watch.progressAt(),fresh=recordOf(directory);
     if(wait===undefined||fresh?.status!==null||!matchesRead(first,fresh)||confirmedAt-fresh.beatMs>=policy.readBeatMilliseconds*20||!Number.isSafeInteger(wait.arrivedAtMs)||wait.arrivedAtMs<first.startedMs||wait.arrivedAtMs>confirmedAt||!Number.isSafeInteger(wait.reservedMegabytes)||wait.reservedMegabytes<=0){
      reservation=undefined;return;
     }
     reservation=wait.reservedMegabytes;
     const prior=capacityPause?.progressAtMs===baseline?capacityPause:undefined;
     const {id,scope,arrivedAtMs,bookedAtMs}=wait;
     if(bookedAtMs===undefined&&resizedTo===undefined&&input.reachMegabytes!==undefined)void Promise.resolve(input.reachMegabytes()).then(reach=>{
      if(done||resizedTo!==undefined||reach===undefined)return;
      const fit=Math.floor(reach/readSizingPolicyV1.roundMegabytes)*readSizingPolicyV1.roundMegabytes;
      if(fit<readSizingPolicyV1.minimumMegabytes||fit>=wait.reservedMegabytes)return;
      resizedTo=fit;input.say?.(wantedTextV1("resized",input.language,{asked:wait.reservedMegabytes,reach:fit}));
      try{process.kill(record.runner,"SIGINT");}catch{}
      setTimeout(()=>{if(record.status===null&&lives(record.runner)){try{process.kill(record.runner,"SIGKILL");}catch{}if(record.read!==null)try{process.kill(record.read,"SIGKILL");}catch{}}},15_000).unref();
     }).catch(()=>undefined);
     if(bookedAtMs!==undefined){
      if(prior?.id===id&&prior.scope===scope&&prior.arrivedAtMs===arrivedAtMs&&Number.isSafeInteger(bookedAtMs)&&bookedAtMs>=Math.max(baseline,arrivedAtMs,prior.throughMs)&&bookedAtMs<=confirmedAt)
       capacityPause={progressAtMs:baseline,id,scope,arrivedAtMs,throughMs:bookedAtMs,creditedMs:bookedAtMs-baseline};
      reservation=undefined;return;
     }
     const from=Math.max(baseline,arrivedAtMs,prior?.throughMs??baseline);
     if(confirmedAt>=from)capacityPause={progressAtMs:baseline,id,scope,arrivedAtMs,throughMs:confirmedAt,creditedMs:(prior?.creditedMs??0)+confirmedAt-from};
    }).catch(()=>{if(capacityProbe===probe)reservation=undefined;}).finally(()=>{clearTimeout(timeout);if(capacityProbe===probe)capacityProbe=undefined;});
   }
   const activeSilent=silent-(capacityPause?.creditedMs??0);
   if(ended===undefined&&(verdict==="too-long"||verdict==="stalled"&&capacityProbe===undefined&&activeSilent>=policy.inferStallMilliseconds)){ended=verdict;stop();}
   if(caughtUp&&!replaying){if(Object.keys(watch.counters()).length===0)waited=true;else preparingMs??=waited?at:first.startedMs;if(watch.counters()["owners:ledger"]===undefined)prepared=true;else graphBeganMs??=prepared?at:first.startedMs;}
   if(input.yields!==undefined&&input.reason==="refresh"&&ended===undefined&&!yielding&&at-yieldAt>=policy.refreshYield.pollMilliseconds){
    yielding=true;yieldAt=at;
    void input.yields(refreshRanMillisecondsV1({preparingMs,graphBeganMs,nowMs:at},policy.refreshYield)).then(why=>{if(done||why===undefined||ended!==undefined||record.status!==null)return;yieldedFor=why;ended="yielded";stop();}).catch(()=>undefined).finally(()=>{yielding=false;});
   }
   if(input.measure!==undefined&&ended===undefined&&!sampling&&silent>=policy.memoryOverrunMilliseconds){
    sampling=true;void input.measure(pid()).then(measured=>{
     if(done||measured===undefined||ended!==undefined)return;
     const sample={...measured,parentGrantMegabytes:measured.parentGrantMegabytes??reservation},at=now();observePeak(sample);const action=readMemoryActionV1({sample,silentMilliseconds:watch.silentMilliseconds(),shedAgeMilliseconds:shedAt===undefined?undefined:at-shedAt,policy});
     if(action.action==="shed"){shedAt=at;(input.shed??shedChildren)(action.pids);input.say?.(wantedTextV1("memoryShed",input.language,{available:sample.availableMegabytes,pressure:sample.pressure,footprint:action.footprintMegabytes,budget:action.budgetMegabytes,pids:action.pids.join(", ")}));}
     else if(action.action==="stop"){overrun={footprintMegabytes:action.footprintMegabytes,grantMegabytes:sample.parentGrantMegabytes??0,availableMegabytes:sample.availableMegabytes};ended="memory-overrun";stop();}
    }).catch(()=>undefined).finally(()=>{setTimeout(()=>{sampling=false;},policy.memorySampleMilliseconds).unref();});
   }
   if(bounding!==undefined&&ended===undefined&&!boundSampling&&at-boundAt>=boundPolicy.decisionMilliseconds){
    boundSampling=true;boundAt=at;
    void input.measure!(pid()).then(measured=>{
     if(done||measured===undefined||ended!==undefined)return;
     const ledger=watch.observation().phases.find(phase=>phase.name==="owners:ledger");
     observePeak(measured);bounding.step({...measured,parentGrantMegabytes:measured.parentGrantMegabytes??reservation},ledger===undefined?undefined:{done:ledger.done,total:ledger.total});
    }).catch(()=>undefined).finally(()=>{boundSampling=false;});
   }
   if(input.diagnose!==undefined&&ended===undefined&&silent>=policy.stallDumpMilliseconds&&at-dumpedAt>=policy.stallDumpRepeatMilliseconds){
    dumpedAt=at;void input.diagnose({pid:pid(),silentMilliseconds:silent,lastOutput:tail}).then(lines=>{if(done)return;for(const line of lines)input.say?.(line);}).catch(()=>undefined);
   }
  };
  const timer=setInterval(tick,Math.min(policy.watchMilliseconds,policy.readPollMilliseconds));
  if(input.signal?.aborted)detach();else input.signal?.addEventListener("abort",detach,{once:true});
  tick();
 });
}

/** 🔭️ One graph read of the server (the wave that had exactly one project at its memory peak proves that project's cost, which `costPath` keeps for the planning of every reader): `repo show projects` as a background refresh (it gives way between waves, `SEMIO_GRAPH_BACKGROUND=1`, and neither asks the fleet nor waits for it), run by a detached runner so that a restart of the server, the build agent or the launcher for new code never loses it, watched by its progress and not by a fixed budget: it runs for as long as it publishes waves and is stopped (SIGINT, SIGKILL later) only after `inferStallMilliseconds` without one or after `inferMaximumMilliseconds`; what is published stays, so the next read starts from it. A read that lives already (a second server process, a restart that overlapped) is attached to and not started a second time. */
export async function inferGraphReadV1(input:GraphReadInputV1):Promise<WantedInferV1>{
 const policy=input.policy??wantedServerPolicyV1,own=input.directory===undefined?mkdtempSync(join(tmpdir(),"graph-read-")):undefined,directory=input.directory??own!;
 try{
  const found=liveGraphReadV1(directory,policy,input.now),record=found??await startGraphReadV1(input,directory,policy);
  return await settleGraphReadV1(input,directory,record,await followGraphReadV1(input,directory,record,policy,found!==undefined));
 }finally{
  if(own!==undefined){const left=recordOf(own);if(left!==undefined&&left.status===null)try{process.kill(left.runner,"SIGINT");}catch{}rmSync(own,{recursive:true,force:true});}
 }
}

/** 🧲️ Attaches to the read that a former process of the server left running (or that ended while no server watched): `undefined` when there is none. The answer says whether it was a request or a refresh and gives the promise of its result, which is the one {@link inferGraphReadV1} would have given. */
export function adoptGraphReadV1(input:GraphReadInputV1):Readonly<{reason:"request"|"refresh";done:Promise<WantedInferV1>}>|undefined{
 const policy=input.policy??wantedServerPolicyV1;
 if(input.directory===undefined)return undefined;
 const record=liveGraphReadV1(input.directory,policy,input.now);
 if(record===undefined)return undefined;
 return Object.freeze({reason:record.reason,done:followGraphReadV1({...input,reason:record.reason},input.directory,record,policy,true).then(result=>settleGraphReadV1(input,input.directory!,record,result))});
}
