import {isDeepStrictEqual} from "node:util";
import {recoveryCapacityOperationV1} from "./🛡️recovery-class/🟦️.ts";
import type {HostQueuePortV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🟦️.ts";
import {systemAncestryV1} from "../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import {growthParentBorrowableV1,holdPhysicalGrowthV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-worker/🟦️.ts";
import buildPolicy from "../🔣️policy.json" with {type:"json"};
import capacitySchema from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import {type HostScheduleV1,realHostScheduleV1,measuredHostPeakV1,recordHostOutcomeV1,hostGrowthLabelV1,hostRunAfterNeedV1,declareHostCapacityNeedV1,hostCapacityErrorV1,readLiveHostGrantV1,adoptUpgradedHostPlanV1,attachHostCapacityProcessV1,currentHostProbeV1,observeTreeMegabytesV1,readHostSampleV1,wholeHostProbeV1,hostClassBoundV1,hostTaughtFixedMegabytesV1,hostOutgrownPeakV1,hostClassCeilingV1,hostLearnCeilingV1,hostProfileV1,createHostPhaseResizerV1,estimateHostPhasesV1,forecastHostQuietV1,formatHostCapacityV1,hostCapacityDirectoryV1,hostEstimateLineageV1,hostFloorMegabytesV1,hostRebuildSlotsV1,hostRequestPriorityV1,hostEnvironmentPriorityV1,learnableHostRunV1,newHostCapacityIdV1,quietHostRequestV1,sizeHostNeedV1,readHostEstimateStoreV1,recordHostForecastV1,recordHostPhasesV1,requestHostCapacityUpgradeV1,requestHostRebuildCapacityV1,resolveHostCapacityLanguageV1,sizeHostRequestV1,updateHostEstimateStoreV1,withHostCapacityV1,type HostActionKindV1,type HostRunV1,type HostCapacityHandleV1,type HostCapacityPolicyV1,type HostCapacityPortsV1,type HostRequestV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {SCHEDULER_POLICY_V1,schedulerTextV1} from "../🗓️scheduler/🟦️.ts";
import {ownedRequesterEnvironmentV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {HostUpgradeOutcomeV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {readdirSync,readFileSync} from "node:fs";
import {storeGateV1} from "../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {join} from "node:path";
import {totalmem} from "node:os";
import {hostAvailableBytesV1,hostInteractiveReserveMegabytesV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import type {GrantGrowthPortV1,GrowthHostV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import admissionPolicy from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json" with {type:"json"};
const GROWTH_POLICY_V1=admissionPolicy.definitions.Policy.const.growth;
import {readLiveHostCapacityReservationV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {leasePriorityClassV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/📈️standing/⚖️priority/🟦️.ts";
import {availableParallelism} from "node:os";
import {boundCargoRequestV1,cargoUnitlessPeakV1,cargoAdmittedFloorV1,cargoGrantCheckFloorV1,cargoGrantFloorV1,cargoLockCommandV1,cargoSubcommandV1,CARGO_GRANT_POLICY_V1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {agentSessionAddressV1,currentAgentSessionV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import {currentWorkerHostV1,planWorkersV1,readWorkerPolicyV1,workerActionKindV1} from "../👷️workers/🟦️.ts";
import dashboardInstallation from "../../⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation/🧬️schema/🔣️.json" with {type:"json"};
import residentServers from "./🛰️resident-servers/🔣️.json" with { type: "json" };
import {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1,refuseCapacityV1} from "./🎛️control/🟦️.ts";
import {grantJobLimitV1,learnedRunAfterOutcomeV1} from "../🧱️job-limits/🎫️admission/🟦️.ts";
import type {JobLimitPolicyV1,JobOutcomeV1} from "../🧱️job-limits/🟦️.ts";
import {NESTED_EXTENSION_POLICY_V1,nestedExtensionPlanV1} from "./🪆️nested-extension/🟦️.ts";
import {excludedPhaseClassesV1,PLANNED_COMMANDS_V1} from "./🎯️planned-commands/🟦️.ts";
import {buildCommandAdmissionV1} from "./🛂️admission/🟦️.ts";
import recoverySchema from "./🧹️disk-recovery/🧬️schema/🔣️.json" with {type:"json"};
import {residentServerNoticeV1} from "./🛰️resident-servers/🟦️.ts";
import {sealedCurrentReadV1} from "../🕸️graph/🚦️current/🟦️.ts";
export {sealedCurrentReadV1} from "../🕸️graph/🚦️current/🟦️.ts";
import {followAbort,withDeadline} from "../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseBuildV1 } from "../📖️texts/🟦️.ts";
import {reprieveScriptProcessTerminationsV1} from "../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";

export {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1} from "./🎛️control/🟦️.ts";

/** 🅿️ Whether a grant should stay parked for the replacement process when its body failed: only while an outermost restart wrapper is open and the failure is one a fresh process cures; loaded when a body fails, never at startup. */
export async function parkGrantForRestartV1(error:unknown):Promise<boolean>{
 if(!(await import("../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts")).restartExpectedV1())return false;
 return(await import("../🧷️format-stamps/🟨️.mjs")).staleImplementationOfV1(error)!==undefined;
}


/** 🧭️ What an invocation asks the host for: the gated operation, the jobs it would like, the action kinds it will run and the classes its measured size is learned under, from general to specific. */
export type BuildCapacityAskV1=Readonly<{operation:string;preferredJobs:number;kinds:readonly HostActionKindV1[];targets:readonly string[];lineage:readonly string[]}>;

/** 🔎️ Reads the last value of one option before the argument separator. */
function option(args:readonly string[],name:string,short?:string):string|undefined{
 let last:string|undefined;
 for(let index=0;index<args.length&&args[index]!=="--";index++){
  const argument=args[index]!;
  if(argument===`--${name}`||short!==undefined&&argument===`-${short}`){const value=args[index+1];if(value!==undefined&&!value.startsWith("-")){last=value;index++;}}
  else if(argument.startsWith(`--${name}=`)||short!==undefined&&argument.startsWith(`-${short}=`))last=argument.slice(argument.indexOf("=")+1);
 }
 return last;
}

/** 🏷️ Classifies the targets an invocation names into action kinds by the worker pool's rules. */
function requestedTargets(args:readonly string[]):string[]{
 const named=args[0]==="run"?[args[1]?.split(":")[1]]:(option(args,"targets","t")??option(args,"target")??"").split(",");
 return named.filter((target):target is string=>typeof target==="string"&&target.length>0);
}
function requestedKinds(targets:readonly string[]):HostActionKindV1[]{
 const worker=readWorkerPolicyV1((buildPolicy as unknown as {workers:unknown}).workers);
 return targets.map(target=>workerActionKindV1(worker,target,false));
}

/** 🪜️ Names the classes of one invocation: its operation, then its kinds, then the most specific thing it names (the target of `run`, the targets of the others, the cargo subcommand and package); a part never holds white space and never exceeds 120 characters. */
export function buildCapacityLineageV1(args:readonly string[],kinds:readonly HostActionKindV1[]):readonly string[]{
 const command=args[0]!,boundary=args.indexOf("--"),head=args.slice(1,boundary<0?undefined:boundary),tail=boundary<0?[]:args.slice(boundary+1),clean=(text:string)=>text.replace(/\s+/gu,"_").slice(0,120);
 const kind=[...new Set(kinds)].sort().join("+"),specific=command==="cargo"?[cargoSubcommandV1(tail)??"",...(()=>{const index=tail.findIndex(argument=>argument==="-p"||argument==="--package");return index<0||tail[index+1]===undefined?[]:[tail[index+1]!];})()]:command==="run"?[head[0]??""]:[option(args,"targets","t")??option(args,"target")??head[0]??""];
 return hostEstimateLineageV1(command,...(command==="cargo"?[]:[clean(kind)]),...specific.map(clean));
}

/** 🪶️ Whether a `cargo` invocation only produces or refreshes a lockfile (`update`, `generate-lockfile`): it resolves the manifests and compiles nothing, holds no build directory and takes a few dozen megabytes, so it asks the machine-wide gate for nothing and never queues behind compiles that fill the host; the subcommand is read after Cargo global options by the same rule as the capacity lineage.
 * @see ./🧪️tests/🪶️light-cargo/🟦️.ts */
export function lightCargoResolutionV1(args:readonly string[]):boolean{
 if(args[0]!=="cargo")return false;
 const boundary=args.indexOf("--");
 return boundary>=0&&cargoLockCommandV1(args.slice(boundary+1));
}

/** 🎯️ Reads which operation, how many jobs and which kinds an already tool-stripped argument list asks for; answers undefined for light commands. */
export function buildCapacityAskV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>,policy:HostCapacityPolicyV1=BUILD_HOST_CAPACITY_POLICY_V1,planOnly?:boolean,admitDeferred=false):BuildCapacityAskV1|undefined{
 const command=buildCommandAdmissionV1(args)?.operation??args[0];
 if(command===undefined||!policy.operations.some(row=>row.name===command))return undefined;
 const head=args.slice(0,args.indexOf("--")<0?undefined:args.indexOf("--"));
 if(head.some(argument=>argument==="--help"||argument==="-h"))return undefined;
 if(!admitDeferred&&sealedCurrentReadV1(head,environment)||lightCargoResolutionV1(args))return undefined;
 const requested=command==="cargo"?option(head,"parallelism"):option(head,"parallel"),fromEnvironment=command==="cargo"?undefined:environment.SEMIO_BUILD_PARALLEL,parsed=Number(requested??fromEnvironment);
 const preferred=Number.isSafeInteger(parsed)&&parsed>0?parsed:command==="cargo"?availableParallelism():planWorkersV1(readWorkerPolicyV1((buildPolicy as unknown as {workers:unknown}).workers),currentWorkerHostV1()).localJobs;
 const targets=command==="cargo"?[]:requestedTargets(head),dry=command!=="cargo"&&(planOnly??head.some(argument=>argument==="--dry-run"||argument==="--graph"||argument.startsWith("--graph="))),kinds=dry?[]:requestedKinds(targets);
 return Object.freeze({operation:command,preferredJobs:dry?1:preferred,kinds:Object.freeze(kinds),targets:Object.freeze(targets),lineage:dry?buildCapacityLineageV1(args,kinds).map(name=>name+":dry"):buildCapacityLineageV1(args,kinds)});
}

/** 🎟️ How many graph computers the compute slots of a rebuild may run at once on this host: what the rebuild measurably took on earlier runs against the memory above the floor (the prior until it has learned), within the authored bounds; a store that cannot be read answers with the prior. */
export function buildRebuildSlotsV1(environment:Readonly<Record<string,string|undefined>>,ports:Readonly<{directory?:string;policy?:HostCapacityPolicyV1;now?:()=>number;totalMegabytes?:number}>={}):number{
 const policy=ports.policy??BUILD_HOST_CAPACITY_POLICY_V1,total=ports.totalMegabytes??hostProfileV1(environment).totalMegabytes;
 return hostRebuildSlotsV1(policy,readHostEstimateStoreV1(ports.directory??hostCapacityDirectoryV1(environment)),total,hostFloorMegabytesV1(policy,{totalMegabytes:total}),(ports.now??Date.now)());
}

/** ⏳️ Whether an invocation asks for its capacity later, from the work that needs it: `dependencies ensure` answers from the dependency receipt and requests a grant only for the real synchronisation, so a fresh receipt never queues. */
export function buildCapacityDeferredV1(args:readonly string[]):boolean{return args[0]==="dependencies"&&args[1]==="ensure";}

/** 🖥️ Whether an invocation only hands the terminal to the installed dashboard (`run`, `daemon`, `preferences`): it builds nothing, so it asks for no capacity and a busy host never delays the control plane; a stale or missing installation compiles the dashboard crate in this process. */
export async function nativeDashboardLaunchV1(args:readonly string[]):Promise<boolean>{
 if(args[0]!=="run"||!args[1]?.startsWith(dashboardInstallation.definitions.PackageOwner.const.project+":"))return false;
 return (await import("../../⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts")).dashboardInvocation(args)!==undefined;
}

/** ✍️ Rewrites the parallelism option of an invocation to the granted jobs so a tool can never exceed its grant. */
export function grantedBuildArgumentsV1(args:readonly string[],operation:string,jobs:number):string[]{
 const name=operation==="cargo"?"--parallelism":"--parallel",boundary=args.indexOf("--"),head=args.slice(0,boundary<0?undefined:boundary),tail=boundary<0?[]:args.slice(boundary),kept:string[]=[];
 for(let index=0;index<head.length;index++){const argument=head[index]!;if(argument===name){index++;continue;}if(argument.startsWith(name+"="))continue;kept.push(argument);}
 return [...kept,`${name}=${jobs}`,...tail];
}

/** 🔼️ Says that work has to run now and returns when the run may start it: under a quiet forecast grant (a run expected to execute nothing, which holds only a small reservation) it grows the reservation into the full request in the fair queue, with progress lines and cancellation through the control (an abort signal or a lease control); under a full grant it only records that the run executed, and without a grant (the gate is off, a light command) it returns at once. The executors of a build tool call it before the first thing that is not a pure replay of earlier results (the planner, a graph rebuild, the birth of every Bazel action that really runs, whose width then follows the jobs the grant holds), in the holder's process or in any process that inherits the grant; work that no executor announces grows the grant once the run's tree outgrows the quiet reservation, without pausing it.  When the growth was partial (the free memory carries fewer jobs), the plan of the calling process shrinks to the granted jobs before it returns, so the build tool started afterwards plans with them.*/
export async function upgradeBuildCapacityV1(control?:AbortSignal|ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env,reuse?:()=>Promise<boolean>):Promise<HostUpgradeOutcomeV1>{
 if(environment["SEMIO_HOST_CAPACITY_GRANT"]===undefined)return "absent";
 const waiting=control===undefined?createCapacityControlV1():undefined,wait:ResourceLeaseControl=waiting?.control??(control instanceof AbortSignal?Object.freeze({signal:control,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))}):control as ResourceLeaseControl);
 try{const outcome=await requestHostCapacityUpgradeV1(environment,wait,reuse===undefined?undefined:{reuse});if(outcome==="held"||outcome==="upgraded")adoptUpgradedHostPlanV1(environment as Record<string,string|undefined>);return outcome;}finally{waiting?.dispose();}
}


/** 🚦️ Gives a run that was planned by the host service the capacity it executes with, once its plan is in and the scheduler lets it start: the run waited for planning and graph derivation under a small grant (so it never held execution memory while it only waited, and never starved the graph worker it waits for), here the grant grows into the full request in the fair queue and the plan of the environment follows the granted jobs, which the nested invocation turns into its arguments; a run under no grant or under a full grant waits for nothing. */
export async function admitPlannedBuildCapacityV1(control?:AbortSignal|ResourceLeaseControl,environment:NodeJS.ProcessEnv=process.env):Promise<void>{await upgradeBuildCapacityV1(control,environment);}

/** 🧰️ Restores ordinary capacity before a planner may prepare selected Cargo descriptors. */
export async function requirePlannerCompilationCapacityV1(control:ResourceLeaseControl,environment:NodeJS.ProcessEnv=process.env):Promise<void>{
 const id=environment.SEMIO_HOST_CAPACITY_GRANT;
 if(id===undefined)return;
 const grant=readLiveHostGrantV1(environment,id,BUILD_HOST_CAPACITY_POLICY_V1);
 if(grant===undefined)throw refuseCapacityV1("refused","planner-compilation-grant");
 if(grant.operation!=="task-plan")return;
 const outcome=await upgradeBuildCapacityV1(control,environment);
 const live=readLiveHostGrantV1(environment,id,BUILD_HOST_CAPACITY_POLICY_V1);
 if((outcome!=="held"&&outcome!=="upgraded")||live?.wantedMegabytes===undefined||live.reservedMegabytes<live.wantedMegabytes)throw refuseCapacityV1("refused","planner-compilation-grant");
}

/** 📐️ Sizes the verified graph consumer for parsing, selection and pinning, falling back above the authored quiet ceiling. */
function taskPlanMegabytesV1(bytes:number|undefined,policy:HostCapacityPolicyV1):number|undefined{
 if(bytes===undefined||!Number.isSafeInteger(bytes)||bytes<=0)return undefined;
 const memory=policy.estimates.quietReferenceMegabytes+Math.ceil(bytes*12/1048576);
 return memory<=policy.estimates.quietMaximumMegabytes?memory:undefined;
}

/** 🏊️ Asks the machine-wide gate for the worker processes of the graph inference farm beside the grant the invocation already holds (the request names that grant as its `holder`: the workers are admitted inside the unused part of its reservation while it ramps up, charged to it and not to the host, see `lendHostHoldersV1`), priced by what a worker holds (`megabytes` each, no fixed block of a run, any grant of one worker starts the farm; a request priced like a compile run needed 3584 MB for one worker and waited for ever on a host with less spare memory): an elastic request of the invocation's agent session (the first one of a farm is `essential`: admitted with one worker whatever the free memory says, the floor applies to the additional workers) (decided after every other request, it never makes another run wait and never becomes a barrier, because the farm infers in the parent without it), answered when the gate admits it, never given up on a timer; its grant observes nothing of its own, since its workers are descendants of the run whose grant already observes them. `granted` resolves with the jobs and the megabytes each of them may hold (undefined when the wait was cancelled); `release` cancels a wait or gives the grant back, and the grant is held until then. A gate that is off grants every preferred job. */
export function requestBuildFarmCapacityV1(input:HostCapacityPortsV1&Readonly<{preferredJobs:number;essential?:boolean;megabytes?:number;environment?:NodeJS.ProcessEnv;directory?:string;policy?:HostCapacityPolicyV1;write?:(line:string)=>void;signal?:AbortSignal}>):Readonly<{granted:Promise<Readonly<{jobs:number;megabytes:number}>|undefined>;release:()=>void}>{
 const policy=input.policy??BUILD_HOST_CAPACITY_POLICY_V1,environment:NodeJS.ProcessEnv={...(input.environment??process.env)},holder=environment["SEMIO_HOST_CAPACITY_GRANT"];
 delete environment["SEMIO_HOST_CAPACITY_GRANT"];delete environment["SEMIO_HOST_CAPACITY_PLAN"];
 const megabytes=Math.max(1,Math.ceil(input.megabytes??policy.kinds.script.megabytes)),request:HostRequestV1=Object.freeze({id:newHostCapacityIdV1(),operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:Math.max(1,Math.min(input.preferredJobs,1024)),fixedMegabytes:0,perJobMegabytes:megabytes,cpuPerJob:1,elastic:true,...input.essential===true?{essential:true}:{},label:"graph-farm",...holder!==undefined&&/^[A-Za-z0-9_-]{8,32}$/u.test(holder)?{holder}:{}}),session=currentAgentSessionV1({environment});
 if(!policy.enabled||environment["SEMIO_HOST_CAPACITY"]==="off")return Object.freeze({granted:Promise.resolve(Object.freeze({jobs:input.preferredJobs,megabytes})),release:()=>{}});
 const controller=new AbortController(),control:ResourceLeaseControl=Object.freeze({signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))});
 let release=()=>{},admitted=false;const held=new Promise<void>(done=>{release=done;});
 const cancel=()=>{input.signal?.removeEventListener("abort",cancel);if(!admitted)controller.abort(refuseCapacityV1("cancelled","farm-wait-cancelled"));release();};
 if(input.signal){if(input.signal.aborted)cancel();else input.signal.addEventListener("abort",cancel,{once:true});}
 const granted=new Promise<Readonly<{jobs:number;megabytes:number}>|undefined>(accept=>{
  withHostCapacityV1({...holder===undefined?{}:{observe:()=>Promise.resolve(0)},...input,directory:input.directory??hostCapacityDirectoryV1(environment),policy,request,control,environment,session:{address:agentSessionAddressV1(session),weight:session.budget.weight}},async handle=>{admitted=true;accept(Object.freeze({jobs:handle.jobs,megabytes:Math.floor(handle.plan.memoryMegabytes/Math.max(1,handle.jobs))||megabytes}));await held;}).then(()=>accept(undefined),()=>accept(undefined));
 });
 return Object.freeze({granted,release:cancel});
}

/** 🚪️ Gives a root command (`repo ./📜️script.ts dev playground ...`, its descriptor emitter prerequisite and the cargo and tool children it starts) a grant of the machine-wide gate for its whole life, like `repo run` has one, so no child of it is a tree without a grant that the warden may end for lacking one: a command that already runs under a grant (the inherited grant variable) or a host with the gate off asks for nothing. Answers the promise of the admission and the release. Foreground callers can require propagation of an admission failure. A retained admitted grant stays charged on cancellation until its owner explicitly releases it after cleanup; cancellation before admission still ends the wait. With `quietMegabytes` below `megabytes` the command is admitted quiet at that size and holds `megabytes` as the full request it grows into once any process of it asks for the upgrade (`upgradeBuildCapacityV1`) or its tree outgrows the quiet reservation; `learn` hears the finished run, `executed` telling whether it had to grow.
 * @see ../🌡️host-capacity/🟦️.ts `reserveRootCommandCapacityV1` and the warden rule `unadmittedWardenRootsV1` */
export function reserveRootCommandCapacityV1(input:HostCapacityPortsV1&Readonly<{label:string;megabytes?:number;priority?:HostRequestV1["priority"];environment?:NodeJS.ProcessEnv;directory?:string;policy?:HostCapacityPolicyV1;write?:(line:string)=>void;signal?:AbortSignal;requireAdmission?:boolean;retainReservation?:boolean;service?:boolean;quietMegabytes?:number;learn?:(run:HostRunV1)=>void|Promise<void>}>):Readonly<{granted:Promise<Readonly<{jobs:number;megabytes:number;environment?:Readonly<Record<string,string>>}>|undefined>;release:()=>void;ended:()=>Promise<void>;serve:()=>Promise<boolean>;rebuild:(signal?:AbortSignal)=>Promise<boolean>}>{
 const policy=input.policy??BUILD_HOST_CAPACITY_POLICY_V1,environment:NodeJS.ProcessEnv=input.service===true?ownedRequesterEnvironmentV1(input.environment??process.env):{...(input.environment??process.env)},inherited=environment["SEMIO_HOST_CAPACITY_GRANT"]!==undefined;
 
 const megabytes=Math.max(1,Math.ceil(input.megabytes??policy.kinds.script.megabytes)),existing=input.retainReservation===true?readLiveHostCapacityReservationV1({...environment,...input.directory===undefined?{}:{SEMIO_HOST_CAPACITY_DIRECTORY:input.directory}},policy):undefined,reuse=inherited&&(input.retainReservation!==true||existing!==undefined&&existing.retainReservation===true&&existing.reservedMegabytes>=megabytes);
 if(inherited&&!reuse){delete environment.SEMIO_HOST_CAPACITY_GRANT;delete environment.SEMIO_HOST_CAPACITY_PLAN;}
 const request:HostRequestV1=Object.freeze({id:newHostCapacityIdV1(),operation:input.service===true?"interactive-service":"command",priority:input.priority??"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...input.retainReservation===true||input.service===true?{retainReservation:true}:{},label:input.label.replace(/\p{Cc}/gu,"").slice(0,120)||"command"}),session=currentAgentSessionV1({environment});
 if(!policy.enabled||environment["SEMIO_HOST_CAPACITY"]==="off"||reuse)return Object.freeze({granted:Promise.resolve(Object.freeze({jobs:1,megabytes,...reuse?{environment:Object.freeze(Object.fromEntries(Object.entries(environment).filter(([key,value])=>key.startsWith("SEMIO_HOST_CAPACITY_")&&typeof value==="string")) as Record<string,string>)}:{}})),release:()=>{},ended:()=>Promise.resolve(),serve:()=>Promise.resolve(false),rebuild:()=>Promise.resolve(false)});
 const small=input.quietMegabytes!==undefined&&Math.ceil(input.quietMegabytes)<megabytes,admission:HostRequestV1=small?Object.freeze({...quietHostRequestV1(request,{quiet:true,megabytes:Math.max(1,Math.ceil(input.quietMegabytes!)),rampMilliseconds:0,samples:0,shareBasisPoints:0}),...request.retainReservation===true?{retainReservation:true}:{}}):request;
 const controller=new AbortController(),control:ResourceLeaseControl=Object.freeze({signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))});
 let release=()=>{},admitted=false;const held=new Promise<void>(done=>{release=done;});
 const cancel=()=>{if(!admitted)controller.abort(refuseCapacityV1("cancelled","root-wait-cancelled",{}, {cause:input.signal?.reason}));if(!admitted||input.retainReservation!==true)release();};
 const finish=()=>{input.signal?.removeEventListener("abort",cancel);if(!admitted)controller.abort(refuseCapacityV1("cancelled","root-wait-cancelled",{}, {cause:input.signal?.reason}));release();};
 if(input.signal){if(input.signal.aborted)cancel();else input.signal.addEventListener("abort",cancel,{once:true});}
 let ended:Promise<void>=Promise.resolve(),taken:HostCapacityHandleV1|undefined;
 const granted=new Promise<Readonly<{jobs:number;megabytes:number;environment?:Readonly<Record<string,string>>}>|undefined>((accept,reject)=>{
  ended=withHostCapacityV1({...input,directory:input.directory??hostCapacityDirectoryV1(environment),policy,request:admission,...small?{upgrade:request}:{},...input.service===true?{level:residentServers.level}:{},control,environment,session:{address:agentSessionAddressV1(session),weight:session.budget.weight}},async handle=>{admitted=true;taken=handle;accept(Object.freeze({jobs:handle.jobs,megabytes:Math.floor(handle.plan.memoryMegabytes/Math.max(1,handle.jobs))||megabytes,environment:handle.environment}));await held;}).then(()=>accept(undefined),cause=>{if(input.requireAdmission)reject(cause);else accept(undefined);});
 });
 return Object.freeze({granted,release:finish,ended:()=>ended,serve:()=>taken?.serve?.()??Promise.resolve(false),rebuild:signal=>taken?.rebuild?.(signal)??Promise.resolve(false)});
}

/** 📈️ The memory facts of one machine for grant growth: the total, the free-memory floor and interactive reserve of the host-capacity policy at that total, the share of the rest reservations may take and, for this machine, the memory available now.
 * @see hostHoldableMegabytesV1 */
export function growthHostV1(policy:HostCapacityPolicyV1,facts:Readonly<{origin:string;totalMegabytes:number;availableMegabytes?:number}>):GrowthHostV1{
 const host={totalMegabytes:facts.totalMegabytes};
 return Object.freeze({origin:facts.origin,totalMegabytes:facts.totalMegabytes,floorMegabytes:hostFloorMegabytesV1(policy,host),interactiveReserveMegabytes:hostInteractiveReserveMegabytesV1(policy,host),budgetBasisPoints:policy.memory.budgetBasisPoints,...facts.availableMegabytes===undefined?{}:{availableMegabytes:facts.availableMegabytes}});
}

/** 📈️ The machines of the fleet as the warden of each mirrors them to the group store (`<store>/v1/origins/<origin>/memory.json`, host total and time of the sample): only mirrors younger than `maximumAgeMilliseconds` count; `undefined` when the store is unknown, unreadable or not answering at `storeGateV1` (the first call starts the probe), so a caller never mistakes an unknown fleet for a small one. Never throws.
 * @see ../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json (`Policy.growth`) */
export function readFleetGrowthHostsV1(policy:HostCapacityPolicyV1,environment:Readonly<Record<string,string|undefined>>,nowMs:number=Date.now(),maximumAgeMilliseconds:number=GROWTH_POLICY_V1.fleetStalenessMilliseconds):readonly GrowthHostV1[]|undefined{
 const store=environment["SEMIO_FLEET_STORE_ROOT"];
 if(!store||!storeGateV1.open(store))return undefined;
 try{
  const base=join(store,"v1",GROWTH_POLICY_V1.fleetDirectory),hosts:GrowthHostV1[]=[];
  for(const origin of readdirSync(base)){
   try{
    const row=JSON.parse(readFileSync(join(base,origin,GROWTH_POLICY_V1.fleetFile),"utf8")) as {atMs?:unknown;host?:{totalMegabytes?:unknown}};
    const total=row.host?.totalMegabytes;
    if(typeof total==="number"&&Number.isFinite(total)&&total>0&&typeof row.atMs==="number"&&nowMs-row.atMs<=maximumAgeMilliseconds)hosts.push(growthHostV1(policy,{origin,totalMegabytes:Math.floor(total)}));
   }catch{continue;}
  }
  return Object.freeze(hosts);
 }catch{return undefined;}
}

function queuedGrowthV1(directory:string,id:string,megabytes:number):boolean{
 try{
  const queue=join(directory,"queue");
  return readdirSync(queue).some(name=>{
   if(!name.endsWith("-"+id+".json"))return false;
   try{const row=JSON.parse(readFileSync(join(queue,name),"utf8"));return row.pid===process.pid&&row.request?.id===id&&row.request?.fixedMegabytes===megabytes;}catch{return false;}
  });
 }catch{return false;}
}


/** ⏳️ Runs `work` under a deadline that the given schedule fires, so a manual schedule decides when the wait ends; the signal also follows `signal`.
 * @see ../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts `withDeadline` */
const withScheduledDeadlineV1=async<T>(schedule:HostScheduleV1,milliseconds:number,signal:AbortSignal|undefined,work:(signal:AbortSignal)=>Promise<T>):Promise<T>=>{
 const controller=new AbortController(),unlink=followAbort(controller,signal),stop=schedule.after(()=>controller.abort(new DOMException("The operation timed out.","TimeoutError")),Math.max(0,milliseconds));
 try{return await work(controller.signal);}finally{stop();unlink();}
};

/** 📈️ The port through which the admission broker grows a parent memory grant: this machine's facts from the live sample, the fleet from the group store, and `acquire`, a supplementary reservation of the difference requested of the machine-wide gate in the fair queue beside the grant the invocation holds (never the grant row itself: its holder keeps its own books; a grant that books no rebuild, like the root command grant of a resident server, has nothing to pin and grows through the supplementary reservation alone), so every other run, the warden thresholds and the interactive reserve see it. The wait ends after `waitMilliseconds`, when the signal aborts or when the gate refuses; the booking is held until `release` and a gate that is off books nothing and grants at once.
 * @see ../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts (`startAdmissionBrokerV1`) */
/** 🧷️ Verifies the issued plan and ancestry of the fixed native parent before supplemental growth. */
export function fixedRetainedGrowthParentV1(row:Readonly<Record<string,unknown>>,plan:string|undefined,ancestors:readonly number[]):boolean{
 if(row.rebuildScopeMode!=="fixed-retained"||!growthParentBorrowableV1(row)||typeof row.pid!=="number"||!ancestors.includes(row.pid)||plan===undefined)return false;
 try{return isDeepStrictEqual(JSON.parse(plan),row.plan);}catch{return false;}
}

export function createGrantGrowthPortV1(input:HostCapacityPortsV1&Readonly<{environment?:NodeJS.ProcessEnv;directory?:string;policy?:HostCapacityPolicyV1;origin?:string}>={}):GrantGrowthPortV1{
 const policy=input.policy??BUILD_HOST_CAPACITY_POLICY_V1,origin=input.origin??"local",schedule=input.schedule??realHostScheduleV1;
 return Object.freeze({
  local:()=>{const available=hostAvailableBytesV1();return growthHostV1(policy,{origin,totalMegabytes:Math.floor(totalmem()/1048576),...available===undefined?{}:{availableMegabytes:Math.floor(available/1048576)}});},
  fleet:()=>readFleetGrowthHostsV1(policy,input.environment??process.env),
  acquire:async ask=>{
   const environment:NodeJS.ProcessEnv={...(input.environment??process.env)},parentGrant=environment["SEMIO_HOST_CAPACITY_GRANT"];delete environment["SEMIO_HOST_CAPACITY_GRANT"];delete environment["SEMIO_HOST_CAPACITY_PLAN"];
   if(!policy.enabled||environment["SEMIO_HOST_CAPACITY"]==="off")return Object.freeze({granted:true as const,release:()=>{}});
   try{ask.write(`[capacity] growth request ${ask.unit}: ${Math.ceil(ask.extraMegabytes)} MB / [capacity] Wachstumsanfrage ${ask.unit}: ${Math.ceil(ask.extraMegabytes)} MB`);}catch{}
   const session=currentAgentSessionV1({environment}),startedMs=schedule.now();
   let deadlineMs=startedMs+ask.waitMilliseconds;const remaining=()=>deadlineMs-schedule.now();
   let releaseParent: (()=>void)|undefined, handedOff=false;
   const parentEnvironment:NodeJS.ProcessEnv={...(input.environment??process.env),...input.directory===undefined?{}:{SEMIO_HOST_CAPACITY_DIRECTORY:input.directory}};
   const parentRow=parentGrant===undefined?undefined:readLiveHostGrantV1(parentEnvironment,parentGrant,policy),unscoped=parentRow!==undefined&&parentRow.rebuildScope===undefined;
   if(parentGrant!==undefined&&parentRow?.rebuildScopeMode==="fixed-retained"){
    if(!fixedRetainedGrowthParentV1(parentRow,parentEnvironment.SEMIO_HOST_CAPACITY_PLAN,systemAncestryV1().map(row=>row.pid))||!readLiveHostCapacityReservationV1(parentEnvironment,policy))return Object.freeze({granted:false as const,reason:"authentication" as const});
    const held=await holdPhysicalGrowthV1({environment:parentEnvironment,directory:input.directory??hostCapacityDirectoryV1(parentEnvironment),id:newHostCapacityIdV1(),megabytes:Math.ceil(ask.extraMegabytes),floorMegabytes:Math.ceil(ask.floorMegabytes??0),session:{address:agentSessionAddressV1(session),weight:session.budget.weight},signal:ask.signal,waitMilliseconds:ask.waitMilliseconds,write:ask.write,schedule});
    if(!held.granted)return Object.freeze({granted:false as const,reason:held.reason==="contract-mismatch"?"authentication" as const:held.reason});
    return Object.freeze({granted:true as const,megabytes:held.megabytes,release:held.release,revoked:held.revoked});
   }
   if(parentGrant!==undefined&&!unscoped){
    const refused=await withScheduledDeadlineV1(schedule,Math.max(1,ask.waitMilliseconds),ask.signal,async signal=>{
    const control:ResourceLeaseControl=Object.freeze({signal,remainingMilliseconds:()=>Math.max(0,remaining()),publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))});
    try {
     const upgraded=await requestHostCapacityUpgradeV1(parentEnvironment,control,{schedule:input.schedule});
     if(upgraded==="absent")return Object.freeze({granted:false as const,reason:"timeout" as const});
     releaseParent=await requestHostRebuildCapacityV1(parentEnvironment,control,undefined,"compiler-growth",input.schedule);
     if(!releaseParent){try{ask.write(`[capacity] unit ${ask.unit} cannot acquire authenticated parent rebuild capacity / [capacity] Einheit ${ask.unit} kann keine authentifizierte Kapazität des übergeordneten Neuaufbaus erhalten`);}catch{}return Object.freeze({granted:false as const,reason:"authentication" as const});}
     return undefined;
    } catch(error) {
     if(!signal.aborted)try{ask.write(error instanceof Error?error.message:String(error));}catch{}
     return Object.freeze({granted:false as const,reason:ask.signal.aborted?"cancelled" as const:"timeout" as const});
    }
    });
    if(refused!==undefined)return refused;
   }
   const releasePin=()=>{const release=releaseParent;releaseParent=undefined;release?.();};
   let extraMegabytes=Math.ceil(ask.extraMegabytes),queuedSinceMs=schedule.now();
   try{
    if(ask.recalculate){
     const actual=ask.recalculate();
     if(!Number.isSafeInteger(actual)||actual<0||actual>extraMegabytes)throw refuseBuildV1("invalid","host-capacity.actual-bounded-growth-requirement-required");
     extraMegabytes=actual;
    }
    if(ask.retry&&parentGrant!==undefined&&ask.recalculate&&extraMegabytes===ask.retry.queuedMegabytes&&Number.isSafeInteger(ask.retry.waitMilliseconds)&&ask.retry.waitMilliseconds>0&&ask.retry.valid()){
     deadlineMs=Math.min(deadlineMs,schedule.now()+ask.retry.waitMilliseconds);
     const since=ask.retry.queuedSinceMs;
     if(since!==undefined&&Number.isSafeInteger(since)&&since>=0)queuedSinceMs=Math.max(0,queuedSinceMs-capacitySchema.definitions.Protocol.const.queuedSinceMaximumMilliseconds,Math.min(queuedSinceMs,since));
    }
    if(ask.signal.aborted){releasePin();return Object.freeze({granted:false as const,reason:"cancelled" as const});}
    if(extraMegabytes!==Math.ceil(ask.extraMegabytes))try{ask.write(`[capacity] parent rebooked; ${ask.unit} needs ${extraMegabytes} MB more / [capacity] Übergeordnete Reservierung erneuert; ${ask.unit} benötigt ${extraMegabytes} MB zusätzlich`);}catch{}
    if(extraMegabytes===0){handedOff=true;return Object.freeze({granted:true as const,megabytes:0,release:releasePin});}
   }catch(error){releasePin();throw error;}
   const once=(waitMilliseconds:number)=>new Promise<Awaited<ReturnType<GrantGrowthPortV1["acquire"]>>|undefined>(accept=>{
    const request:HostRequestV1=Object.freeze({id:newHostCapacityIdV1(),operation:"cargo-growth",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:Math.max(1,extraMegabytes),perJobMegabytes:0,cpuPerJob:1,queuedSinceMs,label:parentGrant===undefined||!/^[A-Za-z0-9_-]{8,32}$/u.test(parentGrant)?"unit-growth":hostGrowthLabelV1(parentGrant),...ask.floorMegabytes===undefined||ask.floorMegabytes>=extraMegabytes?{}:{minimumMegabytes:Math.max(1,extraMegabytes),floorMegabytes:Math.max(1,Math.ceil(ask.floorMegabytes))}});
    const controller=new AbortController(),control:ResourceLeaseControl=Object.freeze({signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))});
    let release=()=>{},admitted=false,timedOut=false,queuedAtTimeout=false;const held=new Promise<void>(done=>{release=done;});
    const stop=()=>{if(!admitted)controller.abort(refuseCapacityV1("cancelled","unit-growth-cancelled"));release();};
    const timer=setTimeout(()=>{
      timedOut=true;
      if(parentGrant!==undefined&&ask.recalculate)try{queuedAtTimeout=queuedGrowthV1(input.directory??hostCapacityDirectoryV1(environment),request.id,extraMegabytes);}catch{}
      stop();
     },waitMilliseconds);timer.unref?.();
    if(ask.signal.aborted)stop();else ask.signal.addEventListener("abort",stop,{once:true});
    const leave=()=>{clearTimeout(timer);ask.signal.removeEventListener("abort",stop);};
    const refused=(error?:unknown)=>{leave();if(ask.signal.aborted)accept(Object.freeze({granted:false as const,reason:"cancelled" as const}));else if(timedOut)accept(Object.freeze({granted:false as const,reason:"timeout" as const,...queuedAtTimeout?{queuedMegabytes:extraMegabytes,queuedSinceMs}:{}}));else{if(error!==undefined)try{ask.write(error instanceof Error?error.message:String(error));}catch{}accept(undefined);}};
    withHostCapacityV1({observe:()=>Promise.resolve(0),...input,directory:input.directory??hostCapacityDirectoryV1(environment),policy,request,control,environment,write:ask.write,session:{address:agentSessionAddressV1(session),weight:session.budget.weight}},async handle=>{admitted=true;handedOff=true;clearTimeout(timer);accept(Object.freeze({granted:true as const,...ask.recalculate?{megabytes:extraMegabytes}:{},release:()=>{leave();release();}}));void handle;await held;}).then(()=>{if(!admitted)refused();else releasePin();},error=>{if(!admitted)refused(error);else {leave();releasePin();}});
   });
   try { for(;;){
    if(ask.signal.aborted)return Object.freeze({granted:false as const,reason:"cancelled" as const});
    if(remaining()<=0)return Object.freeze({granted:false as const,reason:"timeout" as const});
    const answer=await once(remaining());
    if(answer!==undefined)return answer;
    await new Promise<void>(done=>{const timer=setTimeout(finish,Math.min(policy.wait.progressMilliseconds,Math.max(0,remaining())));function finish(){clearTimeout(timer);ask.signal.removeEventListener("abort",finish);done();}ask.signal.addEventListener("abort",finish,{once:true});});
   }} finally { if(!handedOff)releasePin(); }
  }
 });
}

/** 🔭️ The megabytes a process tree holds right now, for the slice pool to learn the real peak of a worker on hosts without a cgroup limit. */
export const observeHostTreeMegabytesV1=observeTreeMegabytesV1;

/** 🧿️ What the held grant of a graph plan observes: the tree of the attached slice worker, counted once. The grant is held by the service, which is the parent of the worker, so the tree of the service already holds the worker: only the attached worker is read and every other pid (the service itself) counts nothing, otherwise the worker would be booked twice (a 6.7 GB plan showed as 13.4 GB, parked every other command behind a phantom shortage).
 * @see ./🧪️tests/🧮️graph-plan/🟦️.ts */
export function graphPlanObserverV1(worker:()=>number|undefined,tree:(pid:number)=>Promise<number|null>):(pid:number)=>Promise<number|null>{
 return async pid=>pid===worker()?tree(pid):0;
}

/** 🧮️ What a graph plan holds: `megabytes` reserved, `attach` names the worker whose tree the grant observes, `grow` books more memory into the very same grant (one process, one grant: never a second one beside it; answers the megabytes added, `0` when the grant ended), `shrink` gives back what is held above the megabytes it names (answers the megabytes given back), `release` ends it. */
export type GraphPlanReservationV1=Readonly<{megabytes:number;attach:(pid:number)=>void;grow:(ask:Readonly<{megabytes:number;minimumMegabytes?:number;signal?:AbortSignal;queuedSinceMs?:number}>)=>Promise<number>;shrink?:(megabytes:number)=>Promise<number>;release:()=>void}>;

const nestedBookedV1=new Map<string,number>();

/** 🪆️ Charges a graph plan to the grant of the command it was asked for instead of queueing it at the machine behind that very grant: the part of the parent's reservation that no other nested plan holds is lent to the plan (all of what it asks, or less down to its minimum), the plan worker joins the tree the parent's heartbeat counts, and the booking ends with `release`. What the parent cannot carry is never waited for: the need is declared to the parent (its class learns it) and the plan is refused at once with `nestedExceedsGrant`.
 * @see ./🧪️tests/🪆️nested/🟦️.ts */
function chargeParentGrantV1(parent:Readonly<{id:string;reservedMegabytes:number;label?:string;operation:string}>,input:Readonly<{megabytes:number;minimumMegabytes?:number}>,environment:NodeJS.ProcessEnv):Promise<GraphPlanReservationV1>{
 const asked=Math.max(0,Math.ceil(input.megabytes)),minimum=Math.min(asked,Math.max(0,Math.ceil(input.minimumMegabytes??input.megabytes))),booked=nestedBookedV1.get(parent.id)??0,free=Math.max(0,parent.reservedMegabytes-booked);
 if(free<minimum){
  declareHostCapacityNeedV1({...environment,SEMIO_HOST_CAPACITY_GRANT:parent.id},booked+minimum);
  return Promise.reject(hostCapacityErrorV1("nestedExceedsGrant",{operation:"graph-plan",minimum,holders:parent.label??parent.operation,granted:parent.reservedMegabytes,free,needed:booked+minimum},environment));
 }
 const megabytes=Math.min(asked,free);nestedBookedV1.set(parent.id,booked+megabytes);
 let released=false;
 let taken=megabytes;
 return Promise.resolve(Object.freeze({megabytes,attach:(pid:number)=>{attachHostCapacityProcessV1({...environment,SEMIO_HOST_CAPACITY_GRANT:parent.id},pid);},grow:(ask:Readonly<{megabytes:number;minimumMegabytes?:number}>)=>{
  const more=Math.max(0,Math.ceil(ask.megabytes)),least=Math.min(more,Math.max(0,Math.ceil(ask.minimumMegabytes??more))),room=Math.max(0,parent.reservedMegabytes-(nestedBookedV1.get(parent.id)??0));
  if(released||room<least)return Promise.resolve(0);
  const added=Math.min(more,room);nestedBookedV1.set(parent.id,(nestedBookedV1.get(parent.id)??0)+added);taken+=added;return Promise.resolve(added);
 },shrink:(target:number)=>{
  const kept=Math.max(0,Math.ceil(target)),given=taken-kept;
  if(released||!(given>0))return Promise.resolve(0);
  const left=(nestedBookedV1.get(parent.id)??0)-given;if(left>0)nestedBookedV1.set(parent.id,left);else nestedBookedV1.delete(parent.id);taken=kept;return Promise.resolve(given);
 },release:()=>{if(released)return;released=true;const left=(nestedBookedV1.get(parent.id)??0)-taken;if(left>0)nestedBookedV1.set(parent.id,left);else nestedBookedV1.delete(parent.id);}}));
}

/** 🪆️ Charges a nested graph plan to the grant of its command (`chargeParentGrantV1`); when the grant cannot carry the minimum, the free part of the grant is charged and `extend` asks the machine for the shortfall as a grant of the plan (the machine gives it within the wait of the policy or not at all), both held and released together. A machine that cannot lend it refuses the plan exactly as a grant without `extend` does.
 * @see ./🪆️nested-extension/🟦️.ts */
async function reserveWithinParentGrantV1(parent:Readonly<{id:string;reservedMegabytes:number;label?:string;operation:string}>,input:Readonly<{megabytes:number;minimumMegabytes?:number}>,environment:NodeJS.ProcessEnv,extend?:(ask:Readonly<{megabytes:number;minimumMegabytes:number}>)=>Promise<GraphPlanReservationV1>):Promise<GraphPlanReservationV1>{
 const free=Math.max(0,parent.reservedMegabytes-(nestedBookedV1.get(parent.id)??0)),plan=nestedExtensionPlanV1({asked:input.megabytes,minimum:input.minimumMegabytes??input.megabytes,free});
 if(plan.kind==="within"||extend===undefined)return chargeParentGrantV1(parent,input,environment);
 const within=await chargeParentGrantV1(parent,{megabytes:plan.withinMegabytes,minimumMegabytes:0},environment),extra=await extend({megabytes:plan.extraMegabytes,minimumMegabytes:plan.extraMinimumMegabytes}).catch(()=>undefined);
 if(extra===undefined){within.release();return chargeParentGrantV1(parent,input,environment);}
 let released=false,withinTaken=within.megabytes,extraTaken=extra.megabytes;
 return Object.freeze({megabytes:withinTaken+extraTaken,attach:(pid:number)=>{within.attach(pid);extra.attach(pid);},grow:async(ask:Readonly<{megabytes:number;minimumMegabytes?:number;signal?:AbortSignal;queuedSinceMs?:number}>)=>{
  if(released)return 0;
  const first=await within.grow(ask),rest=Math.max(0,Math.ceil(ask.megabytes)-first),second=rest>0?await extra.grow({...ask,megabytes:rest,minimumMegabytes:0}):0;
  withinTaken+=first;extraTaken+=second;return first+second;
 },shrink:async(target:number)=>{
  const kept=Math.max(0,Math.ceil(target)),given=withinTaken+extraTaken-kept;
  if(released||!(given>0))return 0;
  const fromExtra=await(extra.shrink?.(Math.max(0,extraTaken-given))??Promise.resolve(0)),fromWithin=given-fromExtra>0?await(within.shrink?.(Math.max(0,withinTaken-(given-fromExtra)))??Promise.resolve(0)):0;
  extraTaken-=fromExtra;withinTaken-=fromWithin;return fromExtra+fromWithin;
 },release:()=>{if(released)return;released=true;extra.release();within.release();}});
}

/** 🧮️ Reserves the memory one graph plan will hold (the limit of its slice worker, which is never below the peak earlier plans of the host needed) in the machine-wide gate before the worker starts, and holds it until the worker is gone: builds that ask afterwards fit beside it or queue behind it in the fair queue instead of racing the worker for memory and cancelling it at its limit. The wait is never given up on a timer and ends with the signal; the held grant observes the worker tree that `attach` names, so the gate sees what the plan really holds; `release` is idempotent. A request with `minimumMegabytes` is admitted with what the machine has free when that is at least the minimum (the answer carries the granted `megabytes`), refused at once when the minimum can never fit and refused when nothing of ours runs and the minimum is not free after the override time; a request without a minimum that waits with nothing of ours able to free more is admitted with what the host has once it has waited the bypass time (see `unsatisfiableHostRequestV1`). A gate that is off reserves nothing. A plan asked for by a command that runs under a live grant (`parentGrant`) is charged to that grant (`reserveWithinParentGrantV1`) and never queues behind it; what the grant cannot carry is lent by the machine as a shortfall grant when the machine gives it within the wait of the nested extension policy, and refused otherwise; a quiet parent holds too little to carry it, so the plan queues at the gate, where the waiting request knows its ancestor and is refused when it can only wait for itself (`hostAncestorDeadlockV1`). */
export function reserveGraphPlanCapacityV1(input:HostCapacityPortsV1&Readonly<{parentGrant?:string;megabytes:number;minimumMegabytes?:number;floorMegabytes?:number;queuedSinceMs?:number;expectedMilliseconds?:number;nestedWaitMilliseconds?:number;environment?:NodeJS.ProcessEnv;directory?:string;policy?:HostCapacityPolicyV1;write?:(line:string)=>void;signal?:AbortSignal}>):Promise<GraphPlanReservationV1>{
 const policy=input.policy??BUILD_HOST_CAPACITY_POLICY_V1,environment:NodeJS.ProcessEnv=ownedRequesterEnvironmentV1(input.environment??process.env),none=Object.freeze({megabytes:Math.max(0,Math.ceil(input.megabytes)),attach:()=>undefined,grow:(ask:Readonly<{megabytes:number}>)=>Promise.resolve(Math.max(0,Math.ceil(ask.megabytes))),shrink:()=>Promise.resolve(0),release:()=>undefined});
 delete environment["SEMIO_HOST_CAPACITY_GRANT"];delete environment["SEMIO_HOST_CAPACITY_PLAN"];delete environment["SEMIO_HOST_CAPACITY_HANDOVER"];
 if(!policy.enabled||environment["SEMIO_HOST_CAPACITY"]==="off")return Promise.resolve(none);
 const parent=input.parentGrant===undefined?undefined:readLiveHostGrantV1(environment,input.parentGrant,policy);
 if(parent!==undefined&&parent.quiet!==true){const{floorMegabytes:_floor,parentGrant:_parent,...outer}=input;return reserveWithinParentGrantV1(parent,input,environment,ask=>withDeadline(input.nestedWaitMilliseconds??NESTED_EXTENSION_POLICY_V1.waitMilliseconds,input.signal,signal=>reserveGraphPlanCapacityV1({...outer,...ask,signal})));}
 const request:HostRequestV1=Object.freeze({id:newHostCapacityIdV1(),operation:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:Math.max(0,Math.ceil(input.megabytes)),perJobMegabytes:0,cpuPerJob:1,retainReservation:true,...input.minimumMegabytes===undefined?{}:{minimumMegabytes:Math.min(Math.max(0,Math.ceil(input.minimumMegabytes)),Math.max(0,Math.ceil(input.megabytes)))},...input.floorMegabytes===undefined||input.minimumMegabytes===undefined?{}:{floorMegabytes:Math.min(Math.max(0,Math.ceil(input.floorMegabytes)),Math.max(0,Math.ceil(input.minimumMegabytes)))},...input.queuedSinceMs===undefined?{}:{queuedSinceMs:Math.floor(input.queuedSinceMs)},...input.expectedMilliseconds===undefined?{}:{expectedMilliseconds:Math.floor(input.expectedMilliseconds)},label:"graph-plan"}),session=currentAgentSessionV1({environment}),controller=new AbortController();
 const control:ResourceLeaseControl=Object.freeze({signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))});
 let worker:number|undefined,release=()=>{};const held=new Promise<void>(done=>{release=done;});
 const cancelWait=()=>controller.abort(input.signal?.reason??refuseCapacityV1("cancelled","graph-plan-wait-cancelled"));
 const leaveWait=()=>input.signal?.removeEventListener("abort",cancelWait);
 if(input.signal?.aborted)cancelWait();else input.signal?.addEventListener("abort",cancelWait,{once:true});
 return new Promise((accept,reject)=>{
  withHostCapacityV1({sample:previous=>readHostSampleV1(policy,wholeHostProbeV1(currentHostProbeV1()),previous,input.now,environment),...input,observe:graphPlanObserverV1(()=>worker,input.observe??observeTreeMegabytesV1),directory:input.directory??hostCapacityDirectoryV1(environment),policy,request,control,environment,session:{address:agentSessionAddressV1(session),weight:session.budget.weight}},async handle=>{
   controller.signal.throwIfAborted();leaveWait();
   accept(Object.freeze({megabytes:handle.reservedMegabytes,attach:(pid:number)=>{worker=pid;attachHostCapacityProcessV1({...environment,SEMIO_HOST_CAPACITY_GRANT:handle.id},pid);},grow:ask=>handle.grow===undefined?Promise.resolve(0):handle.grow(ask),shrink:target=>handle.shrink===undefined?Promise.resolve(0):handle.shrink(target),release}));
   await held;
  }).then(()=>undefined,error=>{leaveWait();reject(error);});
 });
}

