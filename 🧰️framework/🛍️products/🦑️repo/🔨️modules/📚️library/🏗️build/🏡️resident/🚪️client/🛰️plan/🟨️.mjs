/** 🛰 Client of the per-host graph service: asks it for a plan over one local socket or pipe, starts it on demand, reports progress, and cancels the request when its signal aborts. */
import{explainServiceLossV1,readServiceExitRowsV1,startingServiceV1}from"../../🧾️exit-log/🟨️.mjs";
import{consentIdentityV1}from"../../🔐️consent/🟨️.mjs";
import{serviceEndCauseV1,serviceEndMessageV1,wardenCauseOfServiceV1}from"../🪦️service-end/🟨️.mjs";
import {abandonVerdictV1} from "../../🛡️drain/🟦️.ts";
import {connect} from "node:net";
import {closeSync,fstatSync,openSync,readdirSync,readFileSync,readSync,statSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {createFrameDecoderV1,encodeFrameV1} from "../../📨️protocol/🟨️.mjs";
import {profilePhaseV1,profileRoundTripV1} from "../../../⏱️profile/🟨️.mjs";
import {mintCapabilityV1} from "../../📨️protocol/🔑️capability/🟨️.mjs";
import {canonicalRootV1,readServiceKeyV1} from "../../📨️protocol/📍️endpoint/🟨️.mjs";
import {hostEndpointsV1,workspaceIdV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {HOST_POLICY_V1,renderBothV1,renderTextV1,validatorV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import waitSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {createCpuProgressV1,readTreeCpuMillisecondsV1,STALL_LOAD_POLICY_V1,stallLimitMillisecondsV1,startLoadPerCoreV1} from "./⚖️stall-load/🟨️.mjs";
import {preparePrivateDirectoryV1} from "../../📨️protocol/📍️endpoint/🔐️directory/🟨️.mjs";
import {ownedSliceReportSinkV1} from "../../../🧠️memory/📋️slice-report/🏷️owner/🟦️.ts";
import {LEASE_OWNER_ENVIRONMENT_V1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🗂️registry/🟦️.ts";
import {snapshotPlanRootsV1,snapshotRefresherAvailableV1,snapshotRefreshV1} from "../../../📸️snapshot/📌️read/🟦️.ts";

/** 🚨 The host service could not answer; `reason` is a refusal code or `down`, `timeout`, `protocol`. */
export class HostUnavailableErrorV1 extends Error{
 constructor(reason,message,startup){super(message??(startup?["en","de"].map(language=>startupNoticeV1(startup,language)).join(" / "):"Host graph service unavailable ("+reason+")"));this.name="HostUnavailableErrorV1";this.reason=reason;if(startup)this.startup=startup;}
 notice(language){
  if(this.startup)return this.reason+": "+startupNoticeV1(this.startup,language);
  if(this.planSilence)return this.reason+": "+planSilenceNoticeV1(this.planSilence,language);
  return this.reason+(this.reason==="lost"?this.message.replace(/^[^:]*\):/u,""):"");
 }
}

/** 🚨 The service refused the request for a reason that retrying cannot fix. */
export class PlanRefusedErrorV1 extends Error{constructor(frame){super(frame.message.en);this.name="PlanRefusedErrorV1";this.code=frame.code;this.fields=frame.fields;this.message_={...frame.message};this.retry=frame.retry;}}

const sleep=(milliseconds,signal)=>new Promise((resolve,reject)=>{
 if(signal?.aborted){reject(signal.reason);return;}
 const timer=setTimeout(()=>{signal?.removeEventListener("abort",abort);resolve();},milliseconds),abort=()=>{clearTimeout(timer);reject(signal.reason);};
 signal?.addEventListener("abort",abort,{once:true});
});

const logSize=path=>{try{return statSync(path).size;}catch{return -1;}};

function tryConnect(endpoint){
 return new Promise(resolve=>{
  const socket=connect(endpoint);
  socket.once("connect",()=>{socket.removeAllListeners("error");resolve(socket);});
  socket.once("error",error=>{socket.destroy();resolve(HOST_POLICY_V1.unavailableConnectErrors.includes(error?.code)?undefined:Promise.reject(error));});
 });
}

const startupDiagnosticV1=waitSchema.definitions.Diagnostic.const;

/** 🪵 Reads only recent log bytes for one observed startup coordinate. */
/** 🌱️ What the starting service reports in its log: the phase of its last `[repo] still working after N s; last phase started: <phase>` line (the files it walked included, `done` once the profile says the phase ended) and the newest `[script] <command> · <sentence>` report written after that line, because the graph pipeline after the source phases reports through the script rows and not through profile phases; `undefined` while it has said none.
 * @see ./🧬️schema/🔣️.json */
function bootPhaseV1(path,from){
 let file;
 try{
  file=openSync(path,"r");const facts=fstatSync(file),start=Math.max(from<=facts.size?from:0,facts.size-8192),buffer=Buffer.alloc(facts.size-start);
  if(buffer.length===0)return undefined;
  const text=buffer.subarray(0,readSync(file,buffer,0,buffer.length,start)).toString("utf8"),found=[...text.matchAll(/^\[repo\] still working after \d+ s; last phase started: (\S+)(?: \((done)\))?(?: \(walked (\d+) files)?/gmu)].at(-1);
  const after=found===undefined?text:text.slice(found.index+found[0].length),report=[...after.matchAll(/^\[script\] [a-z][a-z0-9-]*:[a-z0-9-]+ · (.{1,200})$/gmu)].at(-1)?.[0].slice("[script] ".length);
  if(report!==undefined)return {kind:"activity",activity:report};
  return found===undefined?undefined:found[2]===undefined?{kind:"phase",phase:found[1]+(found[3]===undefined?"":" ("+found[3]+" files)")}:{kind:"done",phase:found[1]};
 }catch{return undefined;}finally{if(file!==undefined)try{closeSync(file);}catch{}}
}

/** 📈️ Whether the service log moved on since the last call: a line that is no heartbeat (`still working`, `still running`, an unchanged script stage) or a phase mark that differs from the last one seen. Only the bytes appended since the previous call are read, so heartbeats of an idle phase never count as progress and never push a real line out of a window.
 * @see ./🧬️schema/🔣️.json ../../🧬️schema/🔣️.json `HostPolicy.startStallMilliseconds` */
export function createStartProgressV1(path,from){
 let offset=Math.max(0,from),rest="",phase;
 const heartbeat=/^(?:\[repository:command\] still running after \d+ s|\[script\] \{"owner":"[^"]*","command":"[^"]*","stage":"[a-z]+"\})$/u,mark=/^\[repo\] still working after \d+ s; last phase started: (\S+)(?: \((done)\))?(?: \(walked (\d+) files)?/u;
 return()=>{
  let file;
  try{
   file=openSync(path,"r");const size=fstatSync(file).size;
   if(size<offset){offset=0;rest="";}
   if(size===offset)return false;
   const buffer=Buffer.alloc(Math.min(size-offset,1048576)),read=readSync(file,buffer,0,buffer.length,offset);offset+=read;
   const lines=(rest+buffer.subarray(0,read).toString("utf8")).split("\n");rest=lines.pop()??"";
   let moved=false;
   for(const line of lines){
    if(line.trim()===""||heartbeat.test(line))continue;
    const found=mark.exec(line);
    if(found===null){moved=true;continue;}
    const key=found.slice(1).join("|");if(key!==phase){phase=key;moved=true;}
   }
   return moved;
  }catch{return false;}finally{if(file!==undefined)try{closeSync(file);}catch{}}
 };
}

function startOutputV1(path,from,since,lost=false){
 let file;
 try{
  file=openSync(path,"r");const facts=fstatSync(file);
  if(!facts.isFile()||facts.mtimeMs<since)return "";
  const first=from<=facts.size?from:0,offset=Math.max(first,facts.size-startupDiagnosticV1.tailBytes),buffer=Buffer.alloc(facts.size-offset);
  const lines=buffer.subarray(0,readSync(file,buffer,0,buffer.length,offset)).toString("utf8").split("\n");
  if(offset>first)lines.shift();
  const text=lines.filter(line=>line.trim()!==""&&!line.startsWith("[script] {")&&!line.startsWith("[repo] still working")&&!line.startsWith("[repository:command] still running")&&!line.startsWith("[capacity]")).slice(-3).join(" | ");
  return lost?text.slice(0,startupDiagnosticV1.lostTailCharacters):text.slice(-startupDiagnosticV1.tailCharacters);
 }catch{return "";}finally{if(file!==undefined)try{closeSync(file);}catch{}}
}

/** 🧭️ The cause of a lost start for its notice: the explanation of the loss and the tail of the service log, each within its own budget, so a long explanation never cuts the error the log ends with.
 * @see ./🧬️schema/🔣️.json `Diagnostic` */
export function lostCauseV1(message){
 const [explanation,...rest]=message.replace(/^Host graph service unavailable \(lost\): /u,"").split("\n")[0].split(" [log: "),log=rest.join(" [log: ").replace(/\]$/u,"");
 return explanation.slice(0,startupDiagnosticV1.lostExplanationCharacters)+(log===""?"":" [log: "+log+"]");
}

function startupNoticeV1(startup,language){
 const fields={seconds:startup.limitMilliseconds/1000,seen:startup.seen,pid:startup.pid??"?",phase:startup.phase??"?",candidates:startup.candidates.map(row=>row.tag).join(", ")},render=key=>waitMessagesV1(key,fields,[language])[language];
 const logs=startup.candidates.filter(row=>row.log).map(row=>"["+row.tag+" "+row.log+"]");
 return [render(startup.mode==="phase-stall"?"stall":startup.mode==="live-ceiling"?"ceiling":"silence"),...(startup.mode==="log-silence"?[]:[render("live")]),render("candidates"),...logs].join(" ");
}

/** 🔐 Retains one stable private startup file through the host's process-owned kernel lock. */
async function tryStartupOwnerV1(path,signal){
 const{physicalLockBackendV1}=await import("../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts");
 signal?.throwIfAborted();
 const lease=physicalLockBackendV1();let owned=false;
 try{
  try{closeSync(openSync(path,"wx",0o600));}catch(error){if(error?.code!=="EEXIST")throw error;}
  lease.retain(path);
  if(!lease.tryLock("exclusive"))return;
  lease.verify();owned=true;return lease;
 }finally{if(!owned)lease.close();}
}

/** 🔐️ The refusal a service left when it ended because macOS keeps it from reading the checkout (its exit row `access-denied` of this implementation, written after `since`): the typed refusal `consent` with both languages, `undefined` when there is none; the rows of the pids in `ignore` (a service this client retired, whose row is written after its replacement started) are another generation's and never refuse the next start. */
function consentRefusalOfExitV1(runtime,since,ignore=[]){
 const row=lastAccessDenialRowV1(runtime,since,ignore);
 if(row===undefined)return undefined;
 const key=row.changed===true?"consent-launcher-changed":row.state==="waiting"?"consent-waiting":"consent-denied";
 return Object.assign(new PlanRefusedErrorV1({t:"refused",code:"consent",retry:"later",message:renderBothV1(key,{folder:String(row.folder??"?"),root:String(row.root??"?"),place:String(row.place??row.root??"?"),identity:consentIdentityV1()?.path??"repo"})}),Number.isInteger(row.pid)?{servicePid:row.pid}:{});
}

const lastAccessDenialRowV1=(runtime,since,ignore=[])=>readServiceExitRowsV1(runtime.exits).findLast(entry=>entry.event==="exit"&&entry.reason==="access-denied"&&entry.tag===runtime.tag&&entry.at>=since&&!ignore.includes(entry.pid));

const lastStartupRefusalRowV1=(runtime,since,ignore=[])=>readServiceExitRowsV1(runtime.exits).findLast(entry=>entry.event==="exit"&&entry.reason==="startup-refused"&&entry.tag===runtime.tag&&entry.at>=since&&!ignore.includes(entry.pid));

/** 🛑️ The refusal a service left when it refused to start (its exit row `startup-refused`, written after `since`): the typed refusal with both languages, `undefined` when there is none. */
function startupRefusalOfExitV1(runtime,since,ignore=[]){
 const row=lastStartupRefusalRowV1(runtime,since,ignore);
 if(row===undefined||typeof row.refusal?.message?.en!=="string"||typeof row.refusal.message.de!=="string")return undefined;
 return Object.assign(new PlanRefusedErrorV1({t:"refused",code:row.refusal.code,retry:row.refusal.retry,message:row.refusal.message}),Number.isInteger(row.pid)?{servicePid:row.pid}:{});
}

/** 🔍️ The last exit row `access-denied` of the service of `implementation` (written at or after `since`): its route (`launchd`, `direct`, `foreground`), pid, root and place, or `undefined`; what a client reads to learn which start produced a service without access. */
export function lastAccessDenialV1({implementation,environment=process.env,platform=process.platform,since=0,root}){
 return lastAccessDenialRowV1(hostEndpointsV1(implementation,environment,platform,undefined,root),since);
}

/** 🔒 The single host-wide owner of the restart after a consent denial: the first client takes the lock `restart-<tag>.lock` and runs `owned()` (retire the denied generation, start the next); every other client waits until the owner is done, up to `startCeilingMilliseconds`, and then runs `joined()`, which attaches to the generation the owner started instead of retiring it. */
export async function withRestartOwnerV1({implementation,environment=process.env,platform=process.platform,signal,policy=HOST_POLICY_V1,root},owned,joined){
 const runtime=hostEndpointsV1(implementation,environment,platform,undefined,root),lock=join(runtime.directory,"restart-"+runtime.tag+".lock");
 signal?.throwIfAborted();
 preparePrivateDirectoryV1(runtime.directory);
 const lease=await tryStartupOwnerV1(lock,signal);
 if(lease){try{signal?.throwIfAborted();return await owned();}finally{lease.close();}}
 const began=performance.now();
 for(let remaining=policy.startCeilingMilliseconds;remaining>0;remaining=policy.startCeilingMilliseconds-(performance.now()-began)){
  await sleep(Math.min(remaining,policy.startPollMilliseconds),signal);
  const released=await tryStartupOwnerV1(lock,signal);if(released){released.close();break;}
 }
 signal?.throwIfAborted();
 return joined();
}

/** 🌐 A text of the start wait in the requested languages (both when a typed error carries it).
 * @see ./🧬️schema/🔣️.json */
export function waitMessagesV1(key,fields,languages){
 const fill=text=>text.replace(/\{(\w+)\}/gu,(_all,name)=>String(fields[name]));
 return Object.fromEntries(languages.map(language=>[language,fill(waitSchema.definitions.Texts.const[language][key])]));
}

/** 🧭 The running services of this checkout other than the ones the client waits for, newest first: every `host-<tag>.json` of the runtime directory whose identity names the same checkout root, whose process lives and whose implementation is not in `skip`. Each row is a ready `{implementation,runtime}` candidate (endpoint and key of its own tag); a damaged or foreign descriptor is no row.
 * @see ./🧬️schema/🔣️.json */
export function liveServicesV1({runtime,skip=[],lives=pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}}}){
 const rows=[];
 let names;try{names=readdirSync(runtime.directory);}catch{return rows;}
 for(const name of names){
  const match=/^host-([a-f0-9]{12})\.json$/u.exec(name);if(!match||match[1]===runtime.tag)continue;
  let row;try{row=JSON.parse(readFileSync(join(runtime.directory,name),"utf8"));}catch{continue;}
  if(row?.v!==1||!Number.isSafeInteger(row.pid)||row.pid<=0||typeof row.implementation!=="string"||typeof row.endpoint!=="string"||row.identity?.root!==runtime.identity.root||row.identity?.state!==runtime.identity.state||row.identity?.execution!==runtime.identity.execution||skip.includes(row.implementation)||!lives(row.pid))continue;
  rows.push({implementation:row.implementation,pid:row.pid,startedAt:Number(row.startedAt)||0,runtime:{...runtime,tag:match[1],identity:row.identity,endpoint:row.endpoint,key:join(runtime.directory,"key-"+match[1]),descriptor:join(runtime.directory,name)}});
 }
 return rows.sort((a,b)=>b.startedAt-a.startedAt);
}

/** 🤝️ Tells that the service this start spawned ended because another service already holds the endpoint (it exited `adopted`, code 0): that start is not lost, the service that holds the endpoint is the one to wait for.
 * @see ../../🏗️composition/🌐️host/🟨️.mjs where a second start records `adopted` */
function adoptedExitV1(directory,since){const last=readServiceExitRowsV1(directory).at(-1);return last?.event==="exit"&&last.reason==="adopted"&&last.code===0&&last.at>=since;}
/** 🧮️ How many clients and plans hold the service whose descriptor is `path` besides the caller: none when the descriptor does not exist yet (nobody can have attached to a service that did not listen), unknown (`null`) when it cannot be read.
 * @see ../../🛡️drain/🟦️.ts `abandonVerdictV1` */
function othersAttachedV1(path){
 try{const found=JSON.parse(readFileSync(path,"utf8"));return Array.isArray(found.clients)?found.clients.length+(Number(found.busy)||0):null;}catch(error){return error?.code==="ENOENT"?0:null;}
}

/** 🚀 Connects to the host service of `implementation`, starting it through `spawnService` when none answers. Resolves `{socket,runtime,started}`. `spawnService` may resolve a handle `{alive():boolean}` for the process it started: while that process lives the client keeps waiting (a cold start behind a loaded host is silent for minutes, up to `startCeilingMilliseconds`), when it died without a socket the start fails at once as `lost` with the reason from the exit log; without a handle, `startTimeoutMilliseconds` of log silence ends the wait. */
export async function connectHostV1({implementation,identify,environment=process.env,platform=process.platform,spawnService,signal,onProgress=()=>{},languages=["en"],policy:given=HOST_POLICY_V1,ignorePids=[],fallback=true,equivalent,probe=probeServiceV1,live=liveServicesV1,root,confirm,loadPerCore=startLoadPerCoreV1,treeCpu=readTreeCpuMillisecondsV1,stallLoad=STALL_LOAD_POLICY_V1}){
 const policy={...HOST_POLICY_V1,...given},runtime=hostEndpointsV1(implementation,environment,platform,undefined,root),say=(key,fields)=>{const rendered=renderTextV1(key,fields,languages);return rendered??{en:key};};
 const initial={implementation,runtime},attach=async(candidate,started)=>{
  signal?.throwIfAborted();const socket=await tryConnect(candidate.runtime.endpoint);
  if(signal?.aborted){socket?.destroy();signal.throwIfAborted();}
  if(!socket)return;
  try{if(confirm)await confirm({implementation:candidate.implementation,runtime:candidate.runtime,started});signal?.throwIfAborted();return{socket,implementation:candidate.implementation,runtime:candidate.runtime,started};}
  catch(error){socket.destroy();throw error;}
 };
 const first=await attach(initial,false);
 if(first)return first;
 if(!spawnService)throw new HostUnavailableErrorV1("down");
 preparePrivateDirectoryV1(runtime.directory);
 const began=performance.now(),logSince=Date.now(),startedAt=logSince-1000;
 const initialSize=logSize(runtime.log),initialLogOffset=Math.max(0,initialSize),substantive=createStartProgressV1(runtime.log,initialLogOffset),candidates=[{...initial,logOffset:initialLogOffset}],asked={at:-Infinity};
 let owner,started=false,mine=false,scans=[-Infinity,-Infinity],announced=-2000,seen=initialSize,lastProgress=performance.now(),movedAt=performance.now(),progressAt=performance.now(),handle,checkedAt=-Infinity,living;
 const cpuMoved=createCpuProgressV1({pid:()=>handle?.pid,read:pid=>treeCpu(pid,{platform}),policy:stallLoad});
 const lives=()=>{if(typeof handle?.alive!=="function")return undefined;if(performance.now()-checkedAt>=policy.startLivenessMilliseconds){checkedAt=performance.now();try{living=handle.alive();}catch{living=undefined;}}return living;};
 const start=async()=>{
  owner=await tryStartupOwnerV1(runtime.lock,signal);
  if(!owner)return;
  const existing=await attach(initial,false);if(existing)return existing;
  owner.verify();onProgress({phase:"start",done:0,total:1,message:say("host-start",{})});signal?.throwIfAborted();owner.verify();
  started=true;const waiting=startingServiceV1(runtime.directory,runtime.tag,{maximumAge:2*policy.startCeilingMilliseconds});handle=waiting??await spawnService({runtime,implementation,environment});mine=waiting===undefined;
 };
 const older=async(due,early=false)=>{
  const lane=due?1:0;
  if(!fallback||!early&&performance.now()-scans[lane]<waitSchema.definitions.Policy.const.identifyMilliseconds)return undefined;
  if(!early)scans[lane]=performance.now();
  for(const row of live({runtime,skip:candidates.map(candidate=>candidate.implementation)})){
   signal?.throwIfAborted();
   const same=equivalent===undefined?false:await Promise.resolve(equivalent(row.implementation)).catch(()=>false)===true;
   if(!same&&!due)continue;
   if(await probe({runtime:row.runtime,implementation:row.implementation,agent:"repo-start",workspace:runtime.identity.root,servicePid:row.pid,milliseconds:waitSchema.definitions.Policy.const.fallbackProbeMilliseconds})!=="answered")continue;
   const found=await attach(row,started);
   if(found){onProgress({phase:"start",done:0,total:0,message:waitMessagesV1(same?"equivalent":"fallback",{seconds:Math.round((performance.now()-began)/1000),pid:row.pid,generation:row.implementation.slice(0,12),wanted:implementation.slice(0,12)},languages)});return{...found,fallback:true,equivalent:same};}
  }
  return undefined;
 };
 try{
  const early=await older(false,true);if(early)return early;
  const existing=await start();if(existing)return existing;
  for(;;){
   signal?.throwIfAborted();
   for(const candidate of[...candidates].reverse()){const found=await attach(candidate,started);if(found)return found;}
   const reused=await older(started&&performance.now()-began>=(policy.startFallbackMilliseconds??waitSchema.definitions.Policy.const.fallbackMilliseconds));if(reused)return reused;
   if(identify!==undefined&&performance.now()-asked.at>=waitSchema.definitions.Policy.const.identifyMilliseconds){
    asked.at=performance.now();
    try{const next=await identify();if(typeof next==="string"&&!candidates.some(candidate=>candidate.implementation===next)){candidates.push({implementation:next,runtime:hostEndpointsV1(next,environment,platform,undefined,root),logOffset:0});movedAt=performance.now();progressAt=movedAt;onProgress({phase:"start",done:0,total:0,message:waitMessagesV1("moved",{seen:candidates.length},languages)});}}catch{}
   }
   const refused=consentRefusalOfExitV1(runtime,startedAt,ignorePids);
   if(refused)throw refused;
   const startupRefused=startupRefusalOfExitV1(runtime,startedAt,ignorePids);
   if(startupRefused)throw startupRefused;
   const written=logSize(runtime.log);
   if(written!==seen){seen=written;lastProgress=performance.now();if(substantive())progressAt=lastProgress;}
   const elapsed=Math.round(performance.now()-began);
   const alive=lives();
   if(alive===false&&adoptedExitV1(runtime.exits,startedAt)){handle={alive:()=>true};living=true;movedAt=performance.now();progressAt=movedAt;}
   else if(alive===false){const log=startOutputV1(runtime.log,initialLogOffset,logSince,true);throw new HostUnavailableErrorV1("lost","Host graph service unavailable (lost): "+explainServiceLossV1(runtime.exits)+(log?" [log: "+log+"]":""));}
   if(alive===true&&cpuMoved())progressAt=performance.now();
   const stallLimit=stallLimitMillisecondsV1(policy.startStallMilliseconds,loadPerCore(),stallLoad),stalled=alive===true&&performance.now()-Math.max(movedAt,progressAt)>stallLimit;
   if(stalled||(alive===true?performance.now()-movedAt>policy.startCeilingMilliseconds:performance.now()-lastProgress>policy.startTimeoutMilliseconds)){
    const keepFrom=Math.max(1,candidates.length-startupDiagnosticV1.maximumCandidates+1),observations=[candidates[0],...candidates.slice(keepFrom)].map(candidate=>Object.freeze({tag:candidate.runtime.tag,log:startOutputV1(candidate.runtime.log,candidate.logOffset,logSince)}));
    const startup=Object.freeze({mode:stalled?"phase-stall":alive===true?"live-ceiling":"log-silence",elapsedMilliseconds:elapsed,limitMilliseconds:stalled?stallLimit:alive===true?policy.startCeilingMilliseconds:policy.startTimeoutMilliseconds,phase:bootPhaseV1(runtime.log,initialLogOffset)?.phase??null,pid:Number.isSafeInteger(handle?.pid)&&handle.pid>0?handle.pid:null,seen:candidates.length,candidates:Object.freeze(observations)});
    throw new HostUnavailableErrorV1("timeout",undefined,startup);
   }
   if(!owner){const existing=await start();if(existing)return existing;}
   if(elapsed-announced>=2000){announced=elapsed;const booting=bootPhaseV1(runtime.log,initialLogOffset);onProgress({phase:"start",done:0,total:0,message:booting===undefined?say("host-wait",{elapsed}):booting.kind==="activity"?say("host-wait-activity",{elapsed,activity:booting.activity}):say(booting.kind==="done"?"host-wait-done":"host-wait-phase",{elapsed,phase:booting.phase})});}
   await sleep(policy.startPollMilliseconds,signal);
  }
 }catch(error){
  if(mine&&typeof handle?.abandon==="function"&&abandonVerdictV1({others:othersAttachedV1(runtime.descriptor)})==="abandon"){try{await handle.abandon();}catch{}}
  throw error;
 }finally{owner?.close();}
}

const validatePlanAcceptance=validatorV1("Accepted"),validatePlanProgress=validatorV1("Progress");

function planSilenceNoticeV1(diagnostic,language){
 const text=(key,fields)=>renderTextV1(key,fields,[language])[language];
 const decision=diagnostic.decision,counts=diagnostic.counts??{};
 return [text("host-silent",{seconds:diagnostic.limitMilliseconds/1000}),text("host-silent-"+diagnostic.stage),...(diagnostic.lastProgress===undefined?[]:[text("host-silent-progress",{phase:diagnostic.lastProgress})]),...(decision===undefined?[]:[text("host-silent-decided",{branch:text("host-silent-branch-"+decision.branch),pid:decision.servicePid??"?",alive:text("host-silent-alive-"+(decision.pidAlive?"yes":"no")),quiet:Math.round(decision.quietMilliseconds/1000),generation:String(decision.implementation??"?").slice(0,12),reattached:counts.reattached??0,followed:counts.followed??0})])].join(" ");
}

/** 🔇 Reports the last confirmed evidence for a silent plan on this connection. */
const silentErrorV1=(diagnostic,progressed)=>Object.assign(new HostUnavailableErrorV1("silent","Host graph service unavailable (silent): "+["en","de"].map(language=>planSilenceNoticeV1(diagnostic,language)).join(" / ")),{progressed,planSilence:Object.freeze(diagnostic)});

/** 🩺 What a quiet plan connection says about the service process: `answered` (a fresh connection gets a `welcome` within `milliseconds`: the service is responsive, so a plan that stays quiet is a plan it no longer holds), `starved` (the connection is accepted and the process lives, but it answers nothing: a service paged out by a swapping host stalls for minutes, which is not a lost plan), `dead` (nothing listens or the process is gone). The silence of one plan is never the silence of the service: a slice worker that the host holds, a job that waits at the capacity gate or a read that is handed over are kept audible by the service itself.
 * @see ../../🧪️tests/🫥️quiet-service/🟦️.ts */
export async function probeServiceV1({runtime,implementation,agent,workspace,servicePid,milliseconds=HOST_POLICY_V1.quietProbeMilliseconds}){
 const socket=await tryConnect(runtime.endpoint);
 if(!socket)return"dead";
 const lives=()=>{if(!Number.isSafeInteger(servicePid)||servicePid<=0)return false;try{process.kill(servicePid,0);return true;}catch(error){return error?.code==="EPERM";}};
 return new Promise(resolve=>{
  let done=false;
  const finish=value=>{if(done)return;done=true;clearTimeout(timer);socket.destroy();resolve(value);},timer=setTimeout(()=>finish(lives()?"starved":"dead"),milliseconds);
  const decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,onFrame:message=>{if(message?.t==="welcome")finish("answered");},onError:()=>finish("dead")});
  socket.on("data",chunk=>decoder.push(chunk));socket.on("error",()=>finish("dead"));socket.on("close",()=>finish(lives()?"starved":"dead"));
  try{socket.write(encodeFrameV1({t:"hello",v:1,client:{name:"repo-probe",pid:process.pid,lane:agent},languages:["en"],cap:mintCapabilityV1(readServiceKeyV1(runtime.key),[{k:"scope",v:["query"]},{k:"notAfter",v:Date.now()+HOST_POLICY_V1.capabilityLifetimeMilliseconds},{k:"worktree",v:workspace},{k:"agent",v:agent}]),implementation}));}catch{finish("dead");}
 });
}

