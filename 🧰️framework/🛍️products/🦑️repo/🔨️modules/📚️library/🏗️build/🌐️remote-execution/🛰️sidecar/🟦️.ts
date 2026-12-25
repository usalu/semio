import {raiseRemoteCacheFileLimitCommandV1} from "../../🌐️remote-cache/📏️fd-budget/🟦️.ts";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {createSidecarClosureWatchV1,createSidecarRestartDebounceV1,type SidecarClosureMemoryV1,type SidecarRestartPolicyV1,type SidecarRestartRateV1} from "./🧮️closure/🟦️.ts";
import {sidecarRuntimeFilesV1,sidecarRuntimeKeepV1,sidecarRuntimeKeptV1} from "./🧮️closure/🌳️runtime/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {applyServicePriorityV1,servicePriorityTextV1} from "./🪜️priority/🟦️.ts";
import type {RemoteExecutionSidecarContextV1,RemoteExecutionSidecarRoleV1,SidecarWorkV1} from "./🧰️shared/🟦️.ts";
import {sidecarHandsOverV1,sidecarRetiresAfterHandoverV1} from "./🧰️shared/🟦️.ts";
import {startSidecarDeadlineV1} from "./🪓️deadline/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {createSidecarCodeRecorderV1} from "./📇️code-record/🟦️.ts";
import {readySilenceChildWatchV1,readySilencePolicyV1,readySilenceStatusFileV1} from "./🚦️ready/💔️silence/🟦️.ts";
import {createReadyWatchStatusV1} from "./🚦️ready/💓️beat/📖️watch-status/🟦️.ts";
import {agentBeatFileV1,endReadyChildV1,readReadyBeatV1,readyBeatFileV1,readyRestartDecisionV1,startReadyBeatV1} from "./🚦️ready/💓️beat/🟦️.ts";
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {followRepoInstallationEnvironmentV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🔁️reexec/🟦️.ts";
import {selfReinstallBrakeForRootV1} from "../../✋️holds/🟦️.ts";
import {READY_DRAIN_V1,readyDrainAcknowledgableV1} from "./🤝️ready-drain/🟦️.ts";
import {READY_FALLBACK_POLICY_V1,createReadyFallbackV1,installedRepoGenerationV1,newestSealedSnapshotV1,probeLiveImportV1,stampReadyRecordV1,type ReadySnapshotRefusalV1,type ReadyStartV1} from "./🚦️ready/🪂️sealed-fallback/🟦️.ts";
import {SIDECAR_LISTENER_POLICY_V1,startSidecarListenerWatchV1} from "./🩺️listener-watch/🟦️.ts";
import { sayBuildV1 } from "../../📖️texts/🟦️.ts";
import {clearSidecarCatchUpV1,publishSidecarCatchUpV1,readSidecarAttestationV1,sidecarCatchUpV1} from "./🛌️catch-up/🟦️.ts";
import {SIDECAR_CRASH_POLICY_V1,clearSidecarCrashV1,publishSidecarCrashesV1,readSidecarCrashV1,sidecarCrashLoopV1,sidecarCrashNextV1,sidecarCrashWaitV1,takeSidecarRefusalV1,writeSidecarCrashV1,writeSidecarRefusalV1} from "./🪜️crashes/🟦️.ts";
import{fleetHostReadingV1}from"../../🧠️memory/🟨️.mjs";
import {createHeldPutsWarmerV1,HELD_PUTS_POLICY_V1,publishHeldPutsV1} from "./🧱️held-puts/🟦️.ts";

export {remoteExecutionPortsV1,remoteExecutionWorkerApiV1,sidecarHandsOverV1,sidecarRetiresAfterHandoverV1,settleSidecarSuccessorV1} from "./🧰️shared/🟦️.ts";
export type {RemoteExecutionSidecarContextV1,RemoteExecutionSidecarRoleV1,SidecarWorkV1} from "./🧰️shared/🟦️.ts";

/** 🔬️ The modules a role must import for its sealed snapshot or live tree to count as loadable: the role itself and, for the agent, every role it supervises as a child process (readiness, graph, pool, spool), so a snapshot that carries the agent but not its children is not a place to stand. */
export const SIDECAR_PROBED_MODULES_V1:Readonly<Record<RemoteExecutionSidecarRoleV1,readonly string[]>>=Object.freeze({agent:["👷️agent","🚦️ready","🕸️graph","🏊️pool","📮️spool"],scheduler:["🗓️scheduler"],cache:["🗄️cache"],graph:["🕸️graph"],pool:["🏊️pool"],ready:["🚦️ready"],spool:["📮️spool"],health:["🏥️health"]});

const ROLE_MODULES:Readonly<Record<RemoteExecutionSidecarRoleV1,string>>={agent:"👷️agent",scheduler:"🗓️scheduler",cache:"🗄️cache",graph:"🕸️graph",pool:"🏊️pool",ready:"🚦️ready",spool:"📮️spool",health:"🏥️health"};

/** 🕰️ The measured numbers of a restart: how often the closure is looked at, the quiet period, the maximum deferral and the grace for the work in flight. See `./🧬️schema/🔣️.json`. */
export const sidecarRestartPolicyV1=Object.freeze({...schema.definitions.Restart.const});

/** ♻️ The restart numbers of one role: the common ones, overridden by the role's own entry (`pool` restarts within seconds, `ready` never defers for its stage in flight because the next child adopts it). */
export function sidecarRestartPolicyForV1(role:string):typeof sidecarRestartPolicyV1&Readonly<{serveDeferralMilliseconds:number;drainMilliseconds?:number;drainPollMilliseconds?:number;handoverMilliseconds?:number;handoverRetryAfterMilliseconds?:number;busyPollMilliseconds?:number;busyWaitMilliseconds?:number;successorScan?:string}>{
 return role==="pool"?{...sidecarRestartPolicyV1,...sidecarRestartPolicyV1.pool}:role==="ready"?{...sidecarRestartPolicyV1,...sidecarRestartPolicyV1.ready}:role==="agent"?{...sidecarRestartPolicyV1,...sidecarRestartPolicyV1.agent}:role==="cache"?{...sidecarRestartPolicyV1,...sidecarRestartPolicyV1.cache}:sidecarRestartPolicyV1;
}

/** 🎯️ The files matched by `own` follow the role's restart rule. Other dependencies follow `foreign`. The cache owns the volume recovery runtime and writer policy it invokes to restore write admission. @see ./🧬️schema/🔣️.json */
export type SidecarRestartScopeV1=Readonly<{own:readonly string[];foreign:SidecarRestartPolicyV1&Readonly<{minimumIntervalMilliseconds:number}>}>;

/** 🎯️ The scope of one role from the schema. */
export function sidecarRestartScopeV1(role:string):SidecarRestartScopeV1{
 const scope=sidecarRestartPolicyV1.scope as unknown as Readonly<{own:Readonly<Record<string,readonly string[]>>;foreign:Readonly<Record<string,SidecarRestartScopeV1["foreign"]>>}>;
 const rule=sidecarRestartPolicyForV1(role);
 return {own:scope.own[role]??[],foreign:scope.foreign[role]??{quietMilliseconds:rule.quietMilliseconds,maximumDeferralMilliseconds:rule.maximumDeferralMilliseconds,minimumIntervalMilliseconds:rule.minimumIntervalMilliseconds}};
}

/** 🔕️ The fragments of the files that this role's process loads but never runs (the launcher and the readiness role are in the same module graph): an edit of one never restarts the role, because the process would run exactly what it ran before. @see ./🧬️schema/🔣️.json `scope.inert` */
export function sidecarInertFragmentsV1(role:string):readonly string[]{
 const scope=sidecarRestartPolicyV1.scope as unknown as Readonly<{inert?:Readonly<Record<string,readonly string[]>>}>;
 return scope.inert?.[role]??[];
}

/** 🔕️ Whether a file is inert for the role (see {@link sidecarInertFragmentsV1}). */
export function sidecarInertPathV1(inert:readonly string[],path:string):boolean{
 const text=path.replaceAll("\\","/");
 return inert.some(fragment=>text.includes(fragment));
}

/** 📈️ The edit-rate stretch of the debounce of one role, when the schema gives the role one (the roles that hand over without a loss). */
export function sidecarRestartRateOfV1(role:string):SidecarRestartRateV1|undefined{
 const rate=sidecarRestartPolicyV1.editRate as unknown as Readonly<{roles:readonly string[]}&SidecarRestartRateV1>;
 return rate.roles.includes(role)?{windowMilliseconds:rate.windowMilliseconds,samples:rate.samples,gapFactor:rate.gapFactor,quietCeilingMilliseconds:rate.quietCeilingMilliseconds,maximumFactor:rate.maximumFactor,maximumCeilingMilliseconds:rate.maximumCeilingMilliseconds}:undefined;
}

/** 🎯️ Whether a file is the own code of a role (its path holds one fragment of `scope.own` of the role), the question that decides which rule of restart an edit of it follows. */
export function sidecarOwnPathV1(own:readonly string[],path:string):boolean{
 const text=path.replaceAll("\\","/");
 return own.some(fragment=>text.includes(fragment));
}

const REASON_KEYS:Readonly<Record<string,"reasonQuiet"|"reasonMaximum"|"reasonServed"|"reasonServeMaximum">>={quiet:"reasonQuiet",maximum:"reasonMaximum",served:"reasonServed",serveMaximum:"reasonServeMaximum"};

/** 🔔️ One message of the restart texts, English and German in one line (the reason is named in both languages). */
export function sidecarRestartTextV1(key:keyof typeof schema.definitions.Texts.const.en,fields:Readonly<Record<string,string|number>>={}):string{
 const fill=(language:"en"|"de"):string=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>name==="reason"?schema.definitions.Texts.const[language][REASON_KEYS[String(fields.reason)]??"reasonQuiet"]:String(fields[name]??""));
 return `${fill("en")} / ${fill("de")}`;
}