const scheduledInspectionLabelV1=Symbol();
class CargoInspectionScheduleChangedV1 extends Error {}

async function observeBuildCargoInspectionV1(args:readonly string[],environment:NodeJS.ProcessEnv,policy:typeof BUILD_HOST_CAPACITY_POLICY_V1,
 ports:Readonly<{repositoryRoot?:string;cwd?:string;control?:ResourceLeaseControl}>){
 if(!policy.enabled||environment.SEMIO_HOST_CAPACITY==="off"||args[0]!=="cargo"||args[args.indexOf("--")+1]!=="metadata"||ports.repositoryRoot===undefined)return;
 const inspection=await import("./🔍️cargo-inspection/🛂️admission/🟦️.ts");
 const reference=await inspection.isolatedCargoInspectionAdmissionV1(args,ports.repositoryRoot,ports.cwd??process.cwd(),environment,ports.control?.signal);
 if(!reference)return;
 const inherited=readLiveHostCapacityReservationV1(environment,policy);
 if(inherited!==undefined&&!inspection.cargoInspectionGrantMatchesV1(environment,inherited.id,reference,policy))return;
 return {inspection,reference,inherited,label:inspection.cargoInspectionGrantLabelV1(reference)};
}

/** 🚪️ Admits one build invocation (the single attempt `withBuildCapacityV1` repeats after a preemption): runs an invocation under the machine-wide capacity grant when its command is heavy: first admits it to the cache partition (`disk.low-space` refusal before anything is written, see `admitBuildDiskV1`), then waits fairly with progress lines that name what it stands behind (its request is labelled with what it builds, e.g. the target of `repo run`, without control characters), then hands the body the arguments rewritten to the granted jobs and sets the environment the children inherit; light commands pass untouched. A run of a forecast-aware tool is learned as one that executed work when an executor asked for it or when its peak exceeded the quiet size of its class, so the quiet class learns only what quiet runs hold and the next forecast follows the run's own last outcome. */
/** 🛠️ The target of the single-flight rebuild of the repo binary (`repo run repo-mcp:install`, also the self-reinstall flight): its capacity request carries `install` and so is served as the install class.
 * @see ./📏️decision/🟦️.ts `hostInstallTopV1` */