/** 🔬 Whether a progress frame of the service reports original work (a load or plan phase, or a slice the worker itself reported on) and not only that the service keeps the plan (`alive`, `queued`, or a slice step the host reports for a quiet worker).
 * @see ../../🧪️tests/🫥️quiet-service/🟦️.ts */
export const originalWorkV1=message=>message.phase==="slice"?message.observed===true:!["alive","queued"].includes(message.phase);

function exchange({socket,runtime,implementation,frame,agent,workspace,languages,signal,onProgress,sliceReport,denialWaitMilliseconds=1000,ignorePids=[],silenceMilliseconds=HOST_POLICY_V1.planSilenceMilliseconds,retainForRetry,onJobProgress,probe=probeServiceV1,quietHoldMilliseconds=HOST_POLICY_V1.quietHoldMilliseconds,replaced,replacedQuietMilliseconds=HOST_POLICY_V1.replacedQuietMilliseconds}){
 return new Promise((resolve,reject)=>{
  let finished=false,welcome,accepted=false,jobProgressed=false,lastProgress,heardAt=Date.now(),workAt=heardAt,quietSince,probing=false,asking=false,watch;
  const heard=()=>{heardAt=Date.now();quietSince=undefined;},worked=()=>{heard();workAt=heardAt;};
  const end=(settle,value,retain=false)=>{if(finished)return;finished=true;clearInterval(watch);signal?.removeEventListener("abort",abort);if(retain)retainForRetry(socket,runtime.endpoint,silenceMilliseconds);else socket.destroy();settle(value);};
  const pidLives=pid=>{if(!Number.isSafeInteger(pid)||pid<=0)return false;try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}};
  const silent=(branch,verdict)=>end(reject,silentErrorV1({stage:welcome===undefined?"before-welcome":accepted?"after-acceptance":"before-acceptance",limitMilliseconds:silenceMilliseconds,lastProgress,decision:{branch,probe:verdict??null,servicePid:welcome?.service?.pid,pidAlive:pidLives(welcome?.service?.pid),implementation:implementation,quietMilliseconds:Date.now()-(branch==="replaced-quiet"?workAt:quietSince??heardAt)}},lastProgress!==undefined),jobProgressed&&retainForRetry!==undefined);
  if(silenceMilliseconds>0){
   const tick=Math.max(10,Math.min(5000,Math.floor(silenceMilliseconds/4)));let lastTick=Date.now();
   watch=setInterval(()=>{
    const now=Date.now(),lag=now-lastTick-tick;lastTick=now;
    if(lag>tick){heardAt=Math.min(now,heardAt+lag);workAt=Math.min(now,workAt+lag);return;}
    if(!finished&&!asking&&welcome!==undefined&&replaced!==undefined&&now-workAt>=replacedQuietMilliseconds){
     asking=true;
     void Promise.resolve().then(replaced).catch(()=>false).then(yes=>{asking=false;if(yes===true&&!finished)silent("replaced-quiet");});
    }
    if(finished||probing||now-heardAt<silenceMilliseconds)return;
    quietSince??=heardAt;
    const held=now-quietSince;
    if(welcome===undefined){silent("before-welcome");return;}
    if(held>=quietHoldMilliseconds){silent("hold-expired");return;}
    probing=true;
    void Promise.resolve().then(()=>probe({runtime,implementation,agent,workspace,servicePid:welcome?.service?.pid})).catch(()=>"dead").then(verdict=>{
     probing=false;if(finished)return;
     if(verdict!=="starved"){silent(verdict==="answered"?"probe-answered":"probe-dead",verdict);return;}
     heardAt=Date.now();
     onProgress({phase:"alive",done:0,total:0,message:renderBothV1("host-service-quiet",{seconds:Math.round(held/1000),held:Math.round(held/1000),limit:Math.round(quietHoldMilliseconds/1000)})});
    });
   },tick);watch.unref?.();}
  const abort=()=>{try{socket.write(encodeFrameV1({t:"cancel",id:frame.id}));}catch{}end(reject,signal.reason??new Error("aborted"));};
  let token;
  try{token=mintCapabilityV1(readServiceKeyV1(runtime.key),[{k:"scope",v:["query"]},{k:"notAfter",v:Date.now()+HOST_POLICY_V1.capabilityLifetimeMilliseconds},{k:"worktree",v:workspace},{k:"agent",v:agent}]);}catch(error){end(reject,Object.assign(new HostUnavailableErrorV1("key"),{missing:error?.code==="ENOENT"}));return;}
  const decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,
   onFrame:message=>{
    if(finished||message===null||typeof message!=="object")return;
    if(message.t==="welcome"){
     if(welcome!==undefined)return;
     if(message.v!==1||!Array.isArray(message.features)||!message.features.includes("plan")){end(reject,new HostUnavailableErrorV1("protocol","service does not answer plan requests"));return;}
     welcome=message;worked();return;
    }
    if(message.t==="refused"&&(message.id===undefined||message.id===frame.id)){
     if(message.code==="capability"&&message.retry==="later"){end(reject,Object.assign(new HostUnavailableErrorV1("capability","Host graph service unavailable (capability): "+String(message.message?.en??"the capability token was refused")),{refusal:message,progressed:lastProgress!==undefined}));return;}
     if(message.code==="handover"){end(reject,Object.assign(new HostUnavailableErrorV1("handover","Host graph service unavailable (handover): the service hands this plan to its successor"),{progressed:true}));return;}
     if(message.retry==="fallback")end(reject,new HostUnavailableErrorV1(message.code));
     else end(reject,Object.assign(new PlanRefusedErrorV1(message),{servicePid:welcome?.service?.pid}));
     return;
    }
    if(welcome===undefined||message.id!==frame.id)return;
    if(message.t==="accepted"&&validatePlanAcceptance(message).length===0){if(!accepted){accepted=true;worked();}return;}
    if(message.t==="slice-report"&&sliceReport!==undefined&&typeof message.report==="string"){accepted=true;worked();sliceReport(message.report);return;}
    if(message.t==="progress"&&validatePlanProgress(message).length===0){
     accepted=true;lastProgress=message.phase;
     if(originalWorkV1(message))worked();else heard();
     if(["queued","load","plan","slice"].includes(message.phase)){jobProgressed=true;onJobProgress?.();}
     onProgress(message);return;
    }
    if(message.t==="plan-reply")end(resolve,{reply:message,welcome});
   },
   onError:()=>end(reject,new HostUnavailableErrorV1("protocol")),
  });
  socket.on("data",chunk=>decoder.push(chunk));
  const lost=()=>Object.assign(new HostUnavailableErrorV1("lost","Host graph service unavailable (lost): "+explainServiceLossV1(runtime.exits)),{progressed:lastProgress!==undefined,servicePid:welcome?.service?.pid});
  const began=Date.now()-2000,lostOrDenied=async()=>{for(let waited=0;waited<=denialWaitMilliseconds;waited+=50){const refused=consentRefusalOfExitV1(runtime,began,ignorePids);if(refused)return refused;if(waited<denialWaitMilliseconds)await sleep(50);}return lost();};
  const disconnected=()=>{if(!finished)void lostOrDenied().then(error=>end(reject,error));};
  socket.on("error",disconnected);
  socket.on("close",disconnected);
  if(signal?.aborted){abort();return;}
  signal?.addEventListener("abort",abort,{once:true});
  profileRoundTripV1("graph-service");
  socket.write(encodeFrameV1({t:"hello",v:1,client:{name:"repo",pid:process.pid,lane:agent},languages,cap:token,implementation})+encodeFrameV1({...frame,cap:token}));
 });
}

