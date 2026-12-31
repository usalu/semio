import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {cacheAreaHomeV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {existsSync} from "node:fs";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {availableParallelism,homedir,hostname,networkInterfaces} from "node:os";
import {delimiter,join} from "node:path";
import {readLocalFleetCacheFactsV1,refreshFleetCacheFactsV1,remoteCacheFetchV1} from "../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {cacheOutageKeyV1,createCacheRefusalHoldsV1} from "../../../🌐️remote-cache/🛰️fleet/🚧️refusal/🟦️.ts";
import {readRemoteCachePolicyV1} from "../../../🌐️remote-cache/🟦️.ts";
import {cacheRelaySocketPathV1,markCacheRelayHostV1,startCacheRelayV1} from "../../../🌐️remote-cache/🔌️keep-alive/🚇️relay/🟦️.ts";
import {readFleetMachineV1,syncFleetIdentityV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {advertiseFleetServiceV1,fleetServiceRecordV1,readFleetAddressSetV1,watchFleetAddressSetV1} from "../../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts";
import {fleetGroupViewV1} from "../../../🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts";
import {graphChildEnvironmentV1} from "../../../🧠️memory/🐏️child-environment/🟨️.mjs";
import {runRemoteExecutionAgentV1} from "../../🛰️agent/🟦️.ts";
import {remoteExecutionHomeBlobLimitV1} from "../../👷️worker/🏠️home/🟦️.ts";
import {createCompilerWatchV1} from "../../🛰️agent/🩺️compiler/🟦️.ts";
import {remoteExecutionSidecarWatchV1} from "../🟦️.ts";
import {fleetFetchContextV1} from "../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {refreshFleetMirrorStateV1} from "../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🪞️mirror/🟦️.ts";
import {detectWorkerRustcV1} from "../../🚀️offload/🧰️toolchain/🟦️.ts";
import {detectWorkerCommandsV1} from "../../🚀️offload/🧰️command/🛠️worker-tools/🟦️.ts";
import {detectWorkerCheckoutTestsV1} from "../../🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import {remoteExecutionWorkerWhyV1,remoteExecutionCoordinatorWhyV1} from "../../🌡️load/🔎️why/🟦️.ts";
import {remoteExecutionCoordinatorV1,remoteExecutionOriginV1} from "../../🌡️load/🟦️.ts";
import {checkRemoteExecutionAgentReadinessV1} from "../../🛰️agent/🩺️readiness/🟦️.ts";
import {readRemoteExecutionPolicyV1,type RemoteExecutionSandboxV1} from "../../🟦️.ts";
import {keepFsmonitorBoundV1} from "../../../../../🤝️shared-worktree/🌿️git/🧯️fsmonitor/🟦️.ts";
import {type RemoteExecutionSidecarContextV1,sleep,remoteExecutionPortsV1,remoteExecutionWorkerApiV1,settleSidecarSuccessorV1} from "../🧰️shared/🟦️.ts";
import {resolveRemoteExecutionEndpointV1} from "../../🧭️endpoint/🟦️.ts";
import {readySidecarSilenceV1,readySilenceChildWatchV1,readySilencePolicyV1,readySilenceStatusFileV1} from "../🚦️ready/💔️silence/🟦️.ts";
import {endReadyChildV1,readReadyBeatV1,readyBeatFileV1,readyRestartDecisionV1} from "../🚦️ready/💓️beat/🟦️.ts";
import {createReadyWatchStatusV1,publishReadyCrashV1,publishReadyWedgeV1} from "../🚦️ready/💓️beat/📖️watch-status/🟦️.ts";
import {READY_DRAIN_V1} from "../🤝️ready-drain/🟦️.ts";
import {RELEASE_YIELD_POLICY_V1,writeRemoteDemandV1,writeWorkerExecutingV1} from "../⏸️release-yield/🟦️.ts";
import {READY_FALLBACK_POLICY_V1,createReadyFallbackV1,readyFallbackReasonV1,installedRepoGenerationV1,newestSealedSnapshotV1,probeLiveImportV1,stampReadyRecordV1} from "../🚦️ready/🪂️sealed-fallback/🟦️.ts";
import {readHostWardenStateV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,hostWardenSheddingV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import { resolveLanguageV1 } from "../../../../../../../../🔨️modules/⚙️runtime/🗣️language/🟦️.ts";
import { CATALOG_LANGUAGES_V1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {agentRoleSwitchedOffV1,agentRolesFileV1,agentRolesStoreV1,createAgentRoleStateV1,type AgentRoleRecorderV1} from "./🎭️roles/🟦️.ts";
import {sidecarExitV1,sidecarRestartPolicyForV1,sidecarRestartTextV1} from "../🟦️.ts";
import {changeGuardV1} from "../🛡️guard/🟦️.ts";
import {keepAwakeV1} from "../☕️awake/🟦️.ts";
import agentSchema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪵️ How much of the end of a readiness child's error output the supervisor keeps to name why the child ended. */
const READY_STDERR_TAIL_BYTES_V1=16_384;

/** 🪞️ Passes the error output of the readiness child on to the error output of the supervisor unchanged and hands every chunk to `keep`, so the log stays what it was while the cause of an exit is known to the record. */
async function teeReadyStderrV1(stream:ReadableStream<Uint8Array>,keep:(text:string)=>void):Promise<void>{
 const decoder=new TextDecoder();
 try{for await(const chunk of stream){process.stderr.write(chunk);keep(decoder.decode(chunk,{stream:true}));}}catch{}
}

/** 🛟️ Whether the host warden sheds load at `nowMs` (a failed read of its state means it does not): the supervisor of the readiness child then ends a busy child whose record stays silent after `pressureWedgedPublishMilliseconds`. */
function hostPressureV1(nowMs:number):boolean{
 try{return hostWardenSheddingV1(HOST_WARDEN_POLICY_V1,readHostWardenStateV1(undefined,nowMs),nowMs);}catch{return false;}
}

/** 🌱️ A readiness child that is asked to drain has the bound of its own restart (`drainMilliseconds` of the role `ready`) and is ended after it: the longer bound of the agent belongs to the remote actions it serves. Runs the graph server as a child process of the agent with a closure of its own: an edit of the graph code (hundreds of files) restarts only this child, never the agent and its workers, and the child resumes from its state file. It is started again with a back-off when it ends (at once after status 75, which means new code), is asked to end (SIGTERM, it saves its state) when the agent stops or restarts, and is not started at all with `SEMIO_GRAPH_SERVER=off`. Every decision on the role (`off` with its switch, `started` at each spawn, `failed` when the spawn throws or the child ends with a status that is neither 0 nor 75) goes to the role-state record of the agent (`options.roles`).
 * @see ./🎭️roles/🧬️schema/🔣️.json */
export function superviseGraphChildV1(context:RemoteExecutionSidecarContextV1,entry:string,role:"graph"|"pool"|"ready"|"spool"="graph",options:Readonly<{graceMilliseconds?:number;drainMilliseconds?:number;silencePollMilliseconds?:number;silenceGraceMilliseconds?:number;fallbackProbeMilliseconds?:number;restMilliseconds?:number;pressure?:()=>boolean;roles?:AgentRoleRecorderV1}>={}):Readonly<{stop():Promise<void>}>{
 const grace=options.graceMilliseconds??5000;
 const ended=new AbortController(),signal=AbortSignal.any([context.signal,ended.signal]);
 let child:ReturnType<typeof Bun.spawn>|undefined;
 let drainingChild:ReturnType<typeof Bun.spawn>|undefined,finishDrain:(()=>void)|undefined,drained:Promise<void>|undefined,drainBound:ReturnType<typeof setTimeout>|undefined;
 const settleDrain=():void=>{clearTimeout(drainBound);drainingChild=undefined;if(context.work!==undefined)context.work.childDraining=false;finishDrain?.();finishDrain=undefined;};
 const requestDrain=():void=>{if(role!=="ready"||child===undefined||signal.aborted||drained!==undefined)return;drainingChild=child;drained=new Promise(done=>{finishDrain=done;});if(context.work!==undefined)context.work.childDraining=true;const milliseconds=options.drainMilliseconds??sidecarRestartPolicyForV1(role).drainMilliseconds!;drainBound=setTimeout(()=>{context.write(sidecarRestartTextV1("drainStepsBounded",{role,running:"?",minutes:Math.round(milliseconds/60000)}));ended.abort();},milliseconds);drainBound.unref();try{child.send({type:READY_DRAIN_V1.request});}catch{}};
 const finished=(async():Promise<void>=>{
  const switchName=agentRoleSwitchedOffV1(role,context.environment);
  if(switchName!==null){options.roles?.decide(role,{state:"off",switch:switchName,atMs:Date.now()});context.write(`${role} role switched off by ${switchName}=off in the service environment; a restart cannot start it / Rolle ${role} durch ${switchName}=off in der Dienstumgebung abgeschaltet; ein Neustart kann sie nicht starten`);return;}
  const store=context.environment.SEMIO_FLEET_STORE_ROOT;
  if(role==="ready"&&store!==undefined&&store!=="")await storeGateV1.settle(store);
  let delay=1000,startedMs=Date.now(),crashes=0;
  const statusFile=role==="ready"?readySilenceStatusFileV1(context.environment):undefined,watch=readySilenceChildWatchV1({...readySilencePolicyV1,silenceChildGraceMilliseconds:options.silenceGraceMilliseconds??readySilencePolicyV1.silenceChildGraceMilliseconds});
  const beatFile=role==="ready"?readyBeatFileV1(machinePathV1(context.root,...readySilencePolicyV1.directory)):undefined;let busySaid=-Infinity;
  const readStatus=statusFile===undefined?undefined:createReadyWatchStatusV1(statusFile);
  const fallbackControl=role==="ready"?createReadyFallbackV1({live:entry,snapshot:skip=>newestSealedSnapshotV1(context.root,entry,{skip,probe:candidate=>probeLiveImportV1(candidate,"🚦️ready",context.environment)}),probe:()=>probeLiveImportV1(entry,"🚦️ready",context.environment),present:candidate=>existsSync(candidate),...options.fallbackProbeMilliseconds===undefined?{}:{probeMilliseconds:options.fallbackProbeMilliseconds}}):undefined;
  const generation=():string|null=>installedRepoGenerationV1(homedir(),context.environment)??null,reportedFallbacks=new Set<string>();
  let stderrTail="",running=entry,switching=false,startupCrashes=0,lastEnded:Readonly<{crashes:number;ranMilliseconds:number;exit:number|null}>|null=null;
  const watchdog=statusFile===undefined||beatFile===undefined||readStatus===undefined?undefined:setInterval(()=>{
   const old=child;
   if(old===undefined||signal.aborted)return;
   const held=fallbackControl?.active()??null;
   if(held!==null&&statusFile!==undefined&&storeGateV1.open(store)){
    void stampReadyRecordV1(statusFile,{fallback:held,generation:generation()});
    void fallbackControl!.tick().then(clean=>{if(clean&&child===old&&!switching){switching=true;void endReadyChildV1(old);}});
   }
   try{
    const available=storeGateV1.open(store),status=readStatus(available),now=Date.now(),decision=readyRestartDecisionV1({watch,status,beat:readReadyBeatV1(beatFile),pid:old.pid,nowMs:now,childStartedMs:startedMs,graceMilliseconds:options.silenceGraceMilliseconds??readySilencePolicyV1.silenceChildGraceMilliseconds,pressure:(options.pressure??(()=>hostPressureV1(now)))()});
    if(decision.action==="busy"&&now-busySaid>=600_000){busySaid=now;context.write(`ready ${decision.notice} [record: ${status?.state??"-"}/${status?.stage??"-"}]`);}
    if(decision.action!=="restart")return;
    const silence=readySidecarSilenceV1({status,nowMs:now}),text=decision.notice!;
    context.write(`ready ${text}`);
     void endReadyChildV1(old);
     if(available)void publishReadyWedgeV1(statusFile,now,{version:1,pid:old.pid,atMs:now,state:status?.state??null,stage:status?.stage??null,silentMs:silence.ageMs,missedBeats:silence.missedBeats,en:text.split(" / ")[0],de:text.split(" / ")[1]});
   }catch{}
  },options.silencePollMilliseconds??5000);
  watchdog?.unref?.();
  while(!signal.aborted&&!(role==="ready"&&context.drain?.aborted===true)){
   if(fallbackControl!==undefined){
    const next=await fallbackControl.start(lastEnded);
    running=next.entry;
    if(next.text!==undefined)context.write(`ready ${next.text.en} / ${next.text.de}`);
    if(statusFile!==undefined&&storeGateV1.open(store)){
     if(next.fallback!==null)await stampReadyRecordV1(statusFile,{fallback:next.fallback,generation:generation()});
     else if(next.note==="returned")await stampReadyRecordV1(statusFile,{fallback:null});
    }
    if(next.fallback!==null&&next.note==="fallback"&&!reportedFallbacks.has(`${next.fallback.digest}:${next.fallback.reason}`)){
     reportedFallbacks.add(`${next.fallback.digest}:${next.fallback.reason}`);
     const fallback=next.fallback;
     void import("../🚦️ready/📣️blocker-report/🟦️.ts").then(module=>module.reportReadyFallbackV1({root:context.root,origin:context.environment.SEMIO_FLEET_ORIGIN??readFleetMachineV1(context.root)?.originId??hostname(),say:context.write,fallback})).catch(()=>undefined);
    }
    if(signal.aborted||context.drain?.aborted===true)break;
   }
   const started=Date.now();
   let code=1,unstarted:string|undefined;
   stderrTail="";
   startedMs=started;
   try{let spawned:ReturnType<typeof Bun.spawn>;spawned=Bun.spawn([process.execPath,running,role],{windowsHide:true,stdin:"ignore",stdout:"inherit",stderr:role==="ready"?"pipe":"inherit",env:{...context.environment,...role==="pool"?graphChildEnvironmentV1():{},...role==="ready"?{SEMIO_READY_AGENT_CHANNEL:"1"}:{},SEMIO_SIDECAR_CHILD:"1"} as Record<string,string>,...role==="ready"?{ipc:(message:unknown)=>{if(spawned===drainingChild&&(message as {type?:string}|null)?.type===READY_DRAIN_V1.acknowledgment)settleDrain();}}:{}});child=spawned;options.roles?.decide(role,{state:"started",atMs:Date.now()});const teed=role==="ready"?teeReadyStderrV1(spawned.stderr as ReadableStream<Uint8Array>,text=>{stderrTail=(stderrTail+text).slice(-READY_STDERR_TAIL_BYTES_V1);}):undefined;code=await spawned.exited;if(teed!==undefined)await Promise.race([teed,Bun.sleep(1000)]);}catch(error){unstarted=`could not start: ${error instanceof Error?error.message:String(error)}`;}
   if(child===drainingChild)settleDrain();
   child=undefined;
   if(signal.aborted){if(watchdog!==undefined)clearInterval(watchdog);return;}
    if(role==="ready"&&context.drain?.aborted===true){if(watchdog!==undefined)clearInterval(watchdog);return;}
   const ran=Date.now()-started;
   startupCrashes=code!==0&&code!==75&&ran<READY_FALLBACK_POLICY_V1.startupMilliseconds?startupCrashes+1:0;
   lastEnded=role==="ready"&&!switching&&code!==75?{crashes:startupCrashes,ranMilliseconds:ran,exit:code}:null;
   if(switching){switching=false;startupCrashes=0;await sleep(500,signal);continue;}
   if(code===75){delay=1000;await sleep(500,signal);continue;}
   const exit=sidecarExitV1(role,code);
   if(exit.kind==="rest"){delay=1000;await sleep(options.restMilliseconds??exit.waitMilliseconds,signal);continue;}
   if(Date.now()-started>=60_000)delay=1000;
   context.write(`${role} ended with status ${code}, starting again in ${delay/1000} s`);
   if(code!==0)options.roles?.decide(role,{state:"failed",exit:unstarted===undefined?code:null,reason:unstarted??(stderrTail.trim()===""?`ended with status ${code}`:readyFallbackReasonV1(stderrTail,code)),atMs:Date.now()});
   if(role==="ready"&&statusFile!==undefined&&code!==0&&storeGateV1.open(store)){crashes++;void publishReadyCrashV1(statusFile,{atMs:Date.now(),code,count:crashes,seconds:delay/1000,cause:stderrTail.trim()===""?"":readyFallbackReasonV1(stderrTail,code)});}else crashes=0;
   await sleep(delay,signal);
   delay=Math.min(15_000,delay*2);
  }
  if(watchdog!==undefined)clearInterval(watchdog);
 })();
 const end=():void=>{const old=child;if(old===undefined)return;try{old.kill("SIGTERM");}catch{}const timer=setTimeout(()=>{try{old.kill("SIGKILL");}catch{}},grace);timer.unref();void old.exited.then(()=>clearTimeout(timer));};
 signal.addEventListener("abort",end,{once:true});
 context.drain?.addEventListener("abort",requestDrain,{once:true});if(context.drain?.aborted)requestDrain();
 signal.addEventListener("abort",settleDrain,{once:true});
 return Object.freeze({async stop():Promise<void>{if(drained!==undefined)await drained;context.drain?.removeEventListener("abort",requestDrain);ended.abort();await Promise.race([finished,new Promise<void>(done=>{setTimeout(done,Math.max(15_000,grace+5000)).unref();})]);try{child?.kill("SIGKILL");}catch{}}});
}

/** 🧯️ The line, in both languages, about a part of the agent that did not stop or ended with an error.
 * @see ./🧬️schema/🔣️.json */
function agentEndFailedTextV1(part:string,error:unknown):string{
 const reason=error instanceof Error?error.message:String(error);
 return (["en","de"] as const).map(language=>agentSchema.definitions.Texts.const[language].endFailed.replace("{part}",()=>part).replace("{reason}",()=>reason)).join(" / ");
}

/** 👷️ The build agent (worker and load reporter) of this machine (which also holds git's fsmonitor daemon of the checkout below its memory bound, see `keepFsmonitorBoundV1`, and keeps the fleet mirror state of the machine fresh, so a machine that has nothing to install still learns whether the mirror is healthy): finds the scheduler through the fleet facts (waiting, with the facts refreshed, until one is published), joins it with the fleet credential and runs the worker and the load reporter until the scheduler moves or the signal aborts. A worker that cannot be offered for a reason that is not the disk (no policy, no worker key, no sandbox, no compiler) is looked at again every 15 seconds and joins as soon as the reason is gone; free disk space is judged by the running worker with every admission, not here. A drain (`context.drain`) is answered also while no worker exists. Whichever way the function ends, a thrown step included, one `finally` stops everything it started, removes its listeners and, unless it ends after a drain, writes the executing and demand records back to zero. After a drain the successor owns those two records: the old agent no longer removes the executing record nor writes the demand record, and what it leaves behind goes stale by the bounds of `⏸️release-yield`; a part that fails to stop is named and does not keep the others from being stopped. */
export async function runAgent(context:RemoteExecutionSidecarContextV1):Promise<void>{
 const lifetime=new AbortController();
 context={...context,signal:AbortSignal.any([context.signal,lifetime.signal])};
 const policy=readRemoteExecutionPolicyV1(),environment:Record<string,string|undefined>={...context.environment,SEMIO_WORKSPACE_ROOT:context.root},say=context.write,code=remoteExecutionSidecarWatchV1("agent").baseline.slice(0,16);
 const failed=(part:string,error:unknown):void=>{say(agentEndFailedTextV1(part,error));};
 const children:(readonly[string,ReturnType<typeof superviseGraphChildV1>])[]=[];
 let relay:Awaited<ReturnType<typeof startCacheRelayV1>>|undefined,addressStop:AbortController|undefined,addressWatch:Promise<unknown>|undefined,advertised:Promise<unknown>|undefined;
 let executingTimer:ReturnType<typeof setInterval>|undefined,stopDrain:(()=>void)|undefined;
 const drained=():boolean=>context.drain?.aborted===true;
 const retire=():void=>{clearInterval(executingTimer);if(drained())return;writeWorkerExecutingV1(context.root,0);writeRemoteDemandV1(context.root,undefined);};
 try{
 void keepFsmonitorBoundV1({worktree:context.root,signal:context.signal,write:say});
 void changeGuardV1(context);
 void keepAwakeV1(context);
 const roles=createAgentRoleStateV1({file:agentRolesFileV1(context.root),store:agentRolesStoreV1(context.environment),pid:process.pid,agentVersion:code,report:say});
 const child=(role:"graph"|"pool"|"spool"|"ready")=>{const value=superviseGraphChildV1(context,join(import.meta.dir,"..","🟦️.ts"),role,{roles});children.push([role,value]);return value;};
 child("graph");child("pool");child("spool");
 const drainable=[...children];
 stopDrain=()=>{for(const [role,value] of drainable)void value.stop().catch(error=>failed(role,error));};
 if(context.drain?.aborted)stopDrain();else context.drain?.addEventListener("abort",stopDrain,{once:true});
 child("ready");
 await syncFleetIdentityV1({root:context.root}).then(result=>{if(result.error!==undefined)say(`fleet identity: ${result.error}`);},()=>undefined);
 markCacheRelayHostV1();
 relay=await startCacheRelayV1({path:cacheRelaySocketPathV1(context.root),upstreams:()=>{const copy=readLocalFleetCacheFactsV1(context.root);return copy===undefined?[]:[...copy.candidates,...copy.selectedEndpoint===null?[]:[copy.selectedEndpoint],...copy.selectedExecution===null?[]:[copy.selectedExecution]];}}).then(started=>{say(`cache relay: serving the wrappers of this machine on ${started.path} / Cache-Relay: bedient die Wrapper dieses Rechners auf ${started.path}`);return started;},error=>{say(`cache relay: not started (${error instanceof Error?error.message:String(error)}), the wrappers connect directly / Cache-Relay: nicht gestartet, die Wrapper verbinden direkt`);return undefined;});
 const own=readFleetMachineV1(context.root);
 addressStop=new AbortController();
 addressWatch=own?.storeRoot===undefined?undefined:watchFleetAddressSetV1({storeRoot:own.storeRoot,origin:own.originId,hostname:hostname(),interfaces:networkInterfaces,signal:AbortSignal.any([context.signal,addressStop.signal]),language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],context.environment).language,report:say}).catch(error=>failed("address-watch",error));
 const language=context.environment.SEMIO_LANGUAGE==="de"?"de" as const:"en" as const;
 const holds=createCacheRefusalHoldsV1({root:context.root,policy:readRemoteCachePolicyV1().refusal});
 let executing=0;executingTimer=setInterval(()=>{if(executing>0)writeWorkerExecutingV1(context.root,executing);},RELEASE_YIELD_POLICY_V1.workerExecuting.rewriteMilliseconds);executingTimer.unref();
 const announceExecuting=(running:number):void=>{executing=running;if(running>0||!drained())writeWorkerExecutingV1(context.root,running);};
 context.signal.addEventListener("abort",retire,{once:true});
 const startedAt=Date.now();
 advertised=own?.storeRoot===undefined?undefined:(async():Promise<void>=>{const ports=(await fleetGroupViewV1(context.root,context.environment))?.ports,store=own.storeRoot!;const roles:Readonly<Record<string,number>>=own.originId===`${own.group}-server`&&ports!==undefined?{cache:ports.cache,relay:0,scheduler:ports.scheduler,store:2049}:{member:0};return advertiseFleetServiceV1({record:async()=>fleetServiceRecordV1({origin:own.originId,group:own.group,roles,addresses:(await readFleetAddressSetV1(store,own.originId))?.set.addresses.map(row=>row.address)??[]}),signal:AbortSignal.any([context.signal,addressStop!.signal]),language,report:say,enabled:async()=>{const published=await readFleetAddressSetV1(store,own.originId);return Date.now()-startedAt>30_000&&published!==undefined&&published.set.advertise.enabled;}});})().catch(error=>failed("advertisement",error));
 while(!context.signal.aborted&&!context.drain?.aborted){
  let endpoint=resolveRemoteExecutionEndpointV1(context)?.endpoint;
  while(endpoint===undefined&&!context.signal.aborted&&!context.drain?.aborted){
   say("waiting for the fleet facts to name a scheduler");
   await refreshFleetCacheFactsV1({root:context.root,force:true,report:say,language}).catch(()=>undefined);
   endpoint=resolveRemoteExecutionEndpointV1(context)?.endpoint;
   if(endpoint===undefined)await sleep(15_000,context.drain?AbortSignal.any([context.signal,context.drain]):context.signal);
  }
  if(endpoint===undefined||context.drain?.aborted)break;
  const token=context.environment[policy.environment.workerToken],schedulerCall=remoteCacheFetchV1(environment,{root:context.root,audience:"execution",roleOf:()=>"worker"}),cacheCall=remoteCacheFetchV1(environment,{root:context.root});
  const scheduler=context.environment[policy.environment.scheduler]??remoteExecutionWorkerApiV1(endpoint,remoteExecutionPortsV1(context.environment,(await fleetGroupViewV1(context.root,context.environment))?.ports).worker),controller=new AbortController(),stop=():void=>{controller.abort();};
  let watch:ReturnType<typeof setInterval>|undefined,recheck:ReturnType<typeof setTimeout>|undefined;
  try{
  context.signal.addEventListener("abort",stop,{once:true});
  const mirror=():void=>{void refreshFleetMirrorStateV1(fleetFetchContextV1(environment,context.root)).catch(()=>undefined);};
  mirror();
  watch=setInterval(()=>{
   mirror();
   void syncFleetIdentityV1({root:context.root}).then(result=>{if(result.published)say("fleet identity: registration re-published");else if(result.error!==undefined)say(`fleet identity: ${result.error}`);},()=>undefined);
   void refreshFleetCacheFactsV1({root:context.root,report:say,language}).catch(()=>undefined).then(()=>{
    const next=resolveRemoteExecutionEndpointV1(context)?.endpoint;
    if(next!==undefined&&next!==endpoint){say("the scheduler moved, joining the new one");controller.abort();}
   });
  },30_000);
  const rustc=detectWorkerRustcV1(context.root,{...environment,PATH:[environment.PATH,join(homedir(),".cargo","bin")].filter(Boolean).join(delimiter)}),commands=await detectWorkerCommandsV1(context.root,environment),checkoutTests=await detectWorkerCheckoutTestsV1(context.root,environment);
  if(context.signal.aborted||context.drain?.aborted)break;
  let directory=machinePathV1(context.root,".cache"),maximumBlobBytes=policy.worker.maximumBlobBytes,detached:Error|undefined;
  try{
   const home=cacheAreaHomeV1(context.root,"remote-execution-worker");
   directory=home.directory;
   maximumBlobBytes=remoteExecutionHomeBlobLimitV1(maximumBlobBytes,directory,home);
  }catch(error){if((error as Error).name!=="CacheAreaDetachedError")throw error;detached=error as Error;}
  const coordinator=remoteExecutionCoordinatorV1(remoteExecutionOriginV1(context.root,environment));
  const why=coordinator?remoteExecutionCoordinatorWhyV1():detached!==undefined?remoteExecutionWorkerWhyV1("partition-detached",detached.message.split(" / ")[0]):checkRemoteExecutionAgentReadinessV1({root:context.root,policy:policy.worker})??(rustc===undefined?remoteExecutionWorkerWhyV1("no-toolchain","no rustc answers in the checkout"):undefined);
  const serving=():void=>{if(context.environment.SEMIO_SIDECAR_SUCCESSOR!=="1")return;try{process.send?.({type:"listening"});}catch{}settleSidecarSuccessorV1(context.environment);settleSidecarSuccessorV1(process.env);};
  say(`joining ${scheduler}${why!==undefined?` without a worker: ${why.en}`:` offering rustc for ${rustc!.toolchain.targets.length} target(s)`}`);
  if(why!==undefined)serving();
  recheck=why===undefined||coordinator?undefined:setTimeout(()=>{controller.abort();},15_000);
  const compilerReady=createCompilerWatchV1(rustc,{detect:()=>detectWorkerRustcV1(context.root,{...environment,PATH:[environment.PATH,join(homedir(),".cargo","bin")].filter(Boolean).join(delimiter)}),changed:()=>{say("the compiler of this machine changed, joining again");controller.abort();}});
   await runRemoteExecutionAgentV1({
    root:context.root,code,environment,scheduler,token,cacheToken:token,fetch:schedulerCall,cacheFetch:cacheCall,actions:policy.worker.actions as "rustc"|"any"|"none",concurrency:policy.worker.concurrency===0?availableParallelism():policy.worker.concurrency,
    directory,sandbox:policy.worker.sandbox as "auto"|RemoteExecutionSandboxV1,materialize:policy.worker.materialize as "clone"|"copy",maximumBlobBytes,inlineOutputBytes:policy.worker.inlineOutputBytes,
    network:policy.worker.network as "deny"|"allow",confinement:policy.worker.confinement as "required"|"best-effort",loadIntervalSeconds:policy.worker.loadIntervalSeconds,extraProperties:[...rustc?.properties??[],...commands.properties,...checkoutTests?.properties??[]],...rustc?{tools:rustc.tools}:{},commands:commands.tools,...checkoutTests?{checkoutTests}:{},worker:why===undefined,ready:compilerReady,held:endpoint=>holds.peek(cacheOutageKeyV1(endpoint)),disk:policy.worker.disk,...why===undefined?{retryWorkerSeconds:30}:{why},signal:controller.signal,...context.drain?{drain:context.drain}:{},onRunning:running=>{if(context.work!==undefined){context.work.busy=running>0;context.work.running=running;}announceExecuting(running);},onDemand:demand=>{if(!drained())writeRemoteDemandV1(context.root,demand);},
    onEvent:event=>{say(`worker ${event.stage}: ${event.detail}`);if(event.stage==="registered"||event.stage==="refused")serving();},onReport:event=>{say(`load report ${event.stage}: ${event.detail}`);},
   });
  }finally{controller.abort();clearInterval(watch);clearTimeout(recheck);context.signal.removeEventListener("abort",stop);}
 }
 }finally{
  if(stopDrain!==undefined)context.drain?.removeEventListener("abort",stopDrain);
  context.signal.removeEventListener("abort",retire);
  addressStop?.abort();
  const ends:readonly(readonly[string,()=>unknown])[]=[["records",retire],...children.map(([role,value])=>[role,()=>value.stop()] as const),["cache-relay",()=>relay?.stop()],["address-watch",()=>addressWatch],["advertisement",()=>advertised]];
  await Promise.all(ends.map(async([part,end])=>{try{await end();}catch(error){failed(part,error);}}));
  lifetime.abort();
 }
}