export const HOST_INSTALL_TARGET_V1="repo-mcp:install";

async function admitBuildCapacityV1<T>(args:readonly string[],environment:NodeJS.ProcessEnv,body:(granted:Readonly<{args:readonly string[];handle:HostCapacityHandleV1|undefined;limit:JobLimitPolicyV1|undefined;signal?:AbortSignal;report:(outcome:JobOutcomeV1)=>void}>)=>Promise<T>,ports:HostCapacityPortsV1&Readonly<{store?:import("../🗓️scheduler/💾️store/🟦️.ts").SchedulerStoreV1;cwd?:string;cargoGraph?:import("../🦀️rust-change/🟦️.ts").RustGraphV1;offloadAdmission?:import("../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts").OffloadAdmissionPortsV1;directory?:string;policy?:HostCapacityPolicyV1;write?:(line:string)=>void;control?:ResourceLeaseControl;admitDeferred?:boolean;immediate?:boolean;background?:boolean;tool?:string;forecast?:boolean;exitCode?:()=>number|string|null|undefined;park?:(error:unknown)=>boolean|Promise<boolean>;strip?:(args:readonly string[],environment:NodeJS.ProcessEnv)=>readonly string[];plannedByService?:boolean;verifiedTaskExecution?:boolean;verifiedPlanBytes?:number;repositoryRoot?:string;settledRead?:()=>boolean;[scheduledInspectionLabelV1]?:string;disk?:import("./💽️disk/🟦️.ts").BuildDiskPortsV1}>={}):Promise<T>{
 const policy=ports.policy??BUILD_HOST_CAPACITY_POLICY_V1,parsed=ports.strip?undefined:(await import("../🧭️invocation/🟦️.ts")).parseBuildInvocationV1(args,environment),stripped=ports.strip?ports.strip(args,environment):parsed!.args,tool=ports.tool??parsed?.tool??environment.SEMIO_BUILD_TOOL;
 const semioTask=tool==="semio"&&["run","run-many","affected"].includes(stripped[0]??"");
 const planOnly=semioTask?(await import("../🧭️selection/🟦️.ts")).repositoryTaskPlanOnlyV1(tool,stripped):undefined,projection=planOnly?taskPlanMegabytesV1(ports.verifiedPlanBytes,policy):undefined,requested=buildCapacityAskV1(stripped,parsed?.graphPolicy===undefined?environment:{...environment,SEMIO_BUILD_GRAPH_POLICY:parsed.graphPolicy},policy,planOnly,ports.admitDeferred===true);
 if(!requested||buildCapacityDeferredV1(stripped)&&ports.admitDeferred!==true||await nativeDashboardLaunchV1(stripped))return body({args,handle:undefined,limit:undefined,report:()=>undefined});
 if(ports.plannedByService===true&&requested.lineage[requested.lineage.length-1]!.endsWith(":dry"))return body({args,handle:undefined,limit:undefined,report:()=>undefined});
 const diskRecovery=recoverySchema.definitions.Policy.const;
  const deferredRecovery=environment[diskRecovery.environmentChild]==="1"&&environment[diskRecovery.environmentDeferred]==="1";
  let ask=requested,nativeFrontendRecovery=false,nativeMaintenanceRecovery=false,terminalHook=false;
  const immediate=ports.immediate===true||deferredRecovery&&stripped[0]==="cache"&&stripped[1]==="gc";
 if(stripped[0]==="run"&&ports.repositoryRoot!==undefined){
  const root=ports.repositoryRoot,recovery=await import("../🚀️bootstrap/⌨️cli/🟦️.ts"),plan=recovery.readNativeRepoRecoveryPlanV1(root,stripped);
  nativeFrontendRecovery=plan?.kind==="frontend";
  nativeMaintenanceRecovery=recoveryCapacityOperationV1(plan)==="maintenance";
  if(nativeMaintenanceRecovery)ask={operation:"maintenance",preferredJobs:1,kinds:[],targets:[],lineage:hostEstimateLineageV1("maintenance",stripped[1])};
  terminalHook=plan?.kind==="terminal-hook";
  if(plan?.kind==="native-dependencies")ask={operation:"dependencies",preferredJobs:1,kinds:[],targets:[],lineage:hostEstimateLineageV1("dependencies",stripped[1])};
  if(terminalHook)ask={operation:"command",preferredJobs:1,kinds:[],targets:[],lineage:hostEstimateLineageV1("command",stripped[1])};
 }
 const cargoInspection=await observeBuildCargoInspectionV1(stripped,environment,policy,ports);
 const scheduledLabel=ports[scheduledInspectionLabelV1];
 if(scheduledLabel!==undefined&&scheduledLabel!==cargoInspection?.label)
  throw new CargoInspectionScheduleChangedV1("Cargo inspection changed in the scheduler queue / Cargo-Prüfung änderte sich in der Planer-Warteschlange");
 const {inspection,reference:observed,inherited:inheritedInspection,label:inspectionLabel}=cargoInspection??{};
 if(observed)ask={operation:inspection!.cargoInspectionCapacityV1.operation,preferredJobs:inspection!.cargoInspectionCapacityV1.jobs,kinds:[],targets:[],lineage:hostEstimateLineageV1("tool-query","cargo-metadata")};
 const sized=sizeHostRequestV1(policy,{id:newHostCapacityIdV1(),operation:ask.operation,preferredJobs:ask.preferredJobs,kinds:ask.kinds,targets:ask.targets,host:hostProfileV1(environment),environment});
 const light=ask.operation==="cargo"&&(await import("../🧭️invocation/🗓️schedule/🏷️work-class/🟦️.ts")).cargoCommandIsLightV1(stripped);
 const script=policy.kinds.script,fixed=terminalHook||observed!==undefined||light,scopeCapacity=fixed?{fixedMegabytes:script.megabytes,minimumMegabytes:script.megabytes,cpuPerJob:script.cpu,...light?{perJobMegabytes:0,minimumJobs:1,preferredJobs:1}:{}}:{};
 const standardLabel=(ask.lineage.length<2?"":ask.lineage[ask.lineage.length-1]!.slice(ask.lineage[ask.lineage.length-2]!.length+1)).replace(/\p{Cc}/gu,"").slice(0,120)||ask.operation;
 const installFlight=stripped[0]==="run"&&stripped[1]===HOST_INSTALL_TARGET_V1,base:HostRequestV1|undefined=sized&&Object.freeze({...sized,...scopeCapacity,...light?{light:true}:{},...installFlight?{install:true}:{},label:inspectionLabel??standardLabel});
 if(!base)return body({args,handle:undefined,limit:undefined,report:()=>undefined});
 let relief:(()=>Promise<void>)|undefined,booking:import("./💽️disk/🎟️booking/🟦️.ts").DiskBookingV1|undefined,bodyStarted=false,readSettled=false,bodyEnded=false;
 if((buildCommandAdmissionV1(stripped)?.disk??true)){
  const disk=await import("./💽️disk/🟦️.ts");
  const expectedBytes=observed?inspection!.cargoInspectionExpectedBytesV1:disk.expectedDiskGrowthBytesV1(environment,requested.operation),heavy=!observed&&(await import("./🧹️disk-watermark/🟦️.ts")).heavyDiskAdmissionV1(requested.operation,requested.targets);
  if(heavy&&!light&&!immediate&&environment[diskRecovery.environmentChild]!=="1")booking=await disk.openBuildDiskBookingV1(environment,{operation:requested.operation,args:stripped,targets:requested.targets,capacityDirectory:ports.directory,expectedBytes,write:ports.write,signal:ports.control?.signal,...ports.disk});
  const diskPorts={write:ports.write,signal:ports.control?.signal,expectedBytes,heavy,...ports.disk};
  const admitDisk=()=>disk.admitBuildDiskV1(environment,diskPorts);
  try{
  await booking?.wait();
  if(!observed||!inheritedInspection)relief=observed?await (await import("../⏱️profile/🟨️.mjs")).profilePhaseV1("cargo.metadata.disk",admitDisk,"isolated"):await admitDisk();
  await booking?.judge();
  }catch(error){booking?.release(false);throw error;}
  const inner=body;body=async granted=>{
   bodyStarted=true;booking?.start();
   const before=Object.fromEntries(Object.keys(booking?.environment??{}).map(key=>[key,environment[key]]));
   Object.assign(environment,booking?.environment);
   let result:T;
   try{result=await inner(granted);}finally{for(const [key,value] of Object.entries(before))if(value===undefined)delete environment[key];else environment[key]=value;}
   bodyEnded=true;readSettled=(diskPorts.expectedBytes??0)===0&&ports.settledRead?.()===true;
   return result;
  };
 }
 try{
 const fleetPolicy=ask.operation==="cargo"?await import("../🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts"):undefined;
 const mode=fleetPolicy?.extractOffloadFlagV1(stripped).mode,fleetEnvironment=mode===undefined?environment:{...environment,SEMIO_OFFLOAD:mode};
 const fleetAdmission=fleetPolicy!==undefined&&["distribute","pin"].includes(fleetPolicy.offloadModeV1(fleetEnvironment))?(await import("../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts")).offloadFanOutJobsV1:undefined;
 const directory=ports.directory??hostCapacityDirectoryV1(environment),session=currentAgentSessionV1({environment}),now=ports.now??Date.now,write=ports.write??(line=>process.stderr.write(line+"\n"));
 const hostSession={address:agentSessionAddressV1(session),weight:session.budget.weight};
 const runWithFleet=async()=>{
  let admittedFloor:string|undefined;
  const waiting=ports.control?undefined:createCapacityControlV1(),control=ports.control??waiting!.control,declared=policy.operations.find(row=>row.name===base.operation)!.fixedMegabytes,minimum=cargoGrantFloorV1(declared,directory,ask.lineage);
  const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"cargo-orchestration",priority:base.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:minimum,minimumMegabytes:minimum,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:base.label};
  try{
   const enclosing=readLiveHostCapacityReservationV1({...environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory},policy),own=enclosing===undefined||enclosing.retainReservation===true?environment:Object.fromEntries(Object.entries(environment).filter(([key])=>key!=="SEMIO_HOST_CAPACITY_GRANT"&&key!=="SEMIO_HOST_CAPACITY_PLAN"));
   return await withHostCapacityV1({park:parkGrantForRestartV1,...ports,directory,policy,request,control,environment:own,session:hostSession},async handle=>{
    control.signal.throwIfAborted();
    if(!handle.bypassed){
     const held=readLiveHostCapacityReservationV1({...environment,...handle.environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory},policy);
     const need=handle.inherited?cargoGrantCheckFloorV1(environment,handle.id,minimum,declared):minimum,why=held===undefined?"gone":held.id!==handle.id?"other":held.retainReservation!==true?"not-retained":held.reservedMegabytes<need?"small":held.cpu<request.cpuPerJob?"cpu":undefined;
     if(why!==undefined)throw refuseCapacityV1("refused","cargo-orchestration-grant",{minimum:need,reserved:held?.reservedMegabytes??0,why});
     admittedFloor=cargoAdmittedFloorV1(handle.id,need);
    }
    if(!handle.inherited)write(resolveHostCapacityLanguageV1(environment)==="de"?"[capacity] Cargo hat lokale Kapazität für die Koordination. Die Flotte kann einzelne Compiler-Einheiten übernehmen.":"[capacity] Cargo has local orchestration capacity. The fleet can take individual compiler units.");
    const carried={...handle.environment,SEMIO_UNIT_CACHE_SLOTS:"1",SEMIO_OFFLOAD_PRESSURE:"door",...admittedFloor===undefined?{}:{[CARGO_GRANT_POLICY_V1.orchestration.floorEnvironment]:admittedFloor}},before=Object.fromEntries(Object.keys(carried).map(key=>[key,environment[key]]));
    Object.assign(environment,carried);
    try{return await body({args,handle,limit:undefined,report:()=>undefined});}
    finally{for(const [key,value] of Object.entries(before))if(value===undefined)delete environment[key];else environment[key]=value;}
   });
  }finally{waiting?.dispose();}
 };
 if(fleetAdmission!==undefined){
  const inherited=environment.SEMIO_OFFLOAD_PRESSURE==="door"&&environment.SEMIO_HOST_CAPACITY_GRANT!==undefined&&readLiveHostCapacityReservationV1({...environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory},policy)?.id===environment.SEMIO_HOST_CAPACITY_GRANT;
  if(inherited||await fleetAdmission(fleetEnvironment,{...ports.offloadAdmission,...ports.control===undefined?{}:{signal:ports.control.signal}})!==undefined)return await runWithFleet();
 }
 const stored=readHostEstimateStoreV1(directory),client=ports.plannedByService===true,excluded=excludedPhaseClassesV1(ask.operation,client||ports.verifiedTaskExecution===true||nativeFrontendRecovery||nativeMaintenanceRecovery),learned=excluded.length>0?Object.freeze({...stored,classes:Object.fromEntries(Object.entries(stored.classes).filter(([name])=>!excluded.includes(name)))}) as typeof stored:stored,estimate=estimateHostPhasesV1(policy,learned,ask.lineage,base,now());
 const total=hostProfileV1(environment).totalMegabytes,capacity=Math.max(0,total-hostFloorMegabytesV1(policy,{totalMegabytes:total})),priority=base.priority!=="lent"&&hostEnvironmentPriorityV1(environment)==="speculative"?"speculative":ports.background===true&&base.priority!=="lent"?"batch":hostRequestPriorityV1(base.priority,leasePriorityClassV1(environment,{agentSession:session.agent.client!=="human",interactiveTerminal:session.agent.client==="human"}),estimate),prioritized={...base,priority};
 const planFloor=Math.max(policy.operations.find(row=>row.name===ask.operation)?.shape==="tasks"?policy.estimates.nestedPlanFloorMegabytes??0:0,installFlight?policy.estimates.installFloorMegabytes??0:0),floor=estimate.floorMegabytes,sized=(ratioBasisPoints:number)=>sizeHostNeedV1(policy,learned,prioritized,ask.lineage,capacity,now(),{estimate,ratioBasisPoints,floorMegabytes:floor,planFloorMegabytes:planFloor,rampFrom:base}),bound=<R extends HostRequestV1>(row:R):R=>ask.operation==="cargo"?boundCargoRequestV1(row,Math.floor(capacity*policy.estimates.maximumShareBasisPoints/10000),cargoUnitlessPeakV1(measuredHostPeakV1(policy,learned,ask.lineage,now()),ask.lineage[1]?.split(":")[1]),ask.lineage[1]?.split(":")[1]):row;
 const taught=fixed&&!light&&observed===undefined?hostTaughtFixedMegabytesV1(policy,learned,ask.lineage,prioritized.fixedMegabytes,now()):prioritized.fixedMegabytes,request=fixed?taught>prioritized.fixedMegabytes?{...prioritized,fixedMegabytes:taught,minimumMegabytes:taught}:prioritized:bound(sized(estimate.ratioBasisPoints)),growth=!fixed&&estimate.growRatioBasisPoints<estimate.ratioBasisPoints?bound(sized(estimate.growRatioBasisPoints)):request;
 if(!fixed&&estimate.floorMegabytes>estimate.phases.execution!.megabytes)write(formatHostCapacityV1(resolveHostCapacityLanguageV1(environment),"phased",{operation:ask.operation,percent:Math.round(estimate.ratioBasisPoints/100),samples:estimate.samples,floor:estimate.floorMegabytes,phase:(estimate.phases.plan?.megabytes??0)>=(estimate.phases.assembly?.megabytes??0)?"plan":"assembly"}));
 else if(!fixed&&estimate.samples>0)write(formatHostCapacityV1(resolveHostCapacityLanguageV1(environment),"estimated",{operation:ask.operation,percent:Math.round(estimate.ratioBasisPoints/100),samples:estimate.samples}));
 const leaf=ask.lineage[ask.lineage.length-1]!,forecastable=ports.forecast!==false&&tool==="bazel"&&policy.operations.find(row=>row.name===ask.operation)?.forecast===true,forecast=forecastable||client?forecastHostQuietV1(policy,learned,leaf,now()):undefined,small=forecast!==undefined&&forecast.megabytes<growth.fixedMegabytes+growth.preferredJobs*growth.perJobMegabytes,planReservation=!nativeMaintenanceRecovery&&projection!==undefined&&projection<request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes,quiet=small&&(client||forecast!.quiet),admission=planReservation?quietHostRequestV1({...request,operation:"task-plan"},{quiet:true,megabytes:projection,rampMilliseconds:0,samples:0,shareBasisPoints:0}):quiet?quietHostRequestV1(growth,forecast!):request;
 if(quiet&&!client)write(forecast!.followUpMilliseconds===undefined?formatHostCapacityV1(resolveHostCapacityLanguageV1(environment),"quiet",{operation:ask.operation,samples:forecast!.samples,percent:Math.round(forecast!.shareBasisPoints/100),reserved:admission.fixedMegabytes,full:growth.fixedMegabytes+growth.preferredJobs*growth.perJobMegabytes}):formatHostCapacityV1(resolveHostCapacityLanguageV1(environment),"quietFollowUp",{operation:ask.operation,seconds:Math.round(forecast!.followUpMilliseconds/1000),reserved:admission.fixedMegabytes,full:growth.fixedMegabytes+growth.preferredJobs*growth.perJobMegabytes}));
 let breached:JobOutcomeV1|undefined;
 const startedMs=now(),hostWardenOutgrownV1=async(since:number,at:number):Promise<number>=>{try{const {readHostWardenCancelsBelowV1}=await import("../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");return hostOutgrownPeakV1(readHostWardenCancelsBelowV1(process.pid,since,undefined,at));}catch{return 0;}};
 const learn=async(run:HostRunV1)=>{
  if(planReservation||observed)return;
  run=hostRunAfterNeedV1(learnedRunAfterOutcomeV1(run,breached),run.needMegabytes);
  const cut=await hostWardenOutgrownV1(startedMs,now());
  if(cut>run.peakMegabytes)run={...run,peakMegabytes:cut,limited:true};
  const code=(ports.exitCode??(()=>process.exitCode))(),status=run.status==="ok"&&code!==undefined&&code!==null&&Number(code)!==0?"failed" as const:run.status,defaultMegabytes=Math.max(1,base.fixedMegabytes+run.jobs*base.perJobMegabytes);
  const forecasted=run.executed===undefined?undefined:{executed:run.executed||!client&&forecast!==undefined&&run.peakMegabytes>forecast.megabytes,peakMegabytes:run.peakMegabytes,activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs};
  if(forecasted!==undefined&&!forecasted.executed){if(status==="ok")await updateHostEstimateStoreV1(directory,policy,store=>recordHostForecastV1(policy,store,leaf,forecasted),{now});return;}
  if(!learnableHostRunV1(status,{limited:run.limited===true,pressured:run.pressured===true,overran:run.peakMegabytes>defaultMegabytes}))return;
  await updateHostEstimateStoreV1(directory,policy,store=>{const next=recordHostPhasesV1(policy,store,ask.lineage,ask.operation,defaultMegabytes,{...run,...excluded.length>0&&run.phases?{phases:run.phases.filter(row=>!excluded.includes("phase:"+row.phase))}:{},keepPeak:true,ceilingMegabytes:hostLearnCeilingV1(policy,capacity,hostClassCeilingV1(policy,leaf)),rebuildCeilingMegabytes:Math.floor(capacity*policy.estimates.rebuildShareBasisPoints/10000)});return forecasted!==undefined&&status==="ok"?recordHostForecastV1(policy,next,leaf,forecasted):next;},{now});
 };
 const waiting=ports.control?undefined:createCapacityControlV1(),tasks=request.perJobMegabytes>0,deferring=quiet&&client;
 try{
  return await withHostCapacityV1({park:parkGrantForRestartV1,...ports,immediate,learn,...observed?{}:{resize:createHostPhaseResizerV1(policy,base,estimate,capacity)},directory,policy,request:immediate&&admission.prerequisite===true?{...admission,prerequisite:false}:admission,...planReservation?{upgrade:request}:forecastable||quiet?{upgrade:growth}:{},...deferring?{quietUpgradeRequiresRequest:true}:{},control:ports.control??waiting!.control,environment,session:hostSession},async handle=>{
   waiting?.dispose();
   if(terminalHook&&handle.inherited&&handle.reservedMegabytes<script.megabytes)throw refuseBuildV1("invalid","host-capacity.the-inherited-grant-cannot-fund-the-devcontainer");
   const previous=Object.fromEntries([...Object.keys(handle.environment),"SEMIO_BUILD_PARALLEL"].map(key=>[key,environment[key]]));
   Object.assign(environment,handle.environment,tasks?{SEMIO_BUILD_PARALLEL:String(handle.jobs)}:{});
   try{
    const invoke=()=>body({args:tasks&&!deferring&&!planReservation?grantedBuildArgumentsV1(args,ask.operation,handle.jobs):args,handle,limit:grantJobLimitV1(handle),report:outcome=>{breached=outcome;}});
    if(!observed)return await invoke();
    if(handle.bypassed||!inspection!.cargoInspectionGrantMatchesV1(environment,handle.id,observed,policy))throw refuseBuildV1("invalid","host-capacity.exact-cargo-inspection-capacity-grant-required");
    return await invoke();
   }
   finally{for(const [key,value] of Object.entries(previous))if(value===undefined)delete environment[key];else environment[key]=value;}
  },fleetAdmission===undefined?undefined:async signal=>{
   const fan=await fleetAdmission(fleetEnvironment,{...ports.offloadAdmission,signal,doorRefused:true}).catch(()=>undefined);
   return fan===undefined?undefined:()=>{waiting?.dispose();return runWithFleet();};
  });
 }finally{waiting?.dispose();}
 }finally{booking?.release(bodyEnded&&Number((ports.exitCode??(()=>process.exitCode))()??0)===0);if(bodyStarted&&!readSettled)await relief?.();}
}