/** 🗝️ How long a plan request waits for the key file of a service that is being replaced: the old generation removed it and the new one writes it once it listens. */
export const PLAN_KEY_WAIT_V1=Object.freeze({maximum:30,milliseconds:1000});

/** 🔁️ How often a request starts the graph service again when it ended while it started (it never wrote an exit record: its sources moved under a landing, the machine was out of memory for the start, a peer ended it) and the growing pause before each start (`milliseconds` times the number of the restart): the request then waits for the new service instead of failing its stage; only a service that is lost `maximum` times in a row ends the request as `lost`. */
export const HOST_LOST_START_RESTARTS_V1=Object.freeze({maximum:3,milliseconds:5000});
/** 🧯️ How often a request stops a graph service that lives but makes no progress while it starts (its phase did not change for `startStallMilliseconds`: a wedged read, a start that parked) and starts the next one instead of waiting for a service that never answers: a fresh start of the same tree answers within seconds, so only a start that stalls `maximum` times in a row ends the request as the timeout `phase-stall`.
 * @see ../../🧪️tests/🔁️lost-start/🟦️.ts */
export const HOST_STALL_START_RESTARTS_V1=Object.freeze({maximum:2,milliseconds:2000});

/** 🔁️ How often a graph read on a source snapshot that lacks a module the working tree has since received (a peer's multi-file edit landed after the capture) updates the snapshot and reads again, and the pause before each update (`settleMilliseconds` times the number of the update): a read is refused when it still fails after the single replacement. */
export const SNAPSHOT_REFRESH_V1=Object.freeze({maximum:1,settleMilliseconds:2000});