/** ♻️ Everything the restart of a sidecar needs: the watch over its closure, the policy, what to do when the restart is due (`begin`, then `drain` and a later `abort` for the agent, `abort` at once for the others) and where to say it. */
export type SidecarRestartInputV1=Readonly<{role:RemoteExecutionSidecarRoleV1;watch:Pick<ReturnType<typeof createSidecarClosureWatchV1>,"baseline"|"closure"|"changes">&Partial<Pick<ReturnType<typeof createSidecarClosureWatchV1>,"ownBaseline">>;policy:SidecarRestartPolicyV1&Readonly<{foreign?:SidecarRestartScopeV1["foreign"];graceMilliseconds:number;serveDeferralMilliseconds?:number;progressStallMilliseconds?:number;minimumIntervalMilliseconds?:number;drainMilliseconds?:number;drainPollMilliseconds?:number}>;work?:SidecarWorkV1;verify?:()=>Promise<string|undefined>;begin():void;drain():void;abort():void;handover?:boolean;write(line:string):void;now?:()=>number;after?:(milliseconds:number,run:()=>void)=>void}>;

/** ♻️ Decides, one `tick` at a time, when a sidecar restarts for new code: the closure must differ from the one it started with, stay quiet for the policy's time (a closure edited without a pause restarts after the maximum deferral), then the agent stops taking new work (`drain`) and is aborted when the work in flight is done; after the grace it is aborted only if it serves nothing for other agents, otherwise it waits for those actions to end by their own deadline (`drainMilliseconds` bounds a leaked flag, never a running action's own timeout), the other roles are aborted at once. The graph role, which passes `work`, is different: a code change is not urgent for a process in the middle of a long computation whose results are keyed by the implementation that produced them (the read itself runs under a detached runner and survives any restart; the wait only keeps the server from claiming new work meanwhile), so while `work.busy` the restart waits (`work.restartPending` tells the role to take no new work), for `serveDeferralMilliseconds` at the latest counted from the first change, and happens at once when the role calls `work.wake` after the work ended. It says once that a restart is waiting, with the files, and once why and after how long it restarts. A graph read in flight is not touched by any of this: it runs under a detached runner (`./🕸️graph/🏃️runner`) and the restarted graph server attaches to it again. */
export function createSidecarRestartV1(input:SidecarRestartInputV1):Readonly<{tick():void}>{
 const now=input.now??Date.now,debounce=createSidecarRestartDebounceV1(input.policy,now),foreignDebounce=input.policy.foreign===undefined?undefined:createSidecarRestartDebounceV1(input.policy.foreign,now),after=input.after??((milliseconds,run)=>{setTimeout(run,milliseconds).unref();});
 const work=input.role==="graph"||input.role==="ready"||input.role==="cache"?input.work:undefined,serveMaximum=input.policy.serveDeferralMilliseconds??sidecarRestartPolicyV1.serveDeferralMilliseconds;
 const created=now(),stall=input.policy.progressStallMilliseconds??sidecarRestartPolicyV1.progressStallMilliseconds;let announced:""|"own"|"foreign"="",finished=false,waiting=false,checking:string|undefined,checked:string|undefined,broken:string|undefined,brokenSaid:string|undefined;
 const holding=(deferred:number):boolean=>{const at=work?.progressAtMs?.();return at===undefined||at===null?deferred<serveMaximum:now()-at<stall;};
 const files=():string=>{const names=input.watch.changes();return names.slice(0,6).join(", ")+(names.length>6?`, +${names.length-6}`:"");};
 const wait=():void=>{waiting=true;work!.restartPending=true;input.write(sidecarRestartTextV1("waitingForServe",{role:input.role,files:files(),minutes:Math.round(serveMaximum/60000)}));};
 const tick=():void=>{
  if(finished)return;
  const seen=input.watch.closure(),own=debounce.observe(seen.ownDigest,input.watch.ownBaseline??input.watch.baseline),foreign=foreignDebounce!==undefined&&own.state==="same"?foreignDebounce.observe(seen.digest,input.watch.baseline):undefined,verdict=foreign??own,limits=foreign!==undefined&&foreign.state!=="same"?{...input.policy,...input.policy.foreign}:input.policy;
  if(verdict.state==="same"){announced="";waiting=false;if(work!==undefined)work.restartPending=false;return;}
  const over=waiting&&!work!.busy;
  if(verdict.state==="deferred"&&!over){
   const source=foreign!==undefined&&foreign.state!=="same"?"foreign":"own";
   if(announced!==source){
    announced=source;
    if(work?.busy===true&&serveMaximum>0)wait();
    else if(work!==undefined){work.restartPending=true;input.write(sidecarRestartTextV1("deferred",{role:input.role,files:files(),quiet:Math.round(limits.quietMilliseconds/1000),maximum:Math.round(limits.maximumDeferralMilliseconds/1000)}));}
    else input.write(sidecarRestartTextV1("deferred",{role:input.role,files:files(),quiet:Math.round(limits.quietMilliseconds/1000),maximum:Math.round(limits.maximumDeferralMilliseconds/1000)}));
   }
   return;
  }
  if(verdict.state==="due"&&(limits.minimumIntervalMilliseconds??0)>now()-created)return;
  if(verdict.state==="due"&&work?.busy===true&&holding(verdict.deferredMilliseconds)){if(!waiting)wait();return;}
  if(verdict.state==="due"&&input.verify!==undefined){
   if(checked!==seen.digest){
    if(checking===undefined){const digest=seen.digest;checking=digest;void input.verify().then(reason=>{checked=digest;broken=reason;},()=>{checked=digest;broken=undefined;}).finally(()=>{checking=undefined;});}
    return;
   }
   if(broken!==undefined){
    if(brokenSaid!==seen.digest){brokenSaid=seen.digest;input.write(sidecarRestartTextV1("waitingForLoadable",{role:input.role,files:files(),problem:broken}));}
    return;
   }
  }
  finished=true;
  const reason=work!==undefined&&serveMaximum>0&&(waiting||work.busy)?work.busy?"serveMaximum":"served":verdict.reason!;
  input.write(sidecarRestartTextV1("restarting",{role:input.role,files:files(),deferred:Math.round(verdict.deferredMilliseconds/1000),reason}));
  input.begin();
  if(input.role!=="agent"&&input.role!=="ready"||input.role==="agent"&&input.handover===true){input.abort();return;}
  if(input.role!=="ready")input.write(sidecarRestartTextV1("draining",{role:input.role,grace:Math.round(input.policy.graceMilliseconds/1000)}));
  input.drain();
  const served=input.work,bound=now()+(input.policy.drainMilliseconds??sidecarRestartPolicyV1.agent.drainMilliseconds),poll=input.policy.drainPollMilliseconds??sidecarRestartPolicyV1.agent.drainPollMilliseconds;
  let told=false;
  const collecting=():boolean=>served?.collecting?.()===true,inFlight=():boolean=>input.role==="ready"?(served?.running??0)>0||collecting():served?.busy===true||served?.childDraining===true;
  const retire=():void=>{
   if(inFlight()&&now()<bound){
    if(!told){told=true;input.write(sidecarRestartTextV1(input.role==="ready"?collecting()?"drainingCollect":"drainingSteps":"drainingServed",{role:input.role,running:served?.running??"?",minutes:Math.round((bound-now())/60000)}));}
    after(poll,retire);return;
   }
   if(inFlight())input.write(sidecarRestartTextV1(input.role==="ready"?"drainStepsBounded":"drainBounded",{role:input.role,running:(served!.running??0)+(collecting()?1:0)||"?",minutes:Math.round((input.policy.drainMilliseconds??sidecarRestartPolicyV1.agent.drainMilliseconds)/60000)}));
   input.abort();
  };
  after(input.role==="ready"?0:input.policy.graceMilliseconds,retire);
 };
 if(work!==undefined)work.wake=tick;
 return Object.freeze({tick});
}