/** ⛓️ How many times one invocation is run again after the gate preempted it to break a memory hold-and-wait before the preemption is raised to the caller. */
export const PREEMPTED_RERUNS_V1=5;

/** ⏱️ How long a preempted attempt must have run to count as progress (the preemption grace of the gate): such an attempt finished work that stays cached, so it does not use up one of the `reruns`. */
export const PREEMPTED_PROGRESS_MILLISECONDS_V1=30000;

/** 🧱️ The most attempts one invocation gets, progress or not, as a multiple of `reruns`, so a run that is preempted for ever still ends. */
export const PREEMPTED_ATTEMPTS_FACTOR_V1=4;

/** 🔁️ Runs `attempt` again at once while the gate preempts it (its grant was released, the units it finished stay in the unit cache, so a rerun loses no compile work), at most `reruns` times that made no progress (an attempt that ran at least `PREEMPTED_PROGRESS_MILLISECONDS_V1` is progress and is free, within `PREEMPTED_ATTEMPTS_FACTOR_V1` times `reruns` attempts in all); every other outcome and every other error passes through. The preemption reached this process as a termination signal whose grace exit is cancelled before the rerun starts, so the exit armed by the preemption never ends the run that replaced it. */
export async function rerunPreemptedV1<T>(attempt:(number:number)=>Promise<T>,ports:Readonly<{write?:(line:string)=>void;environment?:NodeJS.ProcessEnv;reruns?:number;reprieve?:()=>number;now?:()=>number}>={}):Promise<T>{
 const reruns=ports.reruns??PREEMPTED_RERUNS_V1,now=ports.now??Date.now;let wasted=0;
 for(let number=0;;number++){
  const started=now();
  try{return await attempt(number);}
  catch(error){
   if((error as {code?:unknown}|null)?.code!=="capacity-preempted"||wasted>=reruns||number>=reruns*PREEMPTED_ATTEMPTS_FACTOR_V1)throw error;
   if(now()-started<PREEMPTED_PROGRESS_MILLISECONDS_V1)wasted++;
   (ports.reprieve??reprieveScriptProcessTerminationsV1)();
   const environment=ports.environment??process.env;
   (ports.write??(line=>process.stderr.write(line+"\n")))(resolveHostCapacityLanguageV1(environment)==="de"?`[capacity] Lauf nach Verdrängung erneut gestartet (${wasted}/${reruns}): fertige Einheiten kommen aus dem Cache`:`[capacity] running again after preemption (${wasted}/${reruns}): finished units come from the cache`);
  }
 }
}