/** 🎯️ Only a single unbatched plan may replace its automatic planning cut. */
export const snapshotRetryAllowedV1=(snapshot,targets,batch,refreshes,maximum)=>snapshot!==undefined&&targets.length===1&&batch===undefined&&refreshes<Math.min(1,maximum);

/** 🔁️ Handles the refusal of a graph read whose snapshot lacks a module the working tree has: says in both languages which module, waits the settle (cancellable), brings the snapshot up to date and returns the snapshot to read again; throws the refusal when no snapshot can be updated here. */
export async function refreshStaleSnapshotV1({error,count,refresh,onProgress,signal,policy=SNAPSHOT_REFRESH_V1}){
 const seconds=String(Math.round(policy.settleMilliseconds*count/100)/10);
 onProgress({phase:"start",done:0,total:0,message:renderBothV1("host-snapshot-refreshing",{...error.fields,seconds,count:String(count),limit:String(policy.maximum)})});
 await sleep(policy.settleMilliseconds*count,signal);
 const next=await refresh(signal);
 if(next===undefined)throw error;
 onProgress({phase:"start",done:0,total:0,message:renderBothV1("host-snapshot-refreshed",{digest:next.digest.slice(0,19)})});
 return next;
}

/** 🗝️ Whether a request retries after an unreadable key: only a key file that is missing (ENOENT, the service is between two generations) and not more than `maximum` times; any other failure (permission, damage) stays a refusal.
 * @see ../../🧪️tests/🚪️client/🗝️key/🟦️.ts */