/** 🛰️ Runs one role of the build sidecars until the signal aborts; a role that cannot start (no scheduler published, no credential yet, port taken) throws, and the replica daemon restarts it with back-off. Only the role asked for is loaded, so a process holds (and is restarted for) the code of its own role. */
export async function runRemoteExecutionSidecarV1(role:RemoteExecutionSidecarRoleV1,context:RemoteExecutionSidecarContextV1):Promise<void>{
 if(role==="agent")return (await import("./👷️agent/🟦️.ts")).runAgent(context);
 if(role==="cache")return (await import("./🗄️cache/🟦️.ts")).runCache(context);
 if(role==="graph")return (await import("./🕸️graph/🟦️.ts")).superviseGraphServerV1(context);
 if(role==="pool")return (await import("./🏊️pool/🟦️.ts")).runPool(context);
 if(role==="ready")return (await import("./🚦️ready/🟦️.ts")).runReady(context);
 if(role==="spool")return (await import("./📮️spool/🟦️.ts")).runSpool(context);
 if(role==="health")return (await import("./🏥️health/🟦️.ts")).runHealth(context);
 return (await import("./🗓️scheduler/🟦️.ts")).runScheduler(context);
}

/** 🧭️ The files that make up the code of one role: this module (static imports only) and the role's own module with everything it imports. */
export function remoteExecutionSidecarEntriesV1(role:RemoteExecutionSidecarRoleV1):Readonly<{entries:readonly string[];staticOnly:readonly string[]}>{
 const self=join(import.meta.dir,"🟦️.ts");
 return {entries:[self,join(import.meta.dir,ROLE_MODULES[role],"🟦️.ts"),...sidecarRoleLoadsV1(role)],staticOnly:[self]};
}

/** 🏗️ The build library, the folder that `runtime.loads` of the schema names its modules below. */
const BUILD_LIBRARY=join(import.meta.dir,"..","..");

/** 🧩️ The modules that the dispatcher loads for some roles only, by a dynamic import guarded by the role (`runtime.loads` of the schema: module fragment below the build library and the roles that load it), as absolute paths for one role. A role that is not named neither loads nor watches such a module. */
export function sidecarRoleLoadsV1(role:string):readonly string[]{
 const loads=sidecarRestartPolicyV1.runtime.loads as Readonly<Record<string,readonly string[]>>;
 return Object.entries(loads).filter(([,roles])=>roles.includes(role)).map(([fragment])=>join(BUILD_LIBRARY,...fragment.split("/").filter(part=>part!=="")));
}

/** 🌳️ Whether the restart closure of a role is narrowed to the files its entry loads at run time. */
export const sidecarRuntimeNarrowedV1=(role:string):boolean=>(sidecarRestartPolicyV1.runtime.roles as readonly string[]).includes(role);