/** 🤝️ The answer of an invocation that never ran here because it joined the identical shared run of another agent: that run's exit (`ok`, `failed`, `cancelled`, `memory-exceeded`, ...) and the job and ticket of the scheduler that served it. `code` is the numeric exit code of that run and `output` the directory it wrote its generated output to, when it recorded them. */
export type BuildCapacityJoinedV1=Readonly<{kind:"joined";exit:string;code?:number;output?:string;jobId?:string;ticket?:string}>;

/** 🔎️ Whether an admission answered with the joined run of another agent instead of the result of its body. */
export const isBuildCapacityJoinedV1=(value:unknown):value is BuildCapacityJoinedV1=>typeof value==="object"&&value!==null&&(value as {kind?:unknown}).kind==="joined";

/** 🧱️ The result of a body that can only have run here (a command that never joins a shared run): a joined answer is a defect and fails loudly, in English and German, instead of passing on as a result. */
export function requireRanHereV1<T>(outcome:T|BuildCapacityJoinedV1):T{
 if(!isBuildCapacityJoinedV1(outcome))return outcome;
 const lines:string[]=[];reportBuildCapacityJoinedV1(outcome,line=>lines.push(line));
 throw Error(lines.join("\n"));
}

/** 🔢️ The process exit code of a joined run: the code the shared run recorded, else 0 when it succeeded, 130 when it was cancelled, 1 for every other end. */
export const buildCapacityJoinedExitV1=(joined:BuildCapacityJoinedV1):number=>joined.code??(joined.exit==="ok"?0:joined.exit==="cancelled"?130:1);