export function planKeyRetryV1(error,waited){return error?.reason==="key"&&error.missing===true&&waited<PLAN_KEY_WAIT_V1.maximum;}

/** 🛟 What a request does about an unreadable key: `wait` while the service may write it back (its next check does, see `keepRootKeyV1`), `restart` once when it did not (a service of an older generation that never heals the key: it is retired and the next start writes a new one), `fail` for every other failure.
 * @see ../../🧪️tests/🛟️key-keeper/🟦️.ts */
export function planKeyActionV1(error,waited,restarted){
 if(planKeyRetryV1(error,waited))return"wait";
 return error?.reason==="key"&&error.missing===true&&!restarted?"restart":"fail";
}

/** 🛰 Requests a plan and retries lost connections. Exact progress preserves an attempt up to `reattachMaximum`. After `silenceMilliseconds` without activity for this connection's plan, the request reports its last confirmed stage and retries like a lost connection. When a silent request received job progress, its connection stays open for at most one silence interval while the retry joins the existing job. Only the current connection may answer the request. Zero disables the silence timeout.
 * A client never loses a plan to a change of the service generation: a lost connection, a silent service or a hand-over refusal after the job reported progress follows the successor (the read keeps what it finished on disk) up to `generationFollowMaximum` times without using up the attempts; the silence of a plan counts only while the service itself does not answer (`probeServiceV1`).
 * @see ../../🧪️tests/💓️keepalive/🟦️.ts */