/** 🌳️ The watch of a role over the files that its entry really loads at run time (`runtime` of the schema): the bundler of the runtime reaches them from the dispatcher and the role module, leaving out the module of every other role and every module a role does not load, and drops what contributes nothing; the set is kept in the machine state while none of its files changed. A role that is not narrowed, a build that fails (a half-written edit) or one that is too slow watches the whole static closure instead and says so once. */
export async function remoteExecutionSidecarRuntimeWatchV1(role:RemoteExecutionSidecarRoleV1,options:Readonly<{memory?:SidecarClosureMemoryV1;root?:string;say?(line:string):void;keepFile?:string}>={}):Promise<ReturnType<typeof createSidecarClosureWatchV1>>{
 const whole=remoteExecutionSidecarWatchV1(role,options.memory);
 if(!sidecarRuntimeNarrowedV1(role))return whole;
 const {entries}=remoteExecutionSidecarEntriesV1(role),self=entries[0]!,roleModule=entries[1]!,allowed=new Set([roleModule,...sidecarRoleLoadsV1(role)].map(path=>resolve(path))),inert=sidecarInertFragmentsV1(role);
 const kept=options.keepFile===undefined?undefined:sidecarRuntimeKeptV1(options.keepFile,entries);
 let files=kept;
 if(files===undefined){
  const found=await sidecarRuntimeFilesV1({entries:[self,roleModule],timeoutMilliseconds:sidecarRestartPolicyV1.runtime.timeoutMilliseconds,external:(importer,path,dynamic)=>importer===self&&dynamic&&!allowed.has(resolve(path))});
  if("problem" in found){options.say?.(sidecarRestartTextV1("runtimeUnavailable",{role,problem:found.problem}));return whole;}
  files=new Set([...found.files,...entries]);
  if(options.keepFile!==undefined)sidecarRuntimeKeepV1(options.keepFile,files);
 }
 const own=sidecarRestartScopeV1(role).own,narrowed=createSidecarClosureWatchV1(entries,[self],join(import.meta.dir,"..","..",".."),options.memory,{runtime:files,own:path=>sidecarOwnPathV1(own,path),...inert.length===0?{}:{exclude:path=>sidecarInertPathV1(inert,path)}});
 options.say?.(sidecarRestartTextV1("runtimeNarrowed",{role,files:narrowed.closure().files.size,scanned:whole.closure().files.size}));
 return narrowed;
}

/** 🧬️ A watch that says when the code this role runs changed (closure digest over file contents), not when some file of the two modules was touched. */
export function remoteExecutionSidecarWatchV1(role:RemoteExecutionSidecarRoleV1,memory?:SidecarClosureMemoryV1):ReturnType<typeof createSidecarClosureWatchV1>{
 const {entries,staticOnly}=remoteExecutionSidecarEntriesV1(role);
 const own=sidecarRestartScopeV1(role).own;
 const inert=sidecarInertFragmentsV1(role);
 return createSidecarClosureWatchV1(entries,staticOnly,join(import.meta.dir,"..","..",".."),memory,{own:path=>sidecarOwnPathV1(own,path),...inert.length===0?{}:{exclude:path=>sidecarInertPathV1(inert,path)}});
}

/** ⏱️ How long the launcher waits before it starts a crashed child again: it climbs the ladder `ladderMilliseconds` (15 s, 30 s, 1 min, 5 min) one rung per crash in a row and starts again at the first rung once a child ran for `stableMilliseconds`. */
export const REMOTE_EXECUTION_SIDECAR_RESTART_V1=Object.freeze({ladderMilliseconds:SIDECAR_CRASH_POLICY_V1.ladderMilliseconds,stableMilliseconds:SIDECAR_CRASH_POLICY_V1.stableMilliseconds,handoverMilliseconds:120_000,orphanGraceMilliseconds:30_000,handoverRetryAfterMilliseconds:600_000,handoverAttempts:3,handoverRetryMilliseconds:2000,restMilliseconds:undefined as number|undefined,shutdownMilliseconds:sidecarRestartPolicyV1.shutdownMilliseconds,killMarginMilliseconds:5000});

/** 🚦️ What the launcher does after its child ended with `code`: `rest` (the role did its turn and holds no memory until `waitMilliseconds` are over), `code` (it ended for new code) or `crash`. A pure function.
 * @see ./🧪️tests/💤️rest/🧫️fixtures/🔣️.json */
export function sidecarExitV1(role:string,code:number):Readonly<{kind:"rest";waitMilliseconds:number}|{kind:"code"}|{kind:"crash"}>{
 const rest=sidecarRestartPolicyV1.rest,waitMilliseconds=(rest.milliseconds as Readonly<Record<string,number>>)[role];
 return code===75?{kind:"code"}:code===rest.exitStatus&&waitMilliseconds!==undefined?{kind:"rest",waitMilliseconds}:{kind:"crash"};
}