/** 📣️ Says in English and German which run served a joined invocation and how it ended (with the failure notice when it did not succeed), and returns the exit code to end with. */
export function reportBuildCapacityJoinedV1(joined:BuildCapacityJoinedV1,write:(line:string)=>void):number{
 const values={jobId:joined.jobId??"-",exit:joined.exit};
 for(const language of ["en","de"] as const){write(schedulerTextV1(language,"sharedJoined",values));if(joined.exit!=="ok"||joined.code!==undefined&&joined.code!==0)write(schedulerTextV1(language,"sharedFailed"));if(joined.output!==undefined)write(schedulerTextV1(language,"sharedOutput",{code:buildCapacityJoinedExitV1(joined),output:joined.output}));}
 return buildCapacityJoinedExitV1(joined);
}

/** 🎫️ The host-only reservation of a bounded command preparation. */
type CommandPreparationCapacityV1=HostCapacityPortsV1&Readonly<{environment:NodeJS.ProcessEnv;megabytes:number;write:(line:string)=>void;signal?:AbortSignal;directory?:string;policy?:HostCapacityPolicyV1}>;

/** 🔎️ Holds host memory for a command input read and releases it before execution is scheduled. A live funded inherited grant can serve the read without a new reservation. */
export async function withCommandFingerprintCapacityV1<T>(
 input:CommandPreparationCapacityV1,
 work:(signal:AbortSignal)=>Promise<T>,
):Promise<T|undefined>{
 return withCommandPreparationCapacityV1({...input,label:"command fingerprint",step:"fingerprint"},work);
}