/** 🔐️ A sealed host owns captured workers, so its plan cannot fall back to another generation. */
export const hostPlanAllowsFallbackV1=(graphPolicy,environment)=>graphPolicy!=="fresh"&&!/^[0-9a-f]{64}$/u.test(environment.SEMIO_SEALED_DOOR_DIGEST??"");

export async function requestPlanV1(options){
 const{root,implementation:initialImplementation,targets,agent,priority=5,revision,parent,dirty,arguments:invocation,tool,graphPolicy,batch,language,equivalent,signal,onProgress=()=>{},environment=process.env,platform=process.platform,spawnService,attempts=3,deadlineMs,ignorePids,silenceMilliseconds,identify,probe,quietHoldMilliseconds,replacedQuietMilliseconds,lostStarts=HOST_LOST_START_RESTARTS_V1,stallStarts=HOST_STALL_START_RESTARTS_V1,hostPolicy,loadPerCore,treeCpu,settled,wardenCause=wardenCauseOfServiceV1,refreshSnapshot=signal=>snapshotRefreshV1(environment,signal),snapshotRefresh=SNAPSHOT_REFRESH_V1}=options;
 let implementation=initialImplementation;
 const {root:canonical,snapshot}=await snapshotPlanRootsV1(environment,canonicalRootV1(root)),workspace=workspaceIdV1(canonical),languages=[language,...["en","de"].filter(other=>other!==language)],sliceReport=ownedSliceReportSinkV1(canonical,environment);
 let frame={t:"plan",id:1,workspace,root:canonical,targets:[...new Set(targets)],agent,priority,language,...(revision?{revision}:{}),...(parent?{parent}:{}),...(dirty?{dirty:{...dirty,paths:[...dirty.paths]}}:{}),...(invocation?{arguments:[...invocation]}:{}),...(tool?{tool}:{}),...(graphPolicy?{graphPolicy}:{}),...(batch?{batch}:{}),...(deadlineMs?{deadlineMs}:{}),...(/^[A-Za-z0-9_-]{8,32}$/u.test(environment.SEMIO_HOST_CAPACITY_GRANT??"")?{grant:environment.SEMIO_HOST_CAPACITY_GRANT}:{}),...(/^[A-Za-z0-9:._-]{1,128}$/u.test(environment[LEASE_OWNER_ENVIRONMENT_V1]??"")?{owner:environment[LEASE_OWNER_ENVIRONMENT_V1]}:{}),...sliceReport===undefined?{}:{sliceReport:true},...snapshot===undefined?{}:{snapshot}};
 let last,reattached=0,followed=0,capabilityRetries=0,keyWaits=0,keyRestarted=false,previous,lostRestarts=0,stallRestarts=0,refreshes=0;
 const releasePrevious=()=>previous?.release();
 const retainForRetry=(socket,endpoint,milliseconds)=>{
  releasePrevious();
  const release=()=>{
   clearTimeout(expiry);signal?.removeEventListener("abort",release);socket.off("close",release);socket.destroy();
   if(previous?.release===release)previous=undefined;
  };
  const expiry=setTimeout(release,milliseconds);expiry.unref?.();
  previous={endpoint,release};
  socket.once("close",release);signal?.addEventListener("abort",release,{once:true});
  if(signal?.aborted)release();
 };
 try{
  for(let attempt=0;attempt<attempts;attempt++){
   signal?.throwIfAborted();
   let started;
   try{started=await profilePhaseV1("graph.host.connect",()=>connectHostV1({implementation,root:canonical,...hostPolicy===undefined?{}:{policy:hostPolicy},...loadPerCore===undefined?{}:{loadPerCore},...treeCpu===undefined?{}:{treeCpu},...identify===undefined||!hostPlanAllowsFallbackV1(undefined,environment)?{}:{identify},environment,platform,spawnService,signal,onProgress,languages,fallback:hostPlanAllowsFallbackV1(graphPolicy,environment),...equivalent===undefined?{}:{equivalent},...ignorePids?{ignorePids}:{}}));}
   catch(error){
    if(error instanceof HostUnavailableErrorV1&&error.reason==="timeout"&&error.startup?.mode==="phase-stall"&&spawnService!==undefined&&stallRestarts<stallStarts.maximum){
     last=error;stallRestarts++;attempt--;
     const fields={phase:String(error.startup.phase??"?"),seconds:Math.round(error.startup.limitMilliseconds/1000),count:stallRestarts,limit:stallStarts.maximum};
     onProgress({phase:"start",done:0,total:0,message:{en:"The graph service made no progress in phase "+fields.phase+" for "+fields.seconds+" s and was stopped; starting it again, "+fields.count+" of "+fields.limit,de:"Der Graphdienst machte in Phase "+fields.phase+" "+fields.seconds+" s lang keine Fortschritte und wurde beendet; er wird erneut gestartet, "+fields.count+" von "+fields.limit}});
     await sleep(stallStarts.milliseconds*stallRestarts,signal);
     continue;
    }
    if(!(error instanceof HostUnavailableErrorV1&&error.reason==="lost"&&spawnService!==undefined&&lostRestarts<lostStarts.maximum)){if(last?.planSilence!==undefined&&error instanceof HostUnavailableErrorV1&&error.afterSilence===undefined){error.message+="\nBefore that / Davor: "+last.message;error.afterSilence=last.planSilence;}throw error;}
    last=error;lostRestarts++;attempt--;
    const cause=lostCauseV1(error.message);
    onProgress({phase:"start",done:0,total:0,message:{en:"The graph service ended while it started ("+cause+"); starting it again, "+lostRestarts+" of "+lostStarts.maximum,de:"Der Graphdienst endete beim Start ("+cause+"); er wird erneut gestartet, "+lostRestarts+" von "+lostStarts.maximum}});
    await sleep(lostStarts.milliseconds*lostRestarts,signal);
    continue;
   }
   const{socket,runtime,implementation:connected}=started;
   if(previous&&previous.endpoint!==runtime.endpoint)releasePrevious();
   try{
    const canRetry=attempt+1<attempts||reattached<HOST_POLICY_V1.reattachMaximum;
    const{reply,welcome}=await profilePhaseV1("graph.host.plan",()=>exchange({socket,runtime,implementation:connected??implementation,frame,agent,workspace,languages,signal,onProgress,sliceReport,retainForRetry:canRetry?retainForRetry:undefined,onJobProgress:releasePrevious,...silenceMilliseconds===undefined?{}:{silenceMilliseconds},...probe===undefined?{}:{probe},...quietHoldMilliseconds===undefined?{}:{quietHoldMilliseconds},...replacedQuietMilliseconds===undefined?{}:{replacedQuietMilliseconds},replaced:async()=>{const current=await(settled??identify)?.();return typeof current==="string"&&current!==(connected??implementation);},...ignorePids?{ignorePids}:{}}));
    return{reply,welcome,runtime,plan:resolvePlanV1(reply,runtime)};
   }catch(error){
    if(error instanceof PlanRefusedErrorV1&&error.code==="snapshot-stale"&&(options.refreshSnapshot!==undefined||snapshotRefresherAvailableV1(environment))&&snapshotRetryAllowedV1(frame.snapshot,targets,batch,refreshes,snapshotRefresh.maximum)){
     refreshes++;attempt--;
     frame={...frame,snapshot:await refreshStaleSnapshotV1({error,count:refreshes,refresh:refreshSnapshot,onProgress,signal,policy:snapshotRefresh})};
     continue;
    }
    if(!(error instanceof HostUnavailableErrorV1)||error.reason==="protocol"&&attempt===attempts-1)throw error;
    last=error;
    if(error.reason==="key"){
     const action=planKeyActionV1(error,keyWaits,keyRestarted);
     if(action==="fail"||action==="restart"&&spawnService===undefined)throw error;
     attempt--;
     if(action==="wait"){keyWaits++;await new Promise(done=>setTimeout(done,PLAN_KEY_WAIT_V1.milliseconds));}
     else{keyRestarted=true;await retireHostServiceV1({implementation,environment,platform,signal}).catch(()=>undefined);}
     continue;
    }
    if(error.reason==="capability"){
     if(capabilityRetries>=HOST_POLICY_V1.capabilityRetryMaximum)throw Object.assign(new PlanRefusedErrorV1({...error.refusal,retry:"never"}),{servicePid:undefined});
     capabilityRetries++;attempt--;
     onProgress({phase:"start",done:0,total:0,message:error.refusal.message});
     await sleep(HOST_POLICY_V1.generationFollowMilliseconds/4,signal);
     continue;
    }
    if(["lost","silent","handover"].includes(error.reason)&&error.progressed===true){
     const current=await(async()=>{try{return await(settled??identify)?.();}catch{return undefined;}})(),cause=serviceEndCauseV1({reason:error.reason,connected:connected??implementation,settled:current,warden:error.reason==="handover"?undefined:await wardenCause(error.servicePid).catch(()=>undefined),exit:error.message.replace(/^Host graph service unavailable \(\w+\): /u,"").split("\n")[0].slice(0,300)}),moved=cause.kind==="replaced";
     if(moved&&followed<HOST_POLICY_V1.generationFollowMaximum){
      if(error.reason==="handover"&&hostPlanAllowsFallbackV1(undefined,environment)&&typeof current==="string"&&/^[0-9a-f]{64}$/u.test(current))implementation=current;
      followed++;attempt--;
      onProgress({phase:"start",done:0,total:0,message:serviceEndMessageV1(cause,{count:followed,limit:HOST_POLICY_V1.generationFollowMaximum})});
      await sleep(HOST_POLICY_V1.generationFollowMilliseconds,signal);
     }else if(reattached<HOST_POLICY_V1.reattachMaximum){
      reattached++;attempt--;
      onProgress({phase:"start",done:0,total:0,message:serviceEndMessageV1(cause.kind==="replaced"?{kind:"lost",detail:{en:"the follow limit is used up",de:"die Folgegrenze ist aufgebraucht"}}:cause,{count:reattached,limit:HOST_POLICY_V1.reattachMaximum})});
     }
    }
   }
  }
  throw last?.reason==="silent"&&last.planSilence!==undefined?silentErrorV1({...last.planSilence,counts:{reattached,followed}},last.progressed):last;
 }finally{releasePrevious();}
}