/** 🔁️ The process the replica daemon supervises: a small launcher that runs the role in a child process and starts the child again by itself, a moment later and with the new code, when the child ends because the code it runs changed (exit status 75). A code landing therefore never depends on the daemon's loop to bring the service back (a daemon that is busy for minutes used to leave the cache and the scheduler down after they exited for new code). A child that crashes (a module that is missing for a moment while another landing replaces a folder is the usual cause) is started again by the launcher after a back-off of 1 s doubling to 15 s, with a log line that names the status: the role is back, with its worker, within seconds of the cause going away, instead of after the daemon's own back-off of up to a minute. The launcher ends only when it is told to (SIGTERM) or when the lease of its daemon (`SEMIO_FLEET_SIDECAR_LEASE`, renewed by the daemon every 5 s) was not renewed for `SEMIO_FLEET_SIDECAR_LEASE_MS` (2 h: a Windows daemon needs 10 to 50 minutes to open its tree and restarts for a blocked loop, so a shorter lease ended the readiness supervisor of the worker during every such restart); a daemon that restarts meanwhile adopts the launcher, which proves that it lives and runs the same entry script by its record (`SEMIO_FLEET_SIDECAR_RECORD`, rewritten every 2 s). It forwards SIGTERM and ends a process that is still alive `shutdownMilliseconds` and a margin after it (SIGKILL: a child whose event loop is busy cannot answer SIGTERM, and a stop must end in declared seconds, never in minutes; the state of every role is on disk and resumes at the next start). A role named in `rest.milliseconds` of the schema does one turn and ends with `rest.exitStatus`: the launcher alone stays and starts it again after the declared wait. It keeps no other state. Every child starts with the self-reinstall brake of the declared holds, read at that start (`selfReinstallBrakeForRootV1`), so no `repo` the role runs on a held fleet machine starts a background reinstall. @see ../../✋️holds/🔣️holds.json */
export async function runRemoteExecutionSidecarLauncherV1(role:RemoteExecutionSidecarRoleV1,entry:string,environment:Readonly<Record<string,string|undefined>>,restart:typeof REMOTE_EXECUTION_SIDECAR_RESTART_V1=REMOTE_EXECUTION_SIDECAR_RESTART_V1):Promise<never>{
 const base=environment.SEMIO_FLEET_SIDECAR_LEASE,record=environment.SEMIO_FLEET_SIDECAR_RECORD,protocol=await import("../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts"),startedMs=Date.now(),lease=base===undefined||base===""?undefined:protocol.sidecarLeaseOfV1(base,process.pid);
 type Child=ReturnType<typeof Bun.spawn>;
 let stopping=false,alive=false,child:Child|undefined,successor:Child|undefined,launchedMs=Date.now(),running=entry,switching=false,prepared:ReadyStartV1|undefined,startupCrashes=0,lastEnded:Readonly<{crashes:number;ranMilliseconds:number;exit:number|null}>|null=null;
 const say=(line:string):void=>{process.stderr.write(`${new Date().toISOString()} ${role} handover: ${line}\n`);};
 const shutdown=(restart===REMOTE_EXECUTION_SIDECAR_RESTART_V1?sidecarRestartPolicyForV1(role).shutdownMilliseconds:undefined)??restart.shutdownMilliseconds;
 const end=(target:Child|undefined):void=>{
  if(target===undefined)return;
  try{target.kill("SIGTERM");}catch{}
  const wait=setTimeout(()=>{if(target.exitCode===null&&target.signalCode===null){say(sidecarRestartTextV1("shutdownBounded",{role,seconds:Math.round(shutdown/1000)}));try{target.kill("SIGKILL");}catch{}}},shutdown+restart.killMarginMilliseconds);
  wait.unref();void target.exited.then(()=>{clearTimeout(wait);});
 };
 const retire=(old:Child|undefined):void=>{
  if(old===undefined)return;
  if(!sidecarRetiresAfterHandoverV1(role)){end(old);return;}
  try{old.send({type:"retire"});}catch{end(old);return;}
  const bound=setTimeout(()=>{if(old.exitCode===null&&old.signalCode===null)end(old);},(sidecarRestartPolicyForV1(role).drainMilliseconds??shutdown)+shutdown);
  bound.unref();void old.exited.then(()=>{clearTimeout(bound);});
 };
 const stop=():void=>{stopping=true;if(!alive)process.exit(0);end(successor);end(child);};
 const launch=(extra:Readonly<Record<string,string>>={}):Child=>{
  launchedMs=Date.now();
  const created:Child=Bun.spawn([...raiseRemoteCacheFileLimitCommandV1([process.execPath,running,role])],{windowsHide:true,stdin:"ignore",stdout:"inherit",stderr:"inherit",env:{...selfReinstallBrakeForRootV1(environment.SEMIO_FLEET_ROOT??process.cwd(),environment),SEMIO_SIDECAR_CHILD:"1",...extra},ipc:(message:unknown)=>{hear(created,message);}});
  return created;
 };
 const bound=(restart===REMOTE_EXECUTION_SIDECAR_RESTART_V1?sidecarRestartPolicyForV1(role).handoverMilliseconds:undefined)??restart.handoverMilliseconds??120_000,retryAfter=(restart===REMOTE_EXECUTION_SIDECAR_RESTART_V1?sidecarRestartPolicyForV1(role).handoverRetryAfterMilliseconds:undefined)??restart.handoverRetryAfterMilliseconds??600_000,attempts=restart.handoverAttempts??3;
 let handoverSince:number|undefined,reportedMs=0;
 const served=new WeakMap<Child,string>(),progress=new WeakMap<Child,Readonly<{entries:number;ticks:number;changedMs:number;done:boolean}>>();
 const cycle=(old:Child):void=>{
  const deadline=Date.now()+bound,fail=(reason:string):void=>{
   say(sidecarRestartTextV1("handoverFailed",{role,reason,minutes:Math.round(retryAfter/60000)}));
   setTimeout(()=>{if(!stopping&&child===old&&successor===undefined)cycle(old);},retryAfter).unref();
  };
  const attempt=(number:number):void=>{
   if(stopping||child!==old)return;
   const next=launch({SEMIO_SIDECAR_SUCCESSOR:"1"});successor=next;say(`successor ${number} of ${attempts} started (pid ${next.pid})`);
   const giveUp=setTimeout(()=>{if(successor===next){successor=undefined;end(next);fail("timeout");}},Math.max(1000,deadline-Date.now()));giveUp.unref();
   void next.exited.then(code=>{clearTimeout(giveUp);if(successor!==next)return;successor=undefined;say(`successor ${number} ended with status ${code} before it listened`);if(number<attempts&&Date.now()<deadline&&!stopping){setTimeout(()=>{attempt(number+1);},restart.handoverRetryMilliseconds??2000).unref();return;}fail(`status ${code}`);});
  };
  attempt(1);
 };
 const hear=(from:Child,message:unknown):void=>{
  const type=(message as {type?:string}|null)?.type,url=(message as {url?:unknown}|null)?.url;
  if(type==="serving"&&typeof url==="string")served.set(from,url);
  if(type==="progress"){const row=message as {entries?:number;ticks?:number;done?:boolean},before=progress.get(from),ticks=Number(row.ticks)||0;progress.set(from,{entries:Number(row.entries)||0,ticks,changedMs:before===undefined||before.ticks!==ticks?Date.now():before.changedMs,done:row.done===true});}
  if(type==="successor"&&from===child&&successor===undefined&&handoverSince===undefined&&!stopping){handoverSince=Date.now();cycle(from);}
  if(type==="listening"&&from===successor&&from!==undefined){const old=child;child=from;successor=undefined;handoverSince=undefined;say(`successor (pid ${from.pid}) listens, the old process (pid ${old?.pid}) drains`);retire(old);}
 };
 setInterval(()=>{const now=Date.now();if(stopping||handoverSince===undefined||now-handoverSince<bound||now-reportedMs<bound)return;reportedMs=now;say(sidecarRestartTextV1("handoverOverdue",{role,minutes:Math.round((now-handoverSince)/60000),bound:Math.round(bound/60000)}));},Math.max(100,Math.min(60_000,Math.floor(bound/10)))).unref();
 for(const name of ["SIGTERM","SIGINT"] as const)process.on(name,stop);
 if(role==="cache"){
  const pick=(name:string,fallback:number):number=>Number(environment[name])||fallback,defaults=SIDECAR_LISTENER_POLICY_V1;
  startSidecarListenerWatchV1({role,identity:()=>child?.pid,active:()=>!stopping&&alive&&child!==undefined&&successor===undefined,ageMilliseconds:()=>Date.now()-launchedMs,address:()=>child===undefined?undefined:served.get(child),stalled:()=>{const row=child===undefined?undefined:progress.get(child);return row===undefined||row.done?undefined:{milliseconds:Date.now()-row.changedMs,entries:row.entries};},end:()=>{end(child);},say,policy:{intervalMilliseconds:pick("SEMIO_SIDECAR_LISTENER_INTERVAL_MILLISECONDS",defaults.intervalMilliseconds),timeoutMilliseconds:pick("SEMIO_SIDECAR_LISTENER_TIMEOUT_MILLISECONDS",defaults.timeoutMilliseconds),failuresToRestart:pick("SEMIO_SIDECAR_LISTENER_FAILURES",defaults.failuresToRestart),announceGraceMilliseconds:pick("SEMIO_SIDECAR_LISTENER_ANNOUNCE_GRACE_MILLISECONDS",defaults.announceGraceMilliseconds),stallMilliseconds:pick("SEMIO_SIDECAR_LISTENER_STALL_MILLISECONDS",defaults.stallMilliseconds)}});
 }
 if(lease!==undefined&&lease!==""){
  const expire=Number(environment.SEMIO_FLEET_SIDECAR_LEASE_MS)||protocol.sidecarProtocolV1.leaseMilliseconds;
  setInterval(()=>{if(protocol.sidecarLeaseExpiredV1(lease,Date.now(),expire,startedMs)){sayBuildV1("remote-execution.lease-not-renewed-for-s-leaving",{time:new Date().toISOString(),role:String(role),round:String(Math.round(expire/1000))});stop();}},2000).unref();
 }
 if(record!==undefined&&record!==""){
  const entrySha256=protocol.sidecarEntryHashV1(entry)??"0".repeat(64),name=environment.SEMIO_FLEET_SIDECAR??role,reaped={pid:0},beat=():void=>{try{const other=stopping?undefined:protocol.readSidecarRecordV1(record);if(other!==undefined&&other.pid!==process.pid&&other.startedMs<startedMs&&Date.now()-startedMs>REMOTE_EXECUTION_SIDECAR_RESTART_V1.orphanGraceMilliseconds&&other.pid!==reaped.pid&&protocol.sidecarRecordLivesV1(other)){reaped.pid=other.pid;say(`ending the orphaned launcher of an earlier life (pid ${other.pid}) / beende den verwaisten Starter eines früheren Lebens (pid ${other.pid})`);try{process.kill(other.pid,"SIGTERM");}catch{}}if(other!==undefined&&other.pid!==process.pid&&other.startedMs>startedMs&&protocol.sidecarRecordLivesV1(other)){sayBuildV1("remote-execution.superseded-by-launcher-started-later-leaving",{time:new Date().toISOString(),role:String(role),pid:String(other.pid)});stop();return;}protocol.writeSidecarRecordV1(record,{version:1,name,...ownProcessIdentityV1(),startedMs,wallMs:Date.now(),entrySha256});}catch{}};
  beat();setInterval(beat,protocol.sidecarProtocolV1.recordMilliseconds).unref();
  process.on("exit",()=>{try{if(protocol.readSidecarRecordV1(record)?.pid===process.pid)rmSync(record,{force:true});}catch{}});
 }
 const entryHash=protocol.sidecarEntryHashV1(entry);
 const handOverLauncher=async():Promise<number|undefined>=>{
  try{
   const next=Bun.spawn([...raiseRemoteCacheFileLimitCommandV1([process.execPath,entry,role])],{windowsHide:true,stdin:"ignore",stdout:"inherit",stderr:"inherit",env:{...environment}});
   next.unref();
   const bound=Date.now()+Math.min(restart.handoverMilliseconds,30_000);
   while(Date.now()<bound){
    if(next.exitCode!==null)return undefined;
    if(record===undefined||record===""||protocol.readSidecarRecordV1(record)?.pid===next.pid)return next.pid;
    await Bun.sleep(200);
   }
   try{next.kill("SIGTERM");}catch{}
  }catch{}
  return undefined;
 };
 const silenceFile=role==="ready"?readySilenceStatusFileV1(environment):undefined;
 if(silenceFile!==undefined&&environment.SEMIO_FLEET_STORE_ROOT!==undefined)await storeGateV1.settle(environment.SEMIO_FLEET_STORE_ROOT);
 if(silenceFile!==undefined){
  const pick=(name:string,fallback:number):number=>Number(environment[name])||fallback,watch=readySilenceChildWatchV1({...readySilencePolicyV1,silenceChildGraceMilliseconds:pick("SEMIO_SIDECAR_SILENCE_GRACE_MILLISECONDS",readySilencePolicyV1.silenceChildGraceMilliseconds)});
  let busySaid=-Infinity;
  const beatFile=readyBeatFileV1(machinePathV1(environment.SEMIO_FLEET_ROOT??process.cwd(),...readySilencePolicyV1.directory)),readStatus=createReadyWatchStatusV1(silenceFile);
  setInterval(()=>{
   if(stopping||!alive||child===undefined)return;
   try{
    const status=readStatus(storeGateV1.open(environment.SEMIO_FLEET_STORE_ROOT)),now=Date.now(),old=child,decision=readyRestartDecisionV1({watch,status,beat:readReadyBeatV1(beatFile),pid:old.pid,nowMs:now,childStartedMs:launchedMs,graceMilliseconds:pick("SEMIO_SIDECAR_SILENCE_GRACE_MILLISECONDS",readySilencePolicyV1.silenceChildGraceMilliseconds)});
    if(decision.action==="busy"&&now-busySaid>=600_000){busySaid=now;process.stderr.write(`${new Date().toISOString()} ${role} ${decision.notice} [record: ${status?.state??"-"}/${status?.stage??"-"}]\n`);}
    if(decision.action!=="restart")return;
    process.stderr.write(`${new Date().toISOString()} ${role} ${decision.notice}\n`);
    void endReadyChildV1(old);
   }catch{}
  },pick("SEMIO_SIDECAR_SILENCE_POLL_MILLISECONDS",5000)).unref();
 }
 const fleetRoot=environment.SEMIO_FLEET_ROOT??process.cwd();
 if(role==="cache"){const warmer=createHeldPutsWarmerV1({root:fleetRoot,availableMegabytes:()=>fleetHostReadingV1().availableMegabytes}),pass=():void=>publishHeldPutsV1(fleetRoot,Date.now(),warmer.pass());pass();setInterval(pass,HELD_PUTS_POLICY_V1.everyMilliseconds).unref();}
 const probed=SIDECAR_PROBED_MODULES_V1[role],refusals:ReadySnapshotRefusalV1[]=[],fallbackControl=createReadyFallbackV1({role,live:entry,snapshot:skip=>{refusals.length=0;return newestSealedSnapshotV1(fleetRoot,entry,{skip,modules:probed,role,refused:refusal=>{refusals.push(refusal);},probe:candidate=>probeLiveImportV1(candidate,probed,environment)});},refusals:()=>refusals,probe:()=>probeLiveImportV1(entry,probed,environment),present:candidate=>existsSync(candidate),...Number(environment.SEMIO_SIDECAR_FALLBACK_PROBE_MILLISECONDS)>0?{probeMilliseconds:Number(environment.SEMIO_SIDECAR_FALLBACK_PROBE_MILLISECONDS)}:{}}),fallbackStatus=role==="agent"?readySilenceStatusFileV1(environment):undefined,reportedFallbacks=new Set<string>();
 setInterval(()=>{
  const held=fallbackControl.active();
  if(held===null||stopping)return;
  if(fallbackStatus!==undefined&&storeGateV1.open(environment.SEMIO_FLEET_STORE_ROOT))void stampReadyRecordV1(fallbackStatus,{fallback:held,generation:installedRepoGenerationV1(homedir(),environment)??null});
  const old=child;
  void fallbackControl.tick().then(clean=>{if(clean&&old!==undefined&&child===old&&!switching){switching=true;end(old);}});
 },5000).unref();
 const crashDirectory=machinePathV1(fleetRoot,".cache","f",SIDECAR_CRASH_POLICY_V1.directory),ladder={...SIDECAR_CRASH_POLICY_V1,ladderMilliseconds:restart.ladderMilliseconds,stableMilliseconds:restart.stableMilliseconds};
 let catchingSince:number|undefined;
 for(;;){
  const started=Date.now();
  let code=1,asked=false,healed:ReturnType<typeof setTimeout>|undefined;
  handoverSince=undefined;
  {
   const next=prepared??await fallbackControl.start(lastEnded);
   prepared=undefined;
   running=next.entry;
   if(next.text!==undefined)say(`${next.text.en} / ${next.text.de}`);
   if(fallbackStatus!==undefined&&storeGateV1.open(environment.SEMIO_FLEET_STORE_ROOT)){
    if(next.fallback!==null)await stampReadyRecordV1(fallbackStatus,{fallback:next.fallback,generation:installedRepoGenerationV1(homedir(),environment)??null});
    else if(next.note==="returned")await stampReadyRecordV1(fallbackStatus,{fallback:null});
   }
   if(role==="agent"&&next.fallback!==null&&next.note==="fallback"&&!reportedFallbacks.has(`${next.fallback.digest}:${next.fallback.reason}`)){
    reportedFallbacks.add(`${next.fallback.digest}:${next.fallback.reason}`);
    const fallback=next.fallback,origin=environment.SEMIO_FLEET_ORIGIN??"";
    void import("./🚦️ready/📣️blocker-report/🟦️.ts").then(module=>module.reportReadyFallbackV1({root:fleetRoot,origin,say,fallback})).catch(()=>undefined);
   }
  }
  try{child=launch();alive=true;healed=setTimeout(()=>{clearSidecarCrashV1(crashDirectory,role);if(catchingSince!==undefined){catchingSince=undefined;clearSidecarCatchUpV1(fleetRoot,role);}publishSidecarCrashesV1(fleetRoot,crashDirectory,Date.now(),ladder);},restart.stableMilliseconds);healed.unref?.();for(;;){const waiting:Child|undefined=child;if(waiting===undefined)break;code=await waiting.exited;asked=waiting.signalCode==="SIGTERM";if(waiting===child)break;}}catch{}
  clearTimeout(healed);
  alive=false;
  const ran=Date.now()-started,exit=sidecarExitV1(role,code),resting=exit.kind==="rest";
  startupCrashes=code!==0&&exit.kind==="crash"&&ran<READY_FALLBACK_POLICY_V1.startupMilliseconds?startupCrashes+1:0;
  lastEnded=!switching&&exit.kind==="crash"?{crashes:startupCrashes,ranMilliseconds:ran,exit:code}:null;
  if(stopping)process.exit(exit.kind!=="crash"||asked?0:code);
  if(switching){switching=false;startupCrashes=0;await Bun.sleep(500);continue;}
  if(lastEnded!==null&&lastEnded.crashes>=READY_FALLBACK_POLICY_V1.crashesBeforeFallback){prepared=await fallbackControl.start(lastEnded);if(prepared.note==="fallback"){await Bun.sleep(500);continue;}}
  if(exit.kind!=="crash"){
   if(resting){clearSidecarCrashV1(crashDirectory,role);publishSidecarCrashesV1(fleetRoot,crashDirectory,Date.now(),ladder);if(catchingSince!==undefined){catchingSince=undefined;clearSidecarCatchUpV1(fleetRoot,role);}}
   if(!stopping&&entryHash!==undefined&&protocol.sidecarEntryHashV1(entry)!==entryHash){
    say(sidecarRestartTextV1("launcherHandover",{role}));
    const successor=await handOverLauncher();
    if(successor!==undefined){say(sidecarRestartTextV1("launcherHandedOver",{role,pid:successor}));process.exit(0);}
    say(sidecarRestartTextV1("launcherHandoverFailed",{role}));
   }
   await Bun.sleep(exit.kind==="rest"?restart.restMilliseconds??exit.waitMilliseconds:500);continue;
  }
  const refusal=takeSidecarRefusalV1(crashDirectory,role),waiting=Date.now()-started<restart.stableMilliseconds?sidecarCatchUpV1(refusal,readSidecarAttestationV1(fleetRoot),Date.now()):null;
  if(waiting!==null){catchingSince??=Date.now();publishSidecarCatchUpV1(fleetRoot,role,waiting.events,catchingSince,Date.now());await Bun.sleep(waiting.waitMilliseconds);continue;}
  if(catchingSince!==undefined){catchingSince=undefined;clearSidecarCatchUpV1(fleetRoot,role);}
  const crash=sidecarCrashNextV1(readSidecarCrashV1(crashDirectory,role),{role,code,refusal,ranMilliseconds:Date.now()-started,nowMs:Date.now()},ladder),delay=sidecarCrashWaitV1(crash.crashes,ladder);
  writeSidecarCrashV1(crashDirectory,crash);publishSidecarCrashesV1(fleetRoot,crashDirectory,Date.now(),ladder);
  sayBuildV1("remote-execution.ended-with-status-starting-again-in-s",{time:new Date().toISOString(),role:String(role),code:String(code),value:(delay/1000).toFixed(delay<1000?2:0)});
  if(sidecarCrashLoopV1(crash,ladder))process.stderr.write(`${new Date().toISOString()} ${sidecarRestartTextV1("crashLoop",{role,crashes:crash.crashes,code,seconds:Math.round(delay/1000),refusal:crash.refusal===""?"-":crash.refusal})}\n`);
  await Bun.sleep(delay);
 }
}

