import {spawn} from "node:child_process";
import {EventEmitter} from "node:events";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {PassThrough} from "node:stream";
import {observeSliceProcessV1} from "./🟨️.mjs";
import graph from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧬️schema/graph-plan.json" with {type:"json"};
import ledger from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧬️schema/ledger.json" with {type:"json"};
import host from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import {createScratchDirectoryV1,removeScratchDirectoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import {currentAgentSessionV1,agentSessionAddressV1} from "../../../../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import {hostCapacityDirectoryV1,newHostCapacityIdV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {hasPhysicalCapacityStoreV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📋️rows/🟦️.ts";
import {isHostCapacityV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {readBoundedRecordV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {boundedLinesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

type Env=Readonly<Record<string,string|undefined>>;
type Ask=Readonly<{megabytes:number;minimumMegabytes?:number;floorMegabytes?:number;queuedSinceMs?:number;
 expectedMilliseconds?:number;parentGrant?:string;signal?:AbortSignal}>;
type Worker=ReturnType<typeof observeSliceProcessV1>;
type Initial={type:"booked";id:string;megabytes:number};
type Started={type:"started";pid:number};
type Reservation=Readonly<{megabytes:number;attach:()=>void;release:()=>void;grow:()=>Promise<number>;shrink:()=>Promise<number>;
 launch:(dispatch:Readonly<Record<string,unknown>>,environment:Env)=>Promise<Worker>}>;
const protocol=graph.definitions.Protocol.const;
const capacity=host.definitions.Protocol.const;
const modulePath=protocol.workerModule.split("/");
const moduleFile=fileURLToPath(new URL("../👷️worker.ts",import.meta.url));
const implementationRoot=modulePath.reduce(directory=>dirname(directory),moduleFile);
const registeredModule=moduleFile===join(implementationRoot,...modulePath);
const refused=()=>Error("Native graph capacity unavailable. / Native Graphkapazität nicht verfügbar.");
const resize=()=>Promise.reject(Error("The native graph owner must be readmitted to resize. / Für eine andere Graph-Zuteilung ist eine neue Zulassung nötig."));
const valid=(name:"Ask"|"Ready"|"Started"|"Start",value:unknown)=>validateJsonSchemaSubset(graph.definitions[name],value,graph).length===0;

/** 🏡 Reserves the native parent's paid capacity and issues one real graph worker through it. */
export async function reserveNativeSliceV1(ask:Ask,environment:Env):Promise<Reservation|undefined>{
 const directory=hostCapacityDirectoryV1(environment);
 if(ask.parentGrant!==undefined||environment[capacity.switchEnvironment]==="off"||!hasPhysicalCapacityStoreV1(directory))return;
 ask.signal?.throwIfAborted();
 const executable=environment.SEMIO_TOOL_REPO;
 if(!executable||!registeredModule)throw refused();
 const id=newHostCapacityIdV1(),agent=currentAgentSessionV1({environment});
 const megabytesWanted=Math.max(0,Math.ceil(ask.megabytes));
 const minimum=ask.minimumMegabytes===undefined?undefined:Math.min(megabytesWanted,Math.max(1,Math.ceil(ask.minimumMegabytes)));
 const floor=minimum===undefined||ask.floorMegabytes===undefined?undefined:Math.min(minimum,Math.max(1,Math.ceil(ask.floorMegabytes)));
 const frame={type:"reserve",id,megabytes:megabytesWanted,minimumMegabytes:minimum,
  floorMegabytes:floor,queuedSinceMs:ask.queuedSinceMs===undefined?undefined:Math.floor(ask.queuedSinceMs),
  expectedMilliseconds:ask.expectedMilliseconds===undefined?undefined:Math.floor(ask.expectedMilliseconds),
  session:{address:agentSessionAddressV1(agent),weight:agent.budget.weight}};
 const request=JSON.stringify(frame);
 if(!valid("Ask",JSON.parse(request)))throw refused();

 const childEnv={...environment,[capacity.directoryEnvironment]:directory,SEMIO_WORKSPACE_ROOT:implementationRoot};
 delete childEnv[capacity.grantEnvironment];delete childEnv[capacity.planEnvironment];delete childEnv[capacity.handoverEnvironment];
 const child=spawn(executable,[protocol.worker],{cwd:implementationRoot,env:childEnv,stdio:["pipe","pipe","pipe"],windowsHide:true});
 const booked=Promise.withResolvers<number>(),started=Promise.withResolvers<number>(),closed=Promise.withResolvers<void>();
 void booked.promise.catch(()=>undefined);void started.promise.catch(()=>undefined);
 let paid=0,pid=0,ended=false,replaying=true,spool:string|undefined,proxy:EventEmitter|undefined;
 const messageBuffer:unknown[]=[];
 const stderr=new PassThrough();
 const release=()=>{if(!child.stdin.writableEnded)child.stdin.end();};
 const abort=()=>release();
 ask.signal?.addEventListener("abort",abort,{once:true});
 if(ask.signal?.aborted)abort();
 child.stderr.on("data",chunk=>{if(proxy)stderr.write(chunk);else try{process.stderr.write(chunk);}catch{}});
 const fail=(reason:unknown)=>{booked.reject(reason);started.reject(reason);release();};
 child.stdin.on("error",fail);child.once("error",fail);
 const physical=async()=>{
  const file=await readBoundedRecordV1(join(directory,ledger.const.grantsDirectory,id+".json"),capacity.maximumFileBytes,{physical:true,signal:ask.signal});
  if(!file)throw refused();
  const row=JSON.parse(file.text);
  if(!isHostCapacityV1("Grant",row)||row.id!==id||row.pid!==child.pid||row.operation!=="graph-plan"||row.retainReservation!==true
   ||row.processAttachmentMode!=="tree-with-attachments"||row.plan?.id!==id
   ||row.plan.memoryMegabytes!==row.reservedMegabytes||row.plan.jobs!==1||row.plan.cpu!==1)throw refused();
  return row;
 };
 const notify=(message:unknown)=>{
  if(!replaying&&proxy?.listenerCount("message"))proxy.emit("message",message);
  else{
   if(messageBuffer.length>=protocol.controlQueueFrames)throw refused();
   messageBuffer.push(message);
  }
 };
 const output=(async()=>{
  for await(const line of boundedLinesV1(child.stdout,{maximumLineBytes:protocol.workerMaximumFrameBytes,maximumLines:Number.MAX_SAFE_INTEGER})){
   const event:unknown=JSON.parse(line);
   if(paid===0){
    if(!valid("Ready",event))throw refused();
    const row=event as Initial,lowest=floor??minimum??megabytesWanted;
    if(row.id!==id||row.megabytes<lowest||row.megabytes>megabytesWanted||(await physical()).reservedMegabytes!==row.megabytes)throw refused();
    paid=row.megabytes;booked.resolve(paid);
   }else if(pid===0){
    if(!spool||!valid("Started",event))throw refused();
    const row=event as Started,grant=await physical();
    if(grant.reservedMegabytes!==paid||!grant.attachments?.some((root:{pid:number})=>root.pid===row.pid))throw refused();
    pid=row.pid;started.resolve(pid);
   }else notify(event);
  }
 })().catch(fail);
 child.once("close",(code,signal)=>{void output.finally(()=>{
  ended=true;ask.signal?.removeEventListener("abort",abort);
  fail(Error("Native graph owner exited ("+(code??signal)+"). / Nativer Graph-Eigentümer beendet ("+(code??signal)+")."));
  stderr.end();
  proxy?.emit("exit",code,signal);proxy?.emit("disconnect");proxy?.emit("close");
  try{if(!proxy&&spool)removeScratchDirectoryV1(spool);}finally{closed.resolve();}
 });});
 if(!ask.signal?.aborted)child.stdin.write(request+"\n");
 const megabytes=await booked.promise.catch(async error=>{await closed.promise;ask.signal?.throwIfAborted();throw error;});
 return Object.freeze({megabytes,release,attach:()=>undefined,grow:resize,shrink:()=>Promise.resolve(0),launch:async(dispatch:Readonly<Record<string,unknown>>,env:Env)=>{
  ask.signal?.throwIfAborted();
  if(spool||ended||typeof dispatch.root!=="string")throw refused();
  spool=createScratchDirectoryV1("slice",{root:dispatch.root});
  const command={type:"start",dispatch:JSON.stringify(dispatch),spool,
   environment:{...Object.fromEntries(Object.entries(env).filter((entry):entry is [string,string]=>typeof entry[1]==="string")),[capacity.directoryEnvironment]:directory}};
  const text=JSON.stringify(command);
  if(Buffer.byteLength(text)+1>protocol.startMaximumBytes||!valid("Start",command)){release();throw refused();}
  child.stdin.write(text+"\n");
  const actualPid=await started.promise.catch(async error=>{await closed.promise;ask.signal?.throwIfAborted();throw error;});
  if(ended)throw refused();
  const events=new EventEmitter();
  const flush=(name:string|symbol)=>{
   if(name!=="message")return;
   events.off("newListener",flush);
   queueMicrotask(()=>{for(const message of messageBuffer)events.emit("message",message);messageBuffer.length=0;replaying=false;});
  };
  events.on("newListener",flush);
  const source={
   on:events.on.bind(events),once:events.once.bind(events),pid:actualPid,stderr,
   send:(message:unknown)=>child.stdin.write(JSON.stringify(message)+"\n"),
   get exitCode(){return child.exitCode;},
   get signalCode(){return child.signalCode;},
   get connected(){return !ended&&!child.stdin.writableEnded;},
  };
  proxy=events;
  return observeSliceProcessV1(source,spool,{terminate:()=>{release();return closed.promise;}});
 }});
}