/** 📦 The plan of a reply: inline, or read and verified from the content-addressed spill the reference names. */
export function resolvePlanV1(reply,runtime){
 if(reply.plan.tasks)return reply.plan;
 const{hash:digest,size:bytes}=reply.plan.ref,path=join(runtime.directory,"plans-"+runtime.tag,digest+".json");
 const body=readFileSync(path,"utf8");
 if(Buffer.byteLength(body)!==bytes||createHash("sha256").update(body).digest("hex")!==digest)throw new HostUnavailableErrorV1("protocol","plan reference does not match its content");
 return JSON.parse(body);
}

/** 🔗 Holds one open, request-free connection to a running host service for as long as the caller works on something that lives off the service (the remote cache endpoint it hosts): an open connection keeps the idle rule from retiring the service. Resolves a release function, or a no-op when no service runs; losing the connection is no error here, the service ending for another reason ends the work's cache access on its own. */
export async function holdHostV1({implementation,environment=process.env,platform=process.platform,agent="hold",root}){
 const runtime=hostEndpointsV1(implementation,environment,platform,undefined,root),socket=await tryConnect(runtime.endpoint);
 if(!socket)return async()=>{};
 socket.on("error",()=>{});
 socket.write(encodeFrameV1({t:"hello",v:1,client:{name:"repo",pid:process.pid,lane:agent},languages:["en"],implementation}));
 return async()=>{socket.destroy();};
}