/** 🔬️ Whether the role checks that its new code loads before it restarts into it. */
export const sidecarRestartVerifiedV1=(role:string):boolean=>(sidecarRestartPolicyV1.verify.roles as readonly string[]).includes(role);

/** 🔬️ Whether the code a role would restart into loads: the runtime bundles the entry module with everything it imports (syntax, every import and named export resolved) without running any of it, into a throw-away directory; `undefined` when it loads, else the first line of the refusal. A check that does not finish within `verify.timeoutMilliseconds` proves nothing against the code and answers `undefined`. @see ./🧬️schema/🔣️.json `verify` */
export async function sidecarCodeLoadsV1(entry:string,options:Readonly<{runtime?:string;timeoutMilliseconds?:number;cwd?:string}>={}):Promise<string|undefined>{
 const verify=sidecarRestartPolicyV1.verify,out=mkdtempSync(join(tmpdir(),"sidecar-load-"));
 try{
  let timedOut=false;
  const child=Bun.spawn([options.runtime??process.execPath,"build",entry,"--target=bun","--outdir",out],{stdout:"ignore",stderr:"pipe",...options.cwd===undefined?{}:{cwd:options.cwd}}),timer=setTimeout(()=>{timedOut=true;child.kill();},options.timeoutMilliseconds??verify.timeoutMilliseconds);
  const [text,code]=await Promise.all([new Response(child.stderr).text(),child.exited]);clearTimeout(timer);
  if(code===0||timedOut)return undefined;
  return text.split("\n").map(line=>line.trim()).find(line=>/error/iu.test(line))?.slice(0,verify.refusalCharacters)??`exit ${code}`;
 }catch{return undefined;}
 finally{try{rmSync(out,{recursive:true,force:true});}catch{}}
}