/** ✅️ Says that this text leaves a grant brought from outside to the request that waited for it: a command goes outside only when every part it needs says so, because files reach a machine one by one.
 * @see ../🚪️door/🔄️restart/🟦️.ts `letWaitOutsideV1` asks */
export const WAITS_OUTSIDE_V1=true;
/** 🪜️ Holds an authenticated host reservation for one preparation and releases it before the caller can start execution. In a command that came back from outside, a preparation is left out while the grant lies ready for the command itself, so it is not held for a second reading. */
export async function withCommandPreparationCapacityV1<T>(
 input:CommandPreparationCapacityV1&Readonly<{step?:"fingerprint";label:string;requireInherited?:boolean;retainReservation?:boolean}>,
 work:(signal:AbortSignal,grantEnvironment:Readonly<Record<string,string>>)=>Promise<T>,
):Promise<T|undefined>{
 const {environment,megabytes,write,signal}=input,policy=input.policy??BUILD_HOST_CAPACITY_POLICY_V1;
 signal?.throwIfAborted();
 const directory=input.directory??hostCapacityDirectoryV1(environment),addressed={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory};
 const offer=(globalThis as unknown as Record<symbol,HostQueuePortV1|undefined>)[Symbol.for("semio.hostQueueOutside.v1")]?.offer(addressed,directory,{operation:"command",label:input.label}),handover=environment.SEMIO_HOST_CAPACITY_HANDOVER!==undefined&&offer!=="mine";
 if(offer==="later")return undefined;
 if(offer==="mine")delete environment.SEMIO_HOST_CAPACITY_HANDOVER;
 if(input.requireInherited){
  const ownGrant=environment.SEMIO_HOST_CAPACITY_GRANT;
  if(ownGrant===undefined)return undefined;
  const valid=readLiveHostCapacityReservationV1(addressed,policy);
  if(valid===undefined||valid.id!==ownGrant||valid.reservedMegabytes<megabytes)return undefined;
 }else if(handover&&readLiveHostCapacityReservationV1(addressed,policy)===undefined)return undefined;
 const own=handover?{...addressed,SEMIO_HOST_CAPACITY_HANDOVER:undefined}:addressed;
 const waiting=createCapacityControlV1(),stop=signal?AbortSignal.any([signal,waiting.control.signal]):waiting.control.signal;
 const control={...waiting.control,signal:stop},session=currentAgentSessionV1({environment:own});
 const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,
  fixedMegabytes:megabytes,minimumMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,label:input.label,...input.retainReservation?{retainReservation:true}:{}};
 try{
  const {readHostWardenStateV1}=await import("../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");
  return await withHostCapacityV1({...input,...input.requireInherited?{immediate:true}:{},directory,environment:own,policy,request,control,write,
   warden:input.warden??(()=>readHostWardenStateV1(directory)),
   session:{address:agentSessionAddressV1(session),weight:session.budget.weight}},async handle=>{
   if(handle.bypassed||handle.reservedMegabytes<megabytes||input.requireInherited&&!handle.inherited)return undefined;
   if(handle.inherited){
    const held=readLiveHostCapacityReservationV1({...own,...handle.environment},policy);
    if(held?.id!==handle.id||held.reservedMegabytes<megabytes)return undefined;
   }
   const active=handle.preempted?AbortSignal.any([stop,handle.preempted]):stop;
   active.throwIfAborted();
   return work(active,handle.environment);
  });
 }finally{waiting.dispose();}
}