/** 🛑 Retires the exact service named by its first status reply and bounds the post-signal wait. A silent endpoint raises the status timeout without proving retirement. */
export async function retireHostServiceV1({implementation,root,execution,environment=process.env,platform=process.platform,signal,timeoutMilliseconds=HOST_POLICY_V1.statusReplyMilliseconds,only,status=requestHostStatusV1,kill=process.kill.bind(process),pause=sleep}){
 const inspect=milliseconds=>status({implementation,...root===undefined?{}:{root},...execution===undefined?{}:{execution},environment,platform,signal,timeoutMilliseconds:Math.min(HOST_POLICY_V1.statusReplyMilliseconds,Math.max(1,Math.ceil(milliseconds)))});
 const found=await inspect(timeoutMilliseconds);
 if(!found)return{pid:undefined,retired:true};
 if(only!==undefined&&found.pid!==only)return{pid:found.pid,retired:true};
 signal?.throwIfAborted();
 try{kill(found.pid,"SIGTERM");}catch(error){if(error?.code!=="ESRCH")return{pid:found.pid,retired:false};}
 const deadline=performance.now()+timeoutMilliseconds;
 for(let remaining=deadline-performance.now();remaining>0;remaining=deadline-performance.now()){
  const current=await inspect(remaining);
  if(!current||current.pid!==found.pid)return{pid:found.pid,retired:true};
  remaining=deadline-performance.now();
  if(remaining>0)await pause(Math.min(50,remaining),signal);
 }
 return{pid:found.pid,retired:false};
}

/** 📊 Asks the exact implementation's local endpoint for status under one cancellable deadline. */
export async function requestHostStatusV1({implementation,environment=process.env,platform=process.platform,signal,timeoutMilliseconds=HOST_POLICY_V1.statusReplyMilliseconds,root,execution}){
 signal?.throwIfAborted();
 const {endpoint}=hostEndpointsV1(implementation,environment,platform,undefined,root,execution);
 return new Promise((resolve,reject)=>{
  const socket=connect(endpoint);
  let connected=false,finished=false;
  const finish=(complete,value)=>{
   if(finished)return;
   finished=true;clearTimeout(timer);signal?.removeEventListener("abort",abort);socket.destroy();complete(value);
  };
  const abort=()=>finish(reject,signal.reason),timer=setTimeout(()=>finish(reject,new HostUnavailableErrorV1("timeout")),timeoutMilliseconds);
  signal?.addEventListener("abort",abort,{once:true});
  const decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,onFrame:frame=>{if(frame.t==="service-status")finish(resolve,frame);},onError:()=>finish(resolve,undefined)});
  socket.on("data",chunk=>decoder.push(chunk));socket.on("close",()=>finish(resolve,undefined));
  socket.on("error",error=>{if(connected||HOST_POLICY_V1.unavailableConnectErrors.includes(error?.code))finish(resolve,undefined);else finish(reject,error);});
  socket.once("connect",()=>{
   if(finished)return;
   connected=true;
   socket.write(encodeFrameV1({t:"hello",v:1,client:{name:"repo",pid:process.pid,lane:"status"},languages:["en"],implementation})+encodeFrameV1({t:"host-status",id:1}));
  });
 });
}