/** 🥁️ Starts the heartbeat thread of a readiness child as the first act of its process, before the role module, the stores and the host warden are touched, so the launcher sees a living child however long its startup or its stage takes (a beat that starts only once the service is up is missing exactly when a slow machine needs it). The agent role beats the same way into its own declared record; other roles have no beat and get a stop that does nothing.
 * @see ./🧪️tests/💓️supervised/🟦️.ts */
export function startSidecarBeatV1(role:string,root:string):Readonly<{stop():void}>{
 return role==="ready"?startReadyBeatV1({file:readyBeatFileV1(machinePathV1(root,...readySilencePolicyV1.directory))}):role==="agent"?startReadyBeatV1({file:agentBeatFileV1(machinePathV1(root,...readySilencePolicyV1.directory))}):Object.freeze({stop(){}});
}

/** 🧹️ The key of the idle compaction loop in `runtime.loads` of the schema: only the roles named there load it. */
const IDLE_COMPACTION_LOAD="/🧹️cache-gc/🛌️idle/⏲️loop/🟦️.ts";
const loadsIdleCompactionV1=(role:string):boolean=>((sidecarRestartPolicyV1.runtime.loads as Readonly<Record<string,readonly string[]>>)[IDLE_COMPACTION_LOAD]??[]).includes(role);