/** 🚪️ Runs an invocation under the machine-wide capacity grant (see `admitBuildCapacityV1`) and again, at once, when the gate preempted its grant to break a memory hold-and-wait: the body is told through the handle, its child processes end, the grant is released and the whole invocation is admitted anew (`rerunPreemptedV1`). A shared cargo invocation that joined the identical run of another agent never runs the body here: it resolves with a {@link BuildCapacityJoinedV1} that carries the exit of that run (a caller reports it with {@link reportBuildCapacityJoinedV1}, so a joined failure is never taken for success). */
export async function withBuildCapacityV1<T>(...[args,environment,body,ports]:Parameters<typeof admitBuildCapacityV1<T>>):Promise<T|BuildCapacityJoinedV1>{
 const run=async(signal?:AbortSignal,scheduledLabel?:string):Promise<T>=>{
  const waiting=signal&&!ports?.control?createCapacityControlV1():undefined,base=ports?.control??waiting?.control;
  const linked=signal&&base?new AbortController():undefined,releases=linked?[followAbort(linked,base!.signal),followAbort(linked,signal)]:[],control=linked?Object.freeze({...base!,signal:linked.signal}):base;
  try{return await rerunPreemptedV1(()=>admitBuildCapacityV1(args,environment,async granted=>{
   let result:T,failure:unknown,failed=false;
   try{result=await body({...granted,...signal?{signal}:{}});}catch(error){failed=true;failure=error;}
   if(granted.handle?.preempted?.aborted===true)throw Object.assign(hostCapacityErrorV1("capacityPreempted",{operation:granted.handle.plan.id},environment),{code:"capacity-preempted"});
   if(failed)throw failure;
   signal?.throwIfAborted();
   return result!;
  },{...ports,...control?{control}:{},...scheduledLabel===undefined?{}:{[scheduledInspectionLabelV1]:scheduledLabel}}),{environment,...ports?.write===undefined?{}:{write:ports.write}});}finally{waiting?.dispose();for(const release of releases)release();}
 };
 if(!args.includes("cargo")||ports?.directory!==undefined&&ports.store===undefined)return run();
 const cargoArgs=(await import("../🧭️invocation/🟦️.ts")).parseBuildInvocationV1(args,environment).args;
 if(cargoArgs[0]!=="cargo"||lightCargoResolutionV1(cargoArgs))return run();
 const{SCHEDULED_JOB_V1}=await import("../🗓️scheduler/🎟️ticket/🟦️.ts");
 const signal=ports?.control?.signal;
 if(environment[SCHEDULED_JOB_V1]!==undefined)return run(signal??new AbortController().signal);
 const{runScheduledInvocationV1,planScheduledCargoV1}=await import("../🧭️invocation/🗓️schedule/🟦️.ts"),directory=ports?.cwd??process.cwd();
 const policy=ports?.policy??BUILD_HOST_CAPACITY_POLICY_V1;
 const proposed=await observeBuildCargoInspectionV1(cargoArgs,environment,policy,ports??{});
 const schedule=async(inspection?:NonNullable<typeof proposed>):Promise<T|BuildCapacityJoinedV1>=>{
  signal?.throwIfAborted();
  const inspectionPolicy=inspection?.inspection.cargoInspectionCapacityV1;
  const write=ports?.write??(line=>process.stderr.write(line+"\n"));
  const scaled=inspection===undefined?await withCommandFingerprintCapacityV1({...ports,environment,write,policy,
   megabytes:(ports?.store?.policy??SCHEDULER_POLICY_V1).fingerprintMegabytes,...signal?{signal}:{}},async admitted=>{
   const{findWorkspaceRoot}=await import("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
   const{cargoPlanInWorkerV1}=await import("../🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts");
   return cargoPlanInWorkerV1(ports?.repositoryRoot??findWorkspaceRoot(directory),directory,args,environment,admitted,ports?.cargoGraph);
  })??await planScheduledCargoV1(directory,directory,args,environment,null):undefined;
  const fingerprint=inspection===undefined?scaled!.fingerprint:inspection.label.slice(inspection.inspection.cargoInspectionCapacityV1.prefix.length);
  const megabytes=policy.kinds.script.megabytes;
  const estimate=inspectionPolicy===undefined?undefined:{class:inspectionPolicy.schedulerClass,floorMegabytes:megabytes,limitMegabytes:megabytes};
  let result:T|undefined,ran=false as boolean,joined!:BuildCapacityJoinedV1;
  const outcome=await runScheduledInvocationV1({args,fingerprint,workspace:directory,environment,write,
   work:async context=>{ran=true;result=await run(context.signal,inspection?.label);const code=Number((ports?.exitCode??(()=>process.exitCode))()??0),output=environment.SEMIO_TEST_ARTIFACT_DIR;return{...Number.isInteger(code)&&code>=0&&code<=255?{code}:{},...output?{output}:{}};},...signal===undefined?{}:{signal},
   ...estimate===undefined?scaled===undefined?{}:{...scaled.class?{class:scaled.class}:{},estimate:scaled.estimate}:{estimate,privateOutput:true as const},...ports?.store===undefined?{}:{store:ports.store}});
  signal?.throwIfAborted();
  if(!ran){joined={kind:"joined",exit:outcome.exit,...outcome.code===undefined?{}:{code:outcome.code},...outcome.output===undefined?{}:{output:outcome.output},...outcome.jobId===undefined?{}:{jobId:outcome.jobId},...outcome.ticket===undefined?{}:{ticket:outcome.ticket}};}
  else if(outcome.exit!=="ok")throw Error(schedulerTextV1("en","sharedFailed")+"\n"+schedulerTextV1("de","sharedFailed"));
  return ran?result as T:joined;
 };
 try{return await schedule(proposed);}
 catch(error){if(!(error instanceof CargoInspectionScheduleChangedV1))throw error;return schedule();}
}

/** 🚪️ Runs `body` under the grant of {@link reserveRootCommandCapacityV1} and releases it after, whatever the body does. A resident server (`background`, see `residentServerV1`) starts at once and asks for its grant in the background: its handshake never waits for host memory, the wait keeps its progress lines (a gate waiter is not an unadmitted tree for the warden) and ends with the body.
 * @see ./🛰️resident-servers/🟦️.ts */
export async function withRootCommandCapacityV1<T>(label:string,body:(environment:Readonly<Record<string,string>>,pending:Promise<Readonly<Record<string,string>>>,service:Readonly<{serve:()=>Promise<boolean>;rebuild:(signal?:AbortSignal)=>Promise<boolean>}>)=>Promise<T>,input:HostCapacityPortsV1&Readonly<{megabytes?:number;environment?:NodeJS.ProcessEnv;directory?:string;policy?:HostCapacityPolicyV1;write?:(line:string)=>void;signal?:AbortSignal;background?:boolean;noticeMilliseconds?:number;retainReservation?:boolean;service?:boolean}>={}):Promise<T>{
 const{background,noticeMilliseconds,...ports}=input,reservation=reserveRootCommandCapacityV1({...ports,label,requireAdmission:true});let grantId:string|undefined;
 const pending=reservation.granted.then(grant=>{if(!grant)throw refuseCapacityV1("cancelled","root-wait-cancelled");grantId=grant.environment?.SEMIO_HOST_CAPACITY_GRANT;return grant.environment??{};});
 void pending.catch(()=>undefined);
 let notice:ReturnType<typeof setTimeout>|undefined,admitted:Readonly<Record<string,string>>={};
 try{
  if(background===true){
   const environment=input.environment??process.env,write=input.write??(line=>process.stderr.write(line+"\n"));
   notice=setTimeout(()=>write(residentServerNoticeV1(label,environment)),noticeMilliseconds??1000);notice.unref();
   void pending.then(()=>clearTimeout(notice),()=>clearTimeout(notice));
  }else{
   admitted=await pending;
   if(ports.signal?.aborted)throw refuseCapacityV1("cancelled","root-wait-cancelled",{}, {cause:ports.signal.reason});
  }
  return await body(admitted,pending,Object.freeze({serve:reservation.serve,rebuild:reservation.rebuild}));
 }finally{clearTimeout(notice);if(input.service===true&&grantId!==undefined)await learnResidentFootprintV1(label,grantId,input);reservation.release();await reservation.ended();}
}

/** 🎻️ Holds the React playground coordinator's resident memory while its children acquire their own grants. */
export async function withOrchestratorCapacityV1<T>(label: string, megabytes: number, body: () => Promise<T>, input: HostCapacityPortsV1 & Readonly<{ environment?: NodeJS.ProcessEnv; directory?: string; policy?: HostCapacityPolicyV1; write?: (line: string) => void; signal?: AbortSignal }> = {}): Promise<T> {
 const environment = input.environment ?? process.env;
 const policy = input.policy ?? BUILD_HOST_CAPACITY_POLICY_V1;
 const waiting = createCapacityControlV1();
 const signal = input.signal ? AbortSignal.any([input.signal, waiting.control.signal]) : waiting.control.signal;
 const session = currentAgentSessionV1({ environment });
 const request: HostRequestV1 = {
  id: newHostCapacityIdV1(), operation: "command", priority: "interactive", label,
  minimumJobs: 1, preferredJobs: 1, fixedMegabytes: megabytes, perJobMegabytes: 0,
  cpuPerJob: 1, retainReservation: true,
 };
 try {
  signal.throwIfAborted();
  return await withHostCapacityV1({
   ...input, directory: input.directory ?? hostCapacityDirectoryV1(environment), environment, policy,
   request: { ...request, quiet: true, rampSlot: false }, upgrade: request, quietUpgradeRequiresRequest: true,
   control: { ...waiting.control, signal }, observe: input.observe ?? (async () => Math.ceil(process.memoryUsage.rss() / 1048576)),
   session: { address: agentSessionAddressV1(session), weight: session.budget.weight },
  }, body);
 } finally {
  waiting.dispose();
 }
}

/** ⏳️ Starts the ordinary root reservation only when independently admitted startup work needs it. */
export async function withLazyRootCommandCapacityV1<T>(label:string,body:(environment:Readonly<Record<string,string>>,pending:()=>Promise<Readonly<Record<string,string>>>)=>Promise<T>,input:HostCapacityPortsV1&Readonly<{megabytes?:number;environment?:NodeJS.ProcessEnv;directory?:string;policy?:HostCapacityPolicyV1;write?:(line:string)=>void;signal?:AbortSignal;retainReservation?:boolean;learn?:(run:HostRunV1)=>void|Promise<void>}>={}):Promise<T>{
 let reservation:ReturnType<typeof reserveRootCommandCapacityV1>|undefined,pending:Promise<Readonly<Record<string,string>>>|undefined,live=true,completed=false;
 const {learn,...ports}=input;
 const start=():Promise<Readonly<Record<string,string>>>=>{
  if(!live)return Promise.reject(refuseCapacityV1("cancelled","root-wait-cancelled"));
  if(!pending){reservation=reserveRootCommandCapacityV1({...ports,...learn===undefined?{}:{learn:async(run:HostRunV1)=>{if(completed)await learn(run);}},label,requireAdmission:true});pending=reservation.granted.then(grant=>{if(!grant)throw refuseCapacityV1("cancelled","root-wait-cancelled");return grant.environment??{};});void pending.catch(()=>undefined);}
  return pending;
 };
 try{const result=await body({},start);completed=true;return result;}finally{live=false;reservation?.release();await reservation?.ended();}
}

/** 🎓️ Teaches the class of a resident service the resident memory its grant held when it ended (never the flat reservation it asked for), so the next start books what the service measurably holds.
 * @see ./🛰️resident-servers/🟦️.ts `residentServiceReservationV1` */
export async function learnResidentFootprintV1(label:string,grantId:string,input:Readonly<{environment?:NodeJS.ProcessEnv;directory?:string;policy?:HostCapacityPolicyV1}>):Promise<void>{
 const policy=input.policy??BUILD_HOST_CAPACITY_POLICY_V1,environment=input.environment??process.env,held=readLiveHostGrantV1(input.directory===undefined?environment:{...environment,SEMIO_HOST_CAPACITY_DIRECTORY:input.directory},grantId,policy);
 if(held===undefined||typeof held.observedMegabytes!=="number"||held.observedMegabytes<=0)return;
 const {residentServiceLineageV1}=await import("./🛰️resident-servers/🟦️.ts"),at=Date.now();
 await updateHostEstimateStoreV1(input.directory??hostCapacityDirectoryV1(environment),policy,store=>recordHostOutcomeV1(policy,store,residentServiceLineageV1(label.replace(/^root:/u,"").split(" ")),{operation:"interactive-service",jobs:1,peakMegabytes:held.observedMegabytes!,defaultMegabytes:held.reservedMegabytes,activeMilliseconds:Math.max(1,at-held.admittedAtMs),peakAtMilliseconds:Math.max(1,at-held.admittedAtMs),endedAtMs:at,keepPeak:true}),{now:()=>at}).catch(()=>false);
}
