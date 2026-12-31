import {dirname} from "node:path";
import type {CapacitySettleV1} from "./🏁️settle/🟦️.ts";
import {awaitBlockingStdioExitV1,spawnBlockingStdioV1} from "./🌊️relay/🟦️.ts";
import {describeForeignHostGrantV1,formatHostCapacityV1,hostWaitForCyclesV1,idleHostGrantReportV1,hostCapacityErrorV1,requireHostCapacityV1,resolveHostCapacityLanguageV1,sizeHostRequestV1,hostEnvironmentPriorityV1,type HostCapacityPolicyV1,type HostRequestV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import type {HostCapacityPortsV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {hostCapacityDirectoryV1,readHostCapacityStatusV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {describeHostWaitReportV1,hostWaitReportsV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/⏳️eta/🟦️.ts";
import {readHostEstimateStoreV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1} from "../🎛️control/🟦️.ts";
import {readUnitWaitsV1,unitWaitLinesV1} from "../⏳️unit-waits/🟦️.ts";
import {formatSealedStatusV1,readSealedStatusV1,sealedWorkspaceOfV1} from "../../🏛️sealed/📊️status/🟦️.ts";
import {writeDiagnosticLineV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📤️output/🟦️.ts";
import type {SchedulerStoreV1} from "../../🗓️scheduler/💾️store/🟦️.ts";
import {UNIT_CEILING_POLICY_V1,unitGrantMegabytesV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts";
import {unitLearnedPeakMegabytesV1,type UnitObservationV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🟦️.ts";
import {terminateOwnedChildTreeGracefullyV1} from "../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {LANGUAGE_PROTOCOL_V1,chooseLanguageV1,type OsLanguageListV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";

/** 🔌️ What the capacity command touches: the result writer, environment, directory and policy; tests replace them. The waiting lines of `capacity run` always go to the diagnostic stream. */
export type CapacityCommandContextV1=HostCapacityPortsV1&Readonly<{environment:NodeJS.ProcessEnv;write:(line:string)=>void;directory?:string;workspace?:string|null;killJournalDirectory?:string;policy?:HostCapacityPolicyV1;store?:SchedulerStoreV1;cwd?:string;unitHistory?:()=>Promise<ReadonlyMap<string,readonly UnitObservationV1[]>>;onChildStart?:()=>void;settle?:CapacitySettleV1;waitForDisk?:(signal:AbortSignal)=>Promise<void>;osLanguages?:OsLanguageListV1}>;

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
 const control=createCapacityControlV1(),{readDiskWatermarkStateV1,formatDiskWatermarkStatusV1}=await import("../🧹️disk-watermark/🟦️.ts"),{hostWardenDirectoryV1,readHostWardenStateV1,readHostWardenLastCancelV1,readWardenHandoverStatusV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),{killJournalV1,formatKillJournalV1}=await import("../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts"),{formatHostWardenStatusV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts");
 try{
  const now=context.now??Date.now,warden=readHostWardenStateV1(directory,now()),lastCancel=readHostWardenLastCancelV1(directory,now()),kills=killJournalV1(context.killJournalDirectory,now()),disk=readDiskWatermarkStateV1(hostWardenDirectoryV1(directory),now()),snapshot=await readHostCapacityStatusV1({...context,directory,policy,control:control.control});
  const sessions=agentSessionCapacityRowsV1(snapshot,agentSessionRegistryRootV1(context.environment),context.now===undefined?{}:{now:context.now()});
  const queueReports=hostWaitReportsV1(policy,snapshot.host,snapshot.grants,snapshot.waiters,snapshot.evaluation,now()),cycles=hostWaitForCyclesV1(policy,snapshot.grants,snapshot.waiters,now()),unitWaits=readUnitWaitsV1(directory,now()),sealedRoot=context.workspace===null?undefined:context.workspace??sealedWorkspaceOfV1(context.environment.SEMIO_WORKSPACE_ROOT??context.cwd??process.cwd()),sealed=sealedRoot===undefined?undefined:readSealedStatusV1(sealedRoot,undefined,context.environment);
  if(head.includes("--json")){context.write(JSON.stringify({...snapshot,queue:queueReports,deadlocks:cycles,sealed:sealed??null,lastCancel:lastCancel??null,kills,idleGrants:snapshot.grants.flatMap(grant=>{const report=idleHostGrantReportV1(policy,grant,now());return report===undefined?[]:[{id:grant.id,pid:grant.pid,operation:grant.operation,reservedMegabytes:grant.reservedMegabytes,observedMegabytes:grant.observedMegabytes,ageSeconds:Math.round((now()-grant.admittedAtMs)/1000),...report}];}),warden,wardenHandover:readWardenHandoverStatusV1(directory,warden),disk,sessions,unitWaits,estimates:readHostEstimateStoreV1(directory)},null,2));return 0;}
  const language=resolveHostCapacityLanguageV1(context.environment),host=snapshot.host,waitLines=new Map(queueReports.map(report=>[report.id,describeHostWaitReportV1(language,report)]));
  context.write(formatHostCapacityV1(language,"status",{available:host.availableMegabytes,total:host.totalMegabytes,floor:snapshot.evaluation.floorMegabytes,spare:snapshot.evaluation.headroomMegabytes,pressure:host.pressure,swap:host.swapUsedMegabytes??"n/a",load:host.load??"n/a",files:host.openFiles??"n/a",grants:snapshot.grants.length,waiters:snapshot.waiters.length}));
  if(host.counters==="partial")context.write(formatHostCapacityV1(language,"countersPartial",{platform:host.platform,reason:language==="de"?"Probe fehlgeschlagen":"probe failed"}));
  for(const line of formatHostWardenStatusV1(language,warden,lastCancel,now()))context.write(line);
  for(const line of formatKillJournalV1(language,kills,now()))context.write(line);
  for(const line of formatDiskWatermarkStatusV1(language,disk,now()))context.write(line);
  if(sealed!==undefined)for(const line of formatSealedStatusV1(language,sealed,now()))context.write(line);
  for(const grant of snapshot.grants){if(grant.foreign!==undefined)context.write(formatHostCapacityV1(language,"grantForeign",{id:grant.id,pid:grant.pid>0?grant.pid:"?",reserved:grant.reservedMegabytes,seconds:Math.round((now()-grant.admittedAtMs)/1000),...describeForeignHostGrantV1(language,grant.foreign)}));
  else{const idle=idleHostGrantReportV1(policy,grant,now());context.write(formatHostCapacityV1(language,idle!==undefined?idle.kind==="orphaned"?"grantOrphaned":"grantIdle":grant.lentSinceMs!==undefined?"grantLent":grant.quiet===true?"grantQuiet":"grant",{id:grant.id,operation:grant.operation,jobs:grant.jobs,cpu:grant.cpu,reserved:grant.reservedMegabytes,observed:grant.observedMegabytes??"n/a",pid:grant.pid,idle:Math.round((idle?.idleMilliseconds??0)/1000),charged:idle?.chargedMegabytes??grant.reservedMegabytes,seconds:Math.round((now()-(grant.lentSinceMs??grant.admittedAtMs))/1000)})+(grant.phase===undefined?"":` [${grant.phase}]`));}}
  for(const waiter of snapshot.waiters)context.write(formatHostCapacityV1(language,waiter.upgrade===true?"waiterUpgrade":"waiter",{id:waiter.request.id,operation:waiter.request.operation,jobs:waiter.request.preferredJobs,need:waiter.request.fixedMegabytes+waiter.request.minimumJobs*waiter.request.perJobMegabytes,pid:waiter.pid,seconds:Math.round((now()-waiter.arrivedAtMs)/1000)}));
  for(const waiter of snapshot.waiters){const line=waitLines.get(waiter.request.id);if(line!==undefined)context.write(line);}
  for(const cycle of cycles)context.write(formatHostCapacityV1(language,"deadlockCycle",{waiter:cycle.waiter,parent:cycle.parent,seconds:Math.round(cycle.waitedMilliseconds/1000),need:cycle.needMegabytes,blocked:cycle.blocked.length,charged:cycle.blockedChargedMegabytes,observed:cycle.blockedObservedMegabytes,ids:cycle.blocked.map(grant=>grant.id.slice(0,6)).join(", ")}));
  for(const line of unitWaitLinesV1(language,unitWaits,now()))context.write(line);
  for(const line of renderAgentSessionCapacityV1(sessions,language))context.write(line);
  return 0;
 }finally{control.dispose();}
}

/** 🦀️ The orchestration floor of a command that is a `repo cargo` invocation (`repo` or its path, then `cargo`), from the one source of the cargo grant floor; undefined for any other command. A grant asked below it is refused before the queue, not deep inside the nested door.
 * @see ../🧪️tests/🦀️cargo-scaling/🟦️.ts */
export async function cargoRunFloorV1(command:readonly string[],environment:Readonly<Record<string,string|undefined>>,policy:HostCapacityPolicyV1):Promise<Readonly<{floor:number;lineage:string}>|undefined>{
 const name=(command[0]??"").split(/[\\/]/u).pop()??"";
 if(!/^repo(?:\.exe)?$/u.test(name)||command[1]!=="cargo")return undefined;
 try{
  const [{buildCapacityAskV1},{parseBuildInvocationV1},{cargoGrantFloorV1}]=await Promise.all([import("../🟦️.ts"),import("../../🧭️invocation/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts")]);
  const ask=buildCapacityAskV1(parseBuildInvocationV1(command.slice(1),environment).args,environment,policy);
  if(ask===undefined||ask.operation!=="cargo")return undefined;
  const fixed=policy.operations.find(row=>row.name==="cargo")?.fixedMegabytes??0;
  return Object.freeze({floor:cargoGrantFloorV1(fixed,hostCapacityDirectoryV1(environment),ask.lineage),lineage:ask.lineage[ask.lineage.length-1]!});
 }catch{return undefined;}
}

/** 📏 Prepares the actual public run request before a gate can own it. */
export async function prepareCapacityRunV1(head:readonly string[],command:readonly string[],context:Pick<CapacityCommandContextV1,"environment"|"unitHistory">,policy:HostCapacityPolicyV1,makeId:()=>string,signal?:AbortSignal){
 if(command.length===0)throw refuseBuildV1("failed","host-capacity.capacity-run-requires-a-command-after");
 const spec=flag(head,"unit"),unit=unitSpec(spec),asked=positive(flag(head,"memory"),"memory"),cpu=positive(flag(head,"cpu"),"cpu"),jobs=positive(flag(head,"jobs"),"jobs"),operation=flag(head,"operation")??"command";
 if(operation==="interactive-service"&&asked===undefined)throw refuseBuildV1("failed","host-capacity.interactive-service-requires-memory");
 let peak:number|undefined;
 if(unit&&spec!==undefined){
  if(context.unitHistory)peak=unitLearnedPeakMegabytesV1(await context.unitHistory(),unit);
 }
 const memory=unit===undefined?asked:compileUnitReservationV1(unit,asked,peak);
 if(memory!==undefined&&operation!=="interactive-service"){
  const need=await cargoRunFloorV1(command,context.environment,policy);
  if(need!==undefined&&memory<need.floor)throw hostCapacityErrorV1("cargoGrantBelowFloor",{minimum:need.floor,asked:memory,class:need.lineage},context.environment);
 }
 const sized:HostRequestV1|undefined=memory!==undefined?requireHostCapacityV1<HostRequestV1>("Request",{id:makeId(),operation:operation==="interactive-service"?operation:"command",priority:operation==="interactive-service"?"interactive":hostEnvironmentPriorityV1(context.environment)??"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,minimumMegabytes:memory,perJobMegabytes:memory,cpuPerJob:cpu??1,retainReservation:true}):sizeHostRequestV1(policy,{id:makeId(),operation,environment:context.environment,...jobs!==undefined?{preferredJobs:jobs}:{}});
 if(!sized)throw refuseBuildV1("invalid","host-capacity.unknown-capacity-operation",{operation:String(operation)});
 const queuedSinceMs=queuedSinceOfV1(head,Date.now()),named=flag(head,"class");
 if(named!==undefined&&!(["interactive","batch","speculative"] as readonly string[]).includes(named))throw refuseBuildV1("invalid","host-capacity.unknown-capacity-class",{class:named});
 const elastic=head.includes("--elastic");
 if(elastic&&(named!=="speculative"||operation!=="command"||asked===undefined||unit!==undefined||sized.priority==="lent"))throw Error("Elastic capacity requires an explicit speculative command memory reservation / Elastische Kapazität erfordert eine ausdrückliche spekulative Speicherzusage für einen Befehl.");
 const declared:HostRequestV1={...sized,...named===undefined||sized.priority==="lent"?{}:{priority:named as HostRequestV1["priority"]},...head.includes("--pausable")?{pausable:true}:{},...elastic?{elastic:true}:{},...queuedSinceMs===undefined?{}:{queuedSinceMs}};
 return {memory,operation,request:declared};
}

/** 🔁️ The line a preempted run prints so that the caller runs the same command again with its original submission time and keeps its place in the line. */
export function retryAdviceV1(submittedMs:number):string{return `capacity-retry --queued-since=${submittedMs} / erneut mit --queued-since=${submittedMs} starten, die Warteposition bleibt erhalten`;}

/** 🏁️ The exit status of a run: once a stop was asked for, the stop decides it (130 for SIGINT, else 143) whatever status the child ends with, so a stopped step whose child ends normally never reads as a success; else the status of the child, or the one of the signal that ended it. The twin of `Settlement::Stopped` of the native run.
 * @see ../🧪️tests/🛑️cancellation/🟦️.ts
 * @see ../../../../../../../🔨️modules/🏃️process/🪓️termination/🎟️admitted/🦀️.rs */
export const stoppedRunExitV1=(stopped:"SIGINT"|"SIGTERM"|undefined,code:number|null,by:NodeJS.Signals|null):number=>stopped!==undefined?stopped==="SIGINT"?130:143:code??(by===null?1:by==="SIGINT"?130:143);

/** ▶️ Runs any command under an in-process capacity grant of a directory the TS gate owns; a directory with the native physical store is served by the `repo` binary (`🏃️run/supervisor.rs`) and refused here by `requireDirectoryCapacityWriterV1`. */
async function run(head:readonly string[],command:readonly string[],context:CapacityCommandContextV1,policy:HostCapacityPolicyV1,directory:string,signal?:AbortSignal,prepared?:Awaited<ReturnType<typeof prepareCapacityRunV1>>):Promise<number>{
 if(command.length===0)throw refuseBuildV1("failed","host-capacity.capacity-run-requires-a-command-after");
 const {agentSessionAddressV1,currentAgentSessionV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts");
 const {newHostCapacityIdV1,readLiveHostCapacityReservationV1,withHostCapacityV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts");
 const {memory,operation,request:sized}=prepared??await prepareCapacityRunV1(head,command,context,policy,newHostCapacityIdV1,signal);
 const submittedMs=sized.queuedSinceMs??Date.now();
 const waiting=createCapacityControlV1(),waitSignal=signal===undefined?waiting.control.signal:AbortSignal.any([waiting.control.signal,signal]),control={...waiting.control,signal:waitSignal};
 try{
  try{if(context.waitForDisk)await context.waitForDisk(waitSignal);else await(await import("../💽️disk/🟦️.ts")).waitForHeavyCommandDiskV1(context.environment,command,{write:writeDiagnosticLineV1,signal:waitSignal,capacityDirectory:directory});}
  catch(error){if(waitSignal.aborted)return 130;throw error;}
  const session=currentAgentSessionV1({environment:context.environment});
  return await withHostCapacityV1({...context,step:"run",write:writeDiagnosticLineV1,directory,policy,request:sized,control,session:{address:agentSessionAddressV1(session),weight:session.budget.weight}},async handle=>{
   const environment={...context.environment,...handle.environment,...handle.plan.jobs>0&&sized.perJobMegabytes>0?{SEMIO_BUILD_PARALLEL:String(handle.jobs)}:{}};
   if(memory!==undefined){
    const grant=handle.bypassed?undefined:readLiveHostCapacityReservationV1({...environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory},policy);
    if(grant?.id!==handle.id||grant.retainReservation!==true||grant.reservedMegabytes<memory||grant.cpu<sized.cpuPerJob||operation==="interactive-service"&&(handle.inherited||handle.adopted)){
     throw hostCapacityErrorV1("exactGrantRequired",{minimum:memory,cores:sized.cpuPerJob,reserved:grant?.reservedMegabytes??0,availablecores:grant?.cpu??0},environment);
    }
   }
   waitSignal.throwIfAborted();waiting.dispose();
   context.onChildStart?.();
   context.settle?.started();
   const child=spawnBlockingStdioV1(command[0]!,command.slice(1),{windowsHide:true,env:environment,...context.cwd===undefined?{}:{cwd:context.cwd}});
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
    const {code,signal:by}=await awaitBlockingStdioExitV1(child);
    if(preempted)writeDiagnosticLineV1(retryAdviceV1(submittedMs));
    const status=preempted?PREEMPTED_EXIT_V1:waitSignal.aborted?130:stoppedRunExitV1(stopping?.signal,code,by);
    context.settle?.exited(status);
    return status;
   }finally{
    try{await stopping?.done;}
    finally{signal?.removeEventListener("abort",cancel);if(deferred!==undefined)clearImmediate(deferred);for(const [name,handler] of handlers)process.removeListener(name,handler);}
   }
  });
 }finally{waiting.dispose();}
}

/** 🙈️ The caller of `capacity run` says with this variable (`on`) that nobody may join the run, for example because it works on a copy of its own: the run then reads no fingerprint of its inputs and books nothing for it. The command itself never sees the variable, so what it starts can be joined as ever. */
export const PRIVATE_CAPACITY_RUN_V1="SEMIO_CAPACITY_RUN_PRIVATE";

/** 🛫️ Runs `capacity run` through the shared invocation scheduler after a bounded input-observation grant, which a private run ({@link PRIVATE_CAPACITY_RUN_V1}) goes without. A standalone gate directory uses the direct route. */
async function runShared(args:readonly string[],head:readonly string[],command:readonly string[],given:CapacityCommandContextV1,policy:HostCapacityPolicyV1,directory:string):Promise<number>{
 const{runSingleFlightCommandV1,explicitCapacityMemoryV1,scheduledInvocationEstimateV1}=await import("../../🧭️invocation/🗓️schedule/🟦️.ts"),controller=new AbortController(),forward=():void=>controller.abort();
 process.once("SIGINT",forward);process.once("SIGTERM",forward);
 try{
  const{[PRIVATE_CAPACITY_RUN_V1]:asked,...environment}=given.environment,context:CapacityCommandContextV1={...given,environment};
  const {withCommandFingerprintCapacityV1}=await import("../🟦️.ts");
  let prepared:Awaited<ReturnType<typeof prepareCapacityRunV1>>|undefined;
  let estimate:Readonly<{class:string;floorMegabytes:number;limitMegabytes:number}>|undefined;
  if(flag(head,"unit")!==undefined){
   const {newHostCapacityIdV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts");
   const {scheduledEstimateV1}=await import("../../🗓️scheduler/📈️learn/🟦️.ts");
   prepared=await prepareCapacityRunV1(head,command,context,policy,newHostCapacityIdV1,controller.signal);
   estimate=await scheduledInvocationEstimateV1(["capacity",...args],()=>scheduledEstimateV1("phase:compile",512,environment),prepared.memory);
  }
  return await runSingleFlightCommandV1({args:["capacity",...args],cwd:context.cwd??process.cwd(),environment,write:writeDiagnosticLineV1,signal:controller.signal,joinable:asked!=="on",...estimate?{estimate}:{},...context.onChildStart?{onAttached:context.onChildStart}:{},...context.store===undefined?{}:{store:context.store},
   fingerprintCapacity:(input,read)=>withCommandFingerprintCapacityV1({...context,...input,policy,directory},read),
   run:async scheduled=>{const status=await run(head,command,context,policy,directory,scheduled.signal,prepared);context.settle?.recording(status);return status;}});}
 catch(error){if(controller.signal.aborted)return 130;throw error;}
 finally{process.off("SIGINT",forward);process.off("SIGTERM",forward);}
}

/** 🍽️ Dispatches `repo capacity serve` (the build of the grant of this process is over and it only serves: from then on the ledger charges what it holds) and `repo capacity rebuild` (takes the build memory back before a rebuild starts; waits in the fair queue until the host carries it, cancellable). The grant is the one of `SEMIO_HOST_CAPACITY_GRANT`, answered through the markers of `hostGrantControlPathV1` that its holder consumes.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts */
async function control(kind:"serve"|"rebuild",context:CapacityCommandContextV1,directory:string,signal?:AbortSignal):Promise<number>{
 const {hostGrantControlPathV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts");
 const id=context.environment["SEMIO_HOST_CAPACITY_GRANT"];
 if(id===undefined||id==="")throw refuseBuildV1("failed","host-capacity.capacity-control-requires-a-grant");
 const path=hostGrantControlPathV1(directory,id,kind),{mkdirSync,writeFileSync,existsSync}=await import("node:fs");
 mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"");
 if(kind==="serve"){context.write(JSON.stringify({kind,grant:id}));return 0;}
 while(existsSync(path)){
  if(signal?.aborted){try{(await import("node:fs")).unlinkSync(path);}catch{}return 130;}
  await new Promise(done=>setTimeout(done,100));
 }
 context.write(JSON.stringify({kind,grant:id}));return 0;
}

/** 🚪️ Dispatches `repo capacity status [--json]`, `repo capacity serve`, `repo capacity rebuild` and `repo capacity run [--operation=<name>|--memory=<MB> [--cpu=<n>]|--unit=<crate>|<target>|<final|library>] [--jobs=<n>] [--class=<interactive|batch|speculative>] [--pausable] -- <command…>` (`--unit` asks for the measured peak of the compile unit, never less than `--memory`; `--pausable` lets a speculative run be stopped with SIGSTOP instead of cancelled). */
export async function runCapacityCommandV1(args:readonly string[],given:CapacityCommandContextV1):Promise<number>{
 const boundary=args.indexOf("--"),head=args.slice(1,boundary<0?undefined:boundary),tail=boundary<0?[]:args.slice(boundary+1);
 if(args[0]==="status"&&(head.includes("--pressure-history")||head.includes("--summary")||head.includes("--charges"))){
  given.write(JSON.stringify({version:1,state:"native-unavailable"}));
  return 2;
 }
 const languages=["en","de"] as const,choice=chooseLanguageV1(languages,head,given.environment,given.osLanguages);
 if("refusal" in choice)throw refuseBuildV1("usage","host-capacity.language-required",{choice:languages.join("|")});
 const context=choice.source===LANGUAGE_PROTOCOL_V1.flag?{...given,environment:{...given.environment,[LANGUAGE_PROTOCOL_V1.explicitVariable]:choice.language}}:given,policy=context.policy??BUILD_HOST_CAPACITY_POLICY_V1,directory=context.directory??hostCapacityDirectoryV1(context.environment);
 if(args[0]==="status")return status(head,context,policy,directory);
 if(args[0]==="serve"||args[0]==="rebuild")return control(args[0],context,directory);
 if(args[0]==="run"){
  const status=await(context.directory!==undefined&&context.store===undefined?run(head,tail,context,policy,directory):runShared(args,head,tail,context,policy,directory));
  context.settle?.returned(status);
  return status;
 }
 throw refuseBuildV1("invalid","host-capacity.expected-repo-capacity-status-run");
}