if(import.meta.main){
 const role=process.argv[2];
 if(role!=="agent"&&role!=="scheduler"&&role!=="cache"&&role!=="graph"&&role!=="pool"&&role!=="ready"&&role!=="spool"&&role!=="health"){sayBuildV1("remote-execution.usage-sidecar-agent-scheduler-cache-graph-pool");process.exit(2);}
 followRepoInstallationEnvironmentV1(process.env);
 if(process.env.SEMIO_SIDECAR_CHILD!=="1")await runRemoteExecutionSidecarLauncherV1(role,import.meta.path,process.env);
 const root=process.env.SEMIO_FLEET_ROOT??process.cwd();
 startSidecarBeatV1(role,root);
 const controller=new AbortController(),launcher=process.ppid,watch=await remoteExecutionSidecarRuntimeWatchV1(role,{root,keepFile:machinePathV1(root,".cache","f","sidecars",`${role}.${sidecarRestartPolicyV1.runtime.record}.json`),say:line=>{process.stderr.write(`${new Date().toISOString()} ${line}\n`);}}),work:SidecarWorkV1={busy:false,restartPending:false};
 let changed=false;
 let handoverAsked=false;const drain=new AbortController(),handover=():void=>{if(sidecarHandsOverV1(role,process.send!==undefined,process.env)){try{process.send?.({type:"successor"});handoverAsked=true;return;}catch{}}controller.abort();},override=(name:string,fallback:number):number=>Number(process.env[name])||fallback,restart=sidecarRestartPolicyForV1(role);
  if(role==="agent"&&process.send!==undefined)process.on("message",message=>{if((message as {type?:string}|null)?.type==="retire")drain.abort();});
  if(role==="ready"&&process.env.SEMIO_READY_AGENT_CHANNEL==="1")process.on("message",message=>{if((message as {type?:string}|null)?.type!==READY_DRAIN_V1.request)return;drain.abort();const timer=setInterval(()=>{if(controller.signal.aborted){clearInterval(timer);return;}if(readyDrainAcknowledgableV1(work.drainGate===true,work.running??0)){clearInterval(timer);try{process.send?.({type:READY_DRAIN_V1.acknowledgment});}catch{}}},250);timer.unref();});
 const restarting=createSidecarRestartV1({role,watch,work,...sidecarRestartVerifiedV1(role)?{verify:()=>sidecarCodeLoadsV1(import.meta.path)}:{},policy:{foreign:sidecarRestartScopeV1(role).foreign,...sidecarRestartRateOfV1(role)===undefined?{}:{rate:sidecarRestartRateOfV1(role)!},quietMilliseconds:override("SEMIO_SIDECAR_QUIET_MILLISECONDS",restart.quietMilliseconds),maximumDeferralMilliseconds:override("SEMIO_SIDECAR_MAXIMUM_DEFERRAL_MILLISECONDS",restart.maximumDeferralMilliseconds),graceMilliseconds:override("SEMIO_SIDECAR_GRACE_MILLISECONDS",restart.graceMilliseconds),serveDeferralMilliseconds:override("SEMIO_SIDECAR_SERVE_DEFERRAL_MILLISECONDS",restart.serveDeferralMilliseconds),progressStallMilliseconds:override("SEMIO_SIDECAR_PROGRESS_STALL_MILLISECONDS",restart.progressStallMilliseconds),minimumIntervalMilliseconds:override("SEMIO_SIDECAR_MINIMUM_INTERVAL_MILLISECONDS",restart.minimumIntervalMilliseconds),drainMilliseconds:override("SEMIO_SIDECAR_DRAIN_MAXIMUM_MILLISECONDS",restart.drainMilliseconds??sidecarRestartPolicyV1.agent.drainMilliseconds),drainPollMilliseconds:override("SEMIO_SIDECAR_DRAIN_POLL_MILLISECONDS",restart.drainPollMilliseconds??sidecarRestartPolicyV1.agent.drainPollMilliseconds)},begin:()=>{changed=true;},drain:()=>{drain.abort();},abort:handover,handover:sidecarHandsOverV1(role,process.send!==undefined,process.env),write:line=>{process.stderr.write(`${new Date().toISOString()} ${line}\n`);}});
 setInterval(()=>{restarting.tick();},override("SEMIO_SIDECAR_WATCH_MILLISECONDS",restart.watchMilliseconds)).unref();
 const deadline=startSidecarDeadlineV1(),shutdown=override("SEMIO_SIDECAR_SHUTDOWN_MILLISECONDS",restart.shutdownMilliseconds);
 controller.signal.addEventListener("abort",()=>{deadline.arm(shutdown+REMOTE_EXECUTION_SIDECAR_RESTART_V1.killMarginMilliseconds);const bound=setTimeout(()=>{process.stderr.write(`${new Date().toISOString()} ${sidecarRestartTextV1("shutdownBounded",{role,seconds:Math.round(shutdown/1000)})}\n`);process.exit(changed||work.reload===true?75:0);},shutdown);bound.unref();},{once:true});
 if(role!=="pool")for(const name of ["SIGTERM","SIGINT"] as const)process.on(name,()=>{controller.abort();});
 setInterval(()=>{if(process.ppid!==launcher)role==="pool"?process.exit(0):controller.abort();},2000).unref();
 const recorder=createSidecarCodeRecorderV1({root,role}),publish=():void=>{try{recorder.record(watch.baseline,watch.closure().digest);}catch{}};
 publish();setInterval(publish,override("SEMIO_SIDECAR_WATCH_MILLISECONDS",restart.watchMilliseconds)).unref();
 process.stderr.write(`${new Date().toISOString()} ${servicePriorityTextV1(applyServicePriorityV1(role))}\n`);
 if(loadsIdleCompactionV1(role))(await import("../../🧹️cache-gc/🛌️idle/⏲️loop/🟦️.ts")).startSidecarIdleCompactionV1({role,root,environment:process.env,signal:controller.signal,write:line=>{process.stderr.write(`${new Date().toISOString()} ${line}\n`);}});
 try{
  await runRemoteExecutionSidecarV1(role,{root,environment:process.env,signal:controller.signal,drain:drain.signal,work,handedOver:()=>handoverAsked,write:line=>{process.stderr.write(`${new Date().toISOString()} ${line}\n`);}});
  process.exit(changed||work.reload===true?75:!controller.signal.aborted&&role in sidecarRestartPolicyV1.rest.milliseconds?sidecarRestartPolicyV1.rest.exitStatus:0);
 }catch(error){
  process.stderr.write(`${new Date().toISOString()} ${role} stopped: ${(error as Error).message}\n`);
  writeSidecarRefusalV1(machinePathV1(root,".cache","f",SIDECAR_CRASH_POLICY_V1.directory),role,(error as Error).message);
  process.exit(1);
 }
}
