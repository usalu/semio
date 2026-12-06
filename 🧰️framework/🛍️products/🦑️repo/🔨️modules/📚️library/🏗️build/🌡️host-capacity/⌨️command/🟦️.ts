import {randomUUID} from "node:crypto";
import execution from "./🏃️run/🧬️schema/🔣️.json" with {type:"json"};
import {hasPhysicalCapacityStoreV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📋️rows/🟦️.ts";
import capacitySchema from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import {spawn} from "node:child_process";
import {describeForeignHostGrantV1,formatHostCapacityV1,idleHostGrantReportV1,hostCapacityErrorV1,requireHostCapacityV1,resolveHostCapacityLanguageV1,sizeHostRequestV1,hostEnvironmentPriorityV1,type HostCapacityPolicyV1,type HostRequestV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import type {HostCapacityPortsV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {hostCapacityDirectoryV1,readHostCapacityStatusV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {readHostEstimateStoreV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1} from "../🎛️control/🟦️.ts";
import {readUnitWaitsV1,unitWaitLinesV1} from "../⏳️unit-waits/🟦️.ts";
import {writeDiagnosticLineV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📤️output/🟦️.ts";
import type {SchedulerStoreV1} from "../../🗓️scheduler/💾️store/🟦️.ts";
import {UNIT_CEILING_POLICY_V1,unitGrantMegabytesV1,unitLearnedPeakMegabytesV1,type UnitObservationV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {terminateOwnedChildTreeGracefullyV1} from "../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";

/** 🔌️ What the capacity command touches: the result writer, environment, directory and policy; tests replace them. The waiting lines of `capacity run` always go to the diagnostic stream. */
export type CapacityCommandContextV1=HostCapacityPortsV1&Readonly<{environment:NodeJS.ProcessEnv;write:(line:string)=>void;directory?:string;policy?:HostCapacityPolicyV1;store?:SchedulerStoreV1;cwd?:string;unitHistory?:()=>Promise<ReadonlyMap<string,readonly UnitObservationV1[]>>;historyRoot?:string;onChildStart?:()=>void;waitForDisk?:(signal:AbortSignal)=>Promise<void>}>;

const flag=(head:readonly string[],name:string):string|undefined=>{
 for(let index=0;index<head.length;index++){const argument=head[index]!;if(argument===`--${name}`)return head[index+1];if(argument.startsWith(`--${name}=`))return argument.slice(name.length+3);}
 return undefined;
};
const positive=(value:string|undefined,name:string):number|undefined=>{
 if(value===undefined)return undefined;
 const parsed=Number(value);if(!Number.isSafeInteger(parsed)||parsed<1)throw Error(`Capacity option --${name} requires a positive integer`);
 return parsed;
};

/** 🕰️ Reads `--queued-since=<epoch milliseconds>`: when the command first queued, so a run submitted again after an exit 75 (`PREEMPTED_EXIT_V1`) keeps its place in the line; a malformed value or one in the future is a typed fault, one older than the protocol bound is clamped by the gate.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json (`queuedSinceMs`) */
export function queuedSinceOfV1(head:readonly string[],now:number):number|undefined{
 const value=flag(head,"queued-since");if(value===undefined)return undefined;
 const parsed=/^\d+$/u.test(value)?Number(value):NaN;
 if(!Number.isSafeInteger(parsed)||parsed>now)throw Error("Capacity option --queued-since requires a past time in epoch milliseconds / Die Option --queued-since verlangt eine vergangene Zeit in Millisekunden seit 1970");
 return parsed;
}

/** 🎟️ Reads `--unit=<crate>|<target>|<final|library>`: the compile unit whose measured peak sizes the grant (`unitGrantMegabytesV1`); a malformed spec is a typed fault. */
export function unitSpec(value:string|undefined):Readonly<{crate:string;target:string;final:boolean}>|undefined{
 if(value===undefined)return undefined;
 const [crate="",target="",kind="",...rest]=value.split("|");
 if(!crate||!target||kind!=="final"&&kind!=="library"||rest.length>0)throw Error("Capacity option --unit requires <crate>|<target>|<final|library>");
 return Object.freeze({crate,target,final:kind==="final"});
}

function compileUnitReservationV1(unit:NonNullable<ReturnType<typeof unitSpec>>,asked:number|undefined,learned?:number):number{
 return Math.max(asked??0,unitGrantMegabytesV1(UNIT_CEILING_POLICY_V1,unit,learned));
}

/** 🏔️ Resolves the physical compile-unit floor before scheduler admission. */
export function capacityUnitFloorV1(head:readonly string[]):number|undefined{
 const unit=unitSpec(flag(head,"unit"));
 return unit===undefined?undefined:compileUnitReservationV1(unit,positive(flag(head,"memory"),"memory"));
}

/** ⛓️ The exit code of a run that was preempted to break a memory hold-and-wait (`EX_TEMPFAIL`): the command was stopped gracefully, its memory is released and the same command may be run again at once. */
export const PREEMPTED_EXIT_V1=75;

/** 📋️ Prints the machine's capacity: the sample, the floor, every running grant and every waiter, as lines or as one JSON document. */
async function status(head:readonly string[],context:CapacityCommandContextV1,policy:HostCapacityPolicyV1,directory:string):Promise<number>{
 const {agentSessionCapacityRowsV1,agentSessionRegistryRootV1,renderAgentSessionCapacityV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts");
 const control=createCapacityControlV1(),{readDiskWatermarkStateV1,formatDiskWatermarkStatusV1}=await import("../🧹️disk-watermark/🟦️.ts"),{hostWardenDirectoryV1,readHostWardenStateV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),{formatHostWardenStatusV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts");
 try{
  const now=context.now??Date.now,warden=readHostWardenStateV1(directory,now()),disk=readDiskWatermarkStateV1(hostWardenDirectoryV1(directory),now()),snapshot=await readHostCapacityStatusV1({...context,directory,policy,control:control.control});
  const sessions=agentSessionCapacityRowsV1(snapshot,agentSessionRegistryRootV1(context.environment),context.now===undefined?{}:{now:context.now()});
  const unitWaits=readUnitWaitsV1(directory,now());
  if(head.includes("--json")){context.write(JSON.stringify({...snapshot,idleGrants:snapshot.grants.flatMap(grant=>{const report=idleHostGrantReportV1(policy,grant,now());return report===undefined?[]:[{id:grant.id,pid:grant.pid,operation:grant.operation,reservedMegabytes:grant.reservedMegabytes,observedMegabytes:grant.observedMegabytes,ageSeconds:Math.round((now()-grant.admittedAtMs)/1000),...report}];}),warden,disk,sessions,unitWaits,estimates:readHostEstimateStoreV1(directory)},null,2));return 0;}
  const language=resolveHostCapacityLanguageV1(context.environment),host=snapshot.host;
  context.write(formatHostCapacityV1(language,"status",{available:host.availableMegabytes,total:host.totalMegabytes,floor:snapshot.evaluation.floorMegabytes,spare:snapshot.evaluation.headroomMegabytes,pressure:host.pressure,swap:host.swapUsedMegabytes??"n/a",load:host.load??"n/a",files:host.openFiles??"n/a",images:host.attachedImages??"n/a",grants:snapshot.grants.length,waiters:snapshot.waiters.length}));
  if(host.counters==="partial")context.write(formatHostCapacityV1(language,"countersPartial",{platform:host.platform,reason:language==="de"?"Probe fehlgeschlagen":"probe failed"}));
  for(const line of formatHostWardenStatusV1(language,warden))context.write(line);
  for(const line of formatDiskWatermarkStatusV1(language,disk,now()))context.write(line);
  for(const grant of snapshot.grants){if(grant.foreign!==undefined)context.write(formatHostCapacityV1(language,"grantForeign",{id:grant.id,pid:grant.pid>0?grant.pid:"?",reserved:grant.reservedMegabytes,seconds:Math.round((now()-grant.admittedAtMs)/1000),...describeForeignHostGrantV1(language,grant.foreign)}));
  else{const idle=idleHostGrantReportV1(policy,grant,now());context.write(formatHostCapacityV1(language,idle!==undefined?idle.kind==="orphaned"?"grantOrphaned":"grantIdle":grant.lentSinceMs!==undefined?"grantLent":grant.quiet===true?"grantQuiet":"grant",{id:grant.id,operation:grant.operation,jobs:grant.jobs,cpu:grant.cpu,reserved:grant.reservedMegabytes,observed:grant.observedMegabytes??"n/a",pid:grant.pid,idle:Math.round((idle?.idleMilliseconds??0)/1000),charged:idle?.chargedMegabytes??grant.reservedMegabytes,seconds:Math.round((now()-(grant.lentSinceMs??grant.admittedAtMs))/1000)})+(grant.phase===undefined?"":` [${grant.phase}]`));}}
  for(const waiter of snapshot.waiters)context.write(formatHostCapacityV1(language,waiter.upgrade===true?"waiterUpgrade":"waiter",{id:waiter.request.id,operation:waiter.request.operation,jobs:waiter.request.preferredJobs,need:waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes,pid:waiter.pid,seconds:Math.round((now()-waiter.arrivedAtMs)/1000)}));
  for(const line of unitWaitLinesV1(language,unitWaits,now()))context.write(line);
  for(const line of renderAgentSessionCapacityV1(sessions,language))context.write(line);
  return 0;
 }finally{control.dispose();}
}

/** 📏 Prepares the actual public run request before a gate can own it. */
export async function prepareCapacityRunV1(head:readonly string[],command:readonly string[],context:Pick<CapacityCommandContextV1,"environment"|"unitHistory"|"historyRoot">,policy:HostCapacityPolicyV1,makeId:()=>string,signal?:AbortSignal){
 if(command.length===0)throw Error("Capacity run requires a command after --");
 const spec=flag(head,"unit"),unit=unitSpec(spec),asked=positive(flag(head,"memory"),"memory"),cpu=positive(flag(head,"cpu"),"cpu"),jobs=positive(flag(head,"jobs"),"jobs"),operation=flag(head,"operation")??"command";
 if(operation==="interactive-service"&&asked===undefined)throw Error("Interactive service requires --memory");
 let peak:number|undefined;
 if(unit&&spec!==undefined){
  if(context.unitHistory)peak=unitLearnedPeakMegabytesV1(await context.unitHistory(),unit);
  else if(context.historyRoot){
   const {readPhysicalCompilerPeakV1}=await import("./🏃️run/🟦️.ts");
   peak=await readPhysicalCompilerPeakV1(context.historyRoot,spec,context.environment,signal);
  }
 }
 const memory=unit===undefined?asked:compileUnitReservationV1(unit,asked,peak);
 const sized:HostRequestV1|undefined=memory!==undefined?requireHostCapacityV1<HostRequestV1>("Request",{id:makeId(),operation:operation==="interactive-service"?operation:"command",priority:operation==="interactive-service"?"interactive":hostEnvironmentPriorityV1(context.environment)??"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,minimumMegabytes:memory,perJobMegabytes:memory,cpuPerJob:cpu??1,retainReservation:true}):sizeHostRequestV1(policy,{id:makeId(),operation,environment:context.environment,...jobs!==undefined?{preferredJobs:jobs}:{}});
 if(!sized)throw Error(`Unknown capacity operation: ${operation}`);
 const queuedSinceMs=queuedSinceOfV1(head,Date.now());
 return {memory,operation,request:queuedSinceMs===undefined?sized:{...sized,queuedSinceMs}};
}

/** 🔁️ The line a preempted run prints so that the caller runs the same command again with its original submission time and keeps its place in the line. */
export function retryAdviceV1(submittedMs:number):string{return `capacity-retry --queued-since=${submittedMs} / erneut mit --queued-since=${submittedMs} starten, die Warteposition bleibt erhalten`;}

/** ▶️ Runs any command under a capacity grant, so ad-hoc heavy work (a test runner, a compiler, a generator) is admitted like every other expensive operation. */
async function run(head:readonly string[],command:readonly string[],context:CapacityCommandContextV1,policy:HostCapacityPolicyV1,directory:string,signal?:AbortSignal,nativeScheduler=false,prepared?:Awaited<ReturnType<typeof prepareCapacityRunV1>>):Promise<number>{
 if(command.length===0)throw Error("Capacity run requires a command after --");
 const {agentSessionAddressV1,currentAgentSessionV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts");
 const {newHostCapacityIdV1,readLiveHostCapacityReservationV1,withHostCapacityV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts");
 const {memory,operation,request:sized}=prepared??await prepareCapacityRunV1(head,command,context,policy,newHostCapacityIdV1,signal);
 const submittedMs=sized.queuedSinceMs??Date.now();
 const waiting=createCapacityControlV1(),waitSignal=signal===undefined?waiting.control.signal:AbortSignal.any([waiting.control.signal,signal]),control={...waiting.control,signal:waitSignal};
 try{
  try{if(context.waitForDisk)await context.waitForDisk(waitSignal);else await(await import("../💽️disk/🟦️.ts")).waitForHeavyCommandDiskV1(context.environment,command,{write:writeDiagnosticLineV1,signal:waitSignal,capacityDirectory:directory});}
  catch(error){if(waitSignal.aborted)return 130;throw error;}
  const session=currentAgentSessionV1({environment:context.environment});
  if(hasPhysicalCapacityStoreV1(directory)){
   const nativeArgs:string[]=memory===undefined
    ? ["--operation="+sized.operation,"--jobs="+sized.preferredJobs]
    : ["--memory="+memory,"--cpu="+sized.cpuPerJob,"--operation="+sized.operation];
   if(sized.queuedSinceMs!==undefined)nativeArgs.push("--queued-since="+sized.queuedSinceMs);
   const {runPhysicalCapacityCommandV1}=await import("./🏃️run/🟦️.ts");
   const code=await runPhysicalCapacityCommandV1(directory,{id:sized.id,address:agentSessionAddressV1(session),weight:session.budget.weight,language:resolveHostCapacityLanguageV1(context.environment),
    ...nativeScheduler?{scheduler:{id:randomUUID(),agent:session.agent.id,options:head}}:{}},
    nativeArgs,command,context.environment,context.cwd,waitSignal,context.onChildStart);
   if(code===PREEMPTED_EXIT_V1)writeDiagnosticLineV1(retryAdviceV1(submittedMs));
   return code;
  }
  return await withHostCapacityV1({...context,write:writeDiagnosticLineV1,directory,policy,request:sized,control,session:{address:agentSessionAddressV1(session),weight:session.budget.weight}},async handle=>{
   const environment={...context.environment,...handle.environment,...handle.plan.jobs>0&&sized.perJobMegabytes>0?{SEMIO_BUILD_PARALLEL:String(handle.jobs)}:{}};
   if(memory!==undefined){
    const grant=handle.bypassed?undefined:readLiveHostCapacityReservationV1({...environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory},policy);
    if(grant?.id!==handle.id||grant.retainReservation!==true||grant.reservedMegabytes<memory||grant.cpu<sized.cpuPerJob||operation==="interactive-service"&&(handle.inherited||handle.adopted)){
     throw hostCapacityErrorV1("exactGrantRequired",{minimum:memory,cores:sized.cpuPerJob,reserved:grant?.reservedMegabytes??0,availablecores:grant?.cpu??0},environment);
    }
   }
   waitSignal.throwIfAborted();waiting.dispose();
   context.onChildStart?.();
   const child=spawn(command[0]!,command.slice(1),{windowsHide:true,stdio:"inherit",env:environment,...context.cwd===undefined?{}:{cwd:context.cwd}});
   let stopping:Readonly<{signal:"SIGINT"|"SIGTERM";done:Promise<void>}>|undefined;
   let preempted=false;
   handle.preempted?.addEventListener("abort",()=>{preempted=true;stopping??={signal:"SIGTERM",done:terminateOwnedChildTreeGracefullyV1(child,{initialSignal:"SIGTERM"})};},{once:true});
   const handlers=(["SIGINT","SIGTERM"] as const).map(signal=>[signal,()=>{
    stopping??={signal,done:terminateOwnedChildTreeGracefullyV1(child,{initialSignal:signal})};
   }] as const);
   for(const [name,handler] of handlers)process.on(name,handler);
   let deferred:ReturnType<typeof setImmediate>|undefined;
   const cancel=():void=>{deferred=setImmediate(()=>{stopping??={signal:"SIGTERM",done:terminateOwnedChildTreeGracefullyV1(child,{initialSignal:"SIGTERM"})};});};
   signal?.addEventListener("abort",cancel,{once:true});if(signal?.aborted)cancel();
   try{
    return await new Promise<number>((resolve,reject)=>{
     child.once("error",reject);
     child.once("exit",(code,signal)=>{
      const interrupt=signal==="SIGINT"||signal==="SIGKILL"&&stopping?.signal==="SIGINT";
      if(preempted)writeDiagnosticLineV1(retryAdviceV1(submittedMs));
      resolve(preempted?PREEMPTED_EXIT_V1:waitSignal.aborted?130:code??(signal===null?1:interrupt?130:143));
     });
    });
   }finally{
    try{await stopping?.done;}
    finally{signal?.removeEventListener("abort",cancel);if(deferred!==undefined)clearImmediate(deferred);for(const [name,handler] of handlers)process.removeListener(name,handler);}
   }
  });
 }finally{waiting.dispose();}
}

/** 🛫️ Runs `capacity run` through the single-flight key of every other build (`runSingleFlightCommandV1`: the arguments without presentation flags plus the fingerprint of the working directory), so two agents that script the same command in the same unchanged directory run it once, before any memory is asked for; a gate directory named by the caller is its own world and runs directly. */
async function runShared(args:readonly string[],head:readonly string[],command:readonly string[],context:CapacityCommandContextV1,policy:HostCapacityPolicyV1,directory:string):Promise<number>{
 const{runSingleFlightCommandV1,explicitCapacityMemoryV1,scheduledInvocationEstimateV1}=await import("../../🧭️invocation/🗓️schedule/🟦️.ts"),controller=new AbortController(),forward=():void=>controller.abort();
 process.once("SIGINT",forward);process.once("SIGTERM",forward);
 try{
  const environment=context.environment,native=environment[execution.definitions.Protocol.const.schedulerEnvironment];
  if(native&&native===environment.SEMIO_TOOL_REPO&&command[0]===native&&environment.SEMIO_SCHEDULED_JOB===undefined&&
   !environment[capacitySchema.definitions.Protocol.const.grantEnvironment]&&!environment[capacitySchema.definitions.Protocol.const.handoverEnvironment]&&context.store===undefined&&context.directory===undefined&&
   explicitCapacityMemoryV1(["capacity",...args])!==undefined&&hasPhysicalCapacityStoreV1(directory)){
   return await run(head,command,context,policy,directory,controller.signal,true);
  }
  let prepared:Awaited<ReturnType<typeof prepareCapacityRunV1>>|undefined;
  let estimate:Readonly<{class:string;floorMegabytes:number;limitMegabytes:number}>|undefined;
  if(flag(head,"unit")!==undefined){
   const {newHostCapacityIdV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts");
   const {scheduledEstimateV1}=await import("../../🗓️scheduler/📈️learn/🟦️.ts");
   prepared=await prepareCapacityRunV1(head,command,context,policy,newHostCapacityIdV1,controller.signal);
   estimate=await scheduledInvocationEstimateV1(["capacity",...args],()=>scheduledEstimateV1("phase:compile",512,environment),prepared.memory);
  }
  return await runSingleFlightCommandV1({args:["capacity",...args],cwd:context.cwd??process.cwd(),environment:context.environment,write:writeDiagnosticLineV1,signal:controller.signal,...estimate?{estimate}:{},...context.onChildStart?{onAttached:context.onChildStart}:{},...context.store===undefined?{}:{store:context.store},run:scheduled=>run(head,command,context,policy,directory,scheduled.signal,false,prepared)});}
 catch(error){if(controller.signal.aborted)return 130;throw error;}
 finally{process.off("SIGINT",forward);process.off("SIGTERM",forward);}
}

/** 🚪️ Dispatches `repo capacity status [--json]` and `repo capacity run [--operation=<name>|--memory=<MB> [--cpu=<n>]|--unit=<crate>|<target>|<final|library>] [--jobs=<n>] -- <command…>` (`--unit` asks for the measured peak of the compile unit, never less than `--memory`). */
export async function runCapacityCommandV1(args:readonly string[],context:CapacityCommandContextV1):Promise<number>{
 const boundary=args.indexOf("--"),head=args.slice(1,boundary<0?undefined:boundary),tail=boundary<0?[]:args.slice(boundary+1),policy=context.policy??BUILD_HOST_CAPACITY_POLICY_V1,directory=context.directory??hostCapacityDirectoryV1(context.environment);
 if(args[0]==="status")return status(head,context,policy,directory);
 if(args[0]==="run")return context.directory!==undefined&&context.store===undefined?run(head,tail,context,policy,directory):runShared(args,head,tail,context,policy,directory);
 throw Error("Expected repo capacity status|run");
}
