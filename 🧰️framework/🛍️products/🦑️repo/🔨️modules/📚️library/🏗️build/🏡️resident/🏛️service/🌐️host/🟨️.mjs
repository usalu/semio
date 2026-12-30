import{drainVerdictV1,predecessorVerdictV1}from"../../🛡️drain/🟦️.ts";
import{freeSpaceSyncV1}from"../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import {preparePrivateDirectoryV1} from "../../📨️protocol/📍️endpoint/🔐️directory/🟨️.mjs";
import {withWindowsPrivateDirectoryV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔐️private-directory/🪟️windows/🟦️.ts";
import {ownProcessIdentityV1,processHolderAliveV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟨️.mjs";
/** 🌐 The per-host graph service: one process per user holds the fact index once and answers plan and status requests from every agent, worktree and workspace over one local socket or pipe. */

import {createServer,connect} from "node:net";
import {chmodSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {createHash,randomBytes} from "node:crypto";
import {isAbsolute,join,relative,resolve} from "node:path";
import {totalmem} from "node:os";
import {idleBudgetMegabytesV1} from "../../../🧠️memory/🪫️retention/🟨️.mjs";
import {createFrameDecoderV1,encodeFrameV1} from "../../📨️protocol/🟨️.mjs";
import {HOST_POLICY_V1,renderBothV1,renderTextV1,SUPPORTED_LANGUAGES_V1,validatorV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {authorizeCapabilityV1,verifyCapabilityV1} from "../../📨️protocol/🔑️capability/🟨️.mjs";
import {keepRootKeyV1} from "../../📨️protocol/🔑️capability/🛟️keeper/🟨️.mjs";
import {workspaceIdV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {openServiceKeyV1} from "../../📨️protocol/📍️endpoint/🟨️.mjs";
import {BusyErrorV1,createGovernorV1} from "../🚦️governor/🟨️.mjs";
import {failureRefusalV1,serviceRouteV1,settleFailureMirrorV1} from "../🧯️failure/🟨️.mjs";
import {diskFullOfV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/💽️disk-full/🟦️.ts";
import {relieveFullGraphImageV1} from "../../../🧹️cache-gc/🚀️launch/🟦️.ts";
import {createIndexPoolV1} from "./🧊️pool/🟨️.mjs";
import {snapshotKeyV1,snapshotReadHeldV1} from "../../../📸️snapshot/📌️read/🟦️.ts";
import {planRetentionV1} from "./🧹️retention/🟨️.mjs";
import {probeSliceWorkerV1,workerNoticeOfStateV1,workerStateV1} from "./🩺️worker-state/🟨️.mjs";
import {boundedCacheStatsV1} from "../../../🧊️bounded/🟨️.mjs";
import {describeHostReasonV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {createHostReloadV1} from "../../🔄️reload/🟨️.mjs";
import {claimHostWardenSubjectV1,releaseHostWardenClaimV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {READY_SLICE_REPORT_POLICY_V1} from "../../../🧠️memory/📋️slice-report/🏷️owner/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
/** 🏃 Whether a build or test run of this service's own checkout (`root`) still holds a live capacity grant (its row is touched by the run's heartbeat and names a working directory inside the checkout): the service hosts the cache endpoint of that run, so a silent run, a long test suite that prints nothing, is not idle time, and the service must outlive it. The grant of a resident service (operation `interactive-service`, the host's own booking included) is no run and never keeps it, or a superseded generation would never end. A run of another checkout of the machine never keeps it: a fleet worker always holds some grant, and counting those kept every idle lane service alive for days. `directory` replaces the grant directory in tests.
 * @see ../../🧪️tests/🏃️run-in-flight/🟦️.ts */
export async function runInFlightV1(root,{directory,at=Date.now()}={}){
 try{
  const grants=directory??join((await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts")).hostCapacityDirectoryV1(process.env),"grants"),own=resolve(root);
  return readdirSync(grants).some(name=>{
   if(!name.endsWith(".json"))return false;
   try{
    const path=join(grants,name);if(at-statSync(path).mtimeMs>=120000)return false;
    const row=JSON.parse(readFileSync(path,"utf8")),checkout=row?.checkout;
    if(typeof checkout!=="string"||row.operation==="interactive-service")return false;
    const inside=relative(own,resolve(checkout));
    return inside===""||!inside.startsWith("..")&&!isAbsolute(inside);
   }catch{return false;}
  });
 }catch{return false;}
}

const jsc=await import("bun:jsc").catch(()=>undefined);
const RELEVANT_OBJECT_TYPES=16,mebibytes=bytes=>Math.round(bytes/(1024*1024)*10)/10;
/** 📏 What this process holds: resident and peak pages, collector heap and external bytes, the most frequent object types (cheap counters, no heap walk) and every bounded cache. */
function memoryStatusV1(workers=[]){
 const usage=process.memoryUsage(),peak=(()=>{try{return Number(/^VmHWM:\s+(\d+) kB/mu.exec(readFileSync("/proc/self/status","utf8"))?.[1]);}catch{return NaN;}})(),heap=jsc?.heapStats?.();
 return{rssMb:mebibytes(usage.rss),...Number.isFinite(peak)?{hwmMb:mebibytes(peak*1024)}:{},heapMb:mebibytes(heap?.heapSize??usage.heapUsed),extraMb:mebibytes(heap?.extraMemorySize??usage.external),objectCount:heap?.objectCount??0,objectTypes:Object.entries(heap?.objectTypeCounts??{}).sort((a,b)=>b[1]-a[1]).slice(0,RELEVANT_OBJECT_TYPES).map(([type,count])=>({type,count})),caches:boundedCacheStatsV1().slice(0,64),workers:workers.slice(0,2)};
}

/** ⏱️ Tracks unobserved worker time after host admission. */
export function sliceQuietSinceV1(previous,now,detail,observed){
 const decision=detail?.decision?.key;
 return observed===true||detail?.phase==="queue"||decision==="warden-held"||decision==="predecessor"?undefined:previous??now;
}

const queuePhasesV1=new Set(["predecessor","warden","capacity","worker","mixed","starting"]);
/** 🪑️ Names localized aggregate slot state without exposing any owner identities. */
export const sliceProgressTextKeyV1=decision=>"host-slice-owners-"+decision.key+(decision.key==="queued-pool"&&queuePhasesV1.has(decision.kind)?"-"+decision.kind:"");

const validateClient=validatorV1("ClientFrame");
const validateReply=validatorV1("PlanReply");

/** 🔀️ Whether a service that a newer one superseded (since `supersededSinceMs`, debounced by `graceMilliseconds`) ends now: only without a connection (idle or not) and without a plan in flight. A client between two requests, a load that stalls and a long idle never end it: a promotion drains, it never kills; a service that stalls with clients is reported (`drainVerdictV1`), not ended.
 * @see ../../🛡️drain/🟦️.ts, ../../🧪️tests/🔀️supersession-drain/🟦️.ts */
export const supersededDrainDueV1=({supersededSinceMs,nowMs,connections,inFlight,graceMilliseconds})=>supersededSinceMs!==undefined&&nowMs-supersededSinceMs>=graceMilliseconds&&connections===0&&inFlight===0;

/** 💓 Whether the descriptor of a service is stamped again: when its busy count changed, or while it is busy and its newest progress tick is more than `heartbeatMilliseconds` newer than the last stamp. A draining service stamps like a running one, because a younger generation ends a busy predecessor whose stamp is stale (`olderBusyServiceV1`).
 * @see ../../🧪️tests/🔀️supersession-drain/🟦️.ts */
export const descriptorStampDueV1=({busy,lastBusy,lastTickAt,stampedAt,heartbeatMilliseconds})=>busy!==lastBusy||busy>0&&lastTickAt>stampedAt+heartbeatMilliseconds;

/** 🚰️ Whether a draining service cuts its plans in flight now and hands them over: at once when no connection awaits an answer (the plans have no consumer and the service that follows continues from the persisted checkpoints), otherwise only for an explicit end (`stop`, `memory`, `access-denied`, SIGTERM, SIGINT, `cancelled`) after `graceMilliseconds`; a superseded or reloading service waits for its consumers however long it takes.
 * @see ../../🛡️drain/🟦️.ts, ../../🧪️tests/🚰️drain-consumers/🟦️.ts */
export const drainCutDueV1=({reason,nowMs,beganMs,consumers,graceMilliseconds=5000})=>consumers===0||!["superseded","reload"].includes(reason)&&nowMs-beganMs>=graceMilliseconds;

/** 🚨 Another live host service already owns the endpoint. */
export class HostRunningErrorV1 extends Error{constructor(endpoint){super("A host graph service already listens on "+endpoint);this.name="HostRunningErrorV1";this.code="running";}}

const MiB=1024*1024;
/** 🧭️ The decisions of a slice read that end or restart a worker or start a pass again, and how long the line that names the last one stays in every progress line after it (the next progress frame would otherwise replace it before anyone reads it). */
const NOTICE_KEYS_V1=new Set(["recycled","cut","readmitted","killed","handoff","restarted","restarted-cause","restarted-resource","round"]),NOTICE_MILLISECONDS_V1=300000;
/** 🔑 What makes two plan requests the same job: the digest of the index, the content scope (the digest of the captured inputs where the planner can bind a reply to each workspace, else the one workspace), revision, parent, tool, graph policy, arguments, targets and the dirty set. */
const jobKeyV1=(indexKey,scope,frame)=>sha(JSON.stringify([indexKey,scope,frame.revision??null,frame.parent??null,frame.tool??null,frame.graphPolicy??null,frame.grant??null,frame.owner??null,frame.arguments??null,[...new Set(frame.targets)].sort(),frame.dirty??null,snapshotKeyV1(frame.snapshot)]));
const sha=text=>createHash("sha256").update(text).digest("hex");
/** 💓 Whether a request that has been quiet for `intervalMilliseconds` is sent a keepalive frame: only while the service really holds it, that is before it is attached to a job and while a job holds it as a client, so that a request no job holds any more falls silent and its client's silence deadline ends the wait instead of a keepalive hiding the loss.
 * @see ../../🧪️tests/💓️keepalive/🟦️.ts */
export const keepaliveDueV1=({stage,held,sentAt,now,intervalMilliseconds})=>now-sentAt>=intervalMilliseconds&&(stage==="starting"||stage==="attached"&&held===true);

/** 🌊️ Samples progress during socket backpressure and sends reliable frames once the socket can accept more data. */
export async function sendHostFrameV1(connection,frame,now){
 const {socket}=connection;
 if(frame.t==="progress"&&connection.waitingForDrain!==undefined)return;
 while(connection.waitingForDrain!==undefined)await connection.waitingForDrain;
 if(socket.destroyed||!socket.writable)return;
 connection.sentAt=now();
 if(socket.write(encodeFrameV1(frame)))return;
 connection.waitingForDrain=new Promise(resolve=>{
  const done=()=>{
   socket.off("drain",done);
   socket.off("close",done);
   connection.waitingForDrain=undefined;
   resolve();
  };
  socket.once("drain",done);
  socket.once("close",done);
 });
 if(frame.t!=="progress")await connection.waitingForDrain;
}
const hangUp=socket=>{socket.end();setTimeout(()=>socket.destroy(),100).unref?.();};
const alive=(pid,startMs)=>processHolderAliveV1({pid,startMs:Number.isSafeInteger(startMs)&&startMs>0?startMs:0});
const ownStartMsV1=()=>{try{return ownProcessIdentityV1().startMs;}catch{return 0;}};

/** 🏘️ Whether two service descriptors belong to one checkout and state directory: the services of other checkouts that share the runtime directory neither supersede this one nor does it wait for them. A descriptor without identity belongs to no checkout.
 * @see ../../🧪️tests/🔀️supersession-drain/🟦️.ts */
export const sameCheckoutV1=(left,right)=>left?.root!==undefined&&left.root===right?.root&&left.state===right.state;

/** 🧹️ The one sweep where service descriptors are listed: every descriptor `host-<tag>.json` of the runtime directory whose process lives with the start time it recorded, as `{name,other}`; a descriptor whose process is gone (or whose pid a newer process reuses) is removed here, so no reader or starter leaves one behind. An unreadable descriptor is left alone (a service may be writing it), and `keep` names a descriptor never removed.
 * @see ../../🧪️tests/🧹️descriptor-sweep/🟦️.ts */
export function liveDescriptorsV1({directory,alive:exists=alive,read=name=>JSON.parse(readFileSync(join(directory,name),"utf8")),list=()=>readdirSync(directory),remove=file=>rmSync(file,{force:true}),keep=undefined}){
 const found=[];
 let names=[];try{names=list();}catch{return found;}
 for(const name of names){
  if(!/^host-[0-9a-f]{12}\.json$/u.test(name))continue;
  let other;try{other=read(name);}catch{continue;}
  let live=false;try{live=Number.isSafeInteger(other?.pid)&&other.pid>1&&exists(other.pid,other.startMs);}catch{}
  if(live)found.push({name,other});else if(name!==keep)try{remove(join(directory,name));}catch{}
 }
 return found;
}

/** 🥇️ The older service generation of this checkout that is still reading slices (its descriptor says `busy` and its process lives), `undefined` when there is none: a younger generation waits for it before it starts a worker (never ends it: one without a progress stamp within `staleMilliseconds` is reported through `stuck`), so one generation at a time works on the graph and no parallel queue forms.
 * @see ../../🧪️tests/🥇️generation-handover/🟦️.ts */
/** 🔐️ Reads a witness only while the runtime directory and descriptor have verified owner-only custody. */
export function readCustodiedDescriptorV1({directory,name,read,platform=process.platform,windows=withWindowsPrivateDirectoryV1,inspect=lstatSync,uid=process.getuid?.()}){
 if(!/^host-[0-9a-f]{12}\.json$/u.test(name))throw Error("Invalid host descriptor");
 if(platform==="win32")return windows(directory,false,guard=>{guard.verifyFile(name);return read(name);});
 const parent=inspect(directory),file=inspect(join(directory,name));
 if(uid===undefined||!parent.isDirectory()||parent.isSymbolicLink()||parent.uid!==uid||(parent.mode&0o077)!==0||!file.isFile()||file.isSymbolicLink()||file.uid!==uid||(file.mode&0o077)!==0)throw Error("Private host descriptor required");
 return read(name);
}

export function olderBusyServiceV1({directory,tag,since,identity,alive:exists=alive,read=name=>JSON.parse(readFileSync(join(directory,name),"utf8")),list=()=>readdirSync(directory),nowMs=Date.now(),staleMilliseconds=HOST_POLICY_V1.predecessorStaleMilliseconds,stuck=undefined,readWitness=name=>readCustodiedDescriptorV1({directory,name,read})}){
 try{
  for(const{name,other}of liveDescriptorsV1({directory,alive:exists,read,list,keep:"host-"+tag+".json"})){
   if(name==="host-"+tag+".json")continue;
   if(sameCheckoutV1(identity,other.identity)&&other.startedAt<since&&other.busy>0){
    if(predecessorVerdictV1({busy:other.busy,clients:0,progressAgeMs:nowMs-Math.max(Number(other.progressAt)||0,Number(other.startedAt)||0),staleMs:staleMilliseconds}).stuck)stuck?.(other,name);
    let checked;try{checked=readWitness(name);}catch{}
    const witness=checked?.pid===other.pid&&checked?.startMs===other.startMs&&checked?.instance===other.instance&&sameCheckoutV1(identity,checked?.identity)&&Number.isSafeInteger(checked.startMs)&&checked.startMs>0&&typeof checked.instance==="string"&&/^[0-9a-f]{16}$/u.test(checked.instance)&&Number.isSafeInteger(checked.workSequence)&&checked.workSequence>=0?{startMs:checked.startMs,instance:checked.instance,workSequence:checked.workSequence}:{};
    return{pid:other.pid,busy:other.busy,...witness};
   }
  }
 }catch{}
 return undefined;
}
/** 🔭️ Every live service of this workspace, whatever its implementation, state directory or stage: each descriptor of the runtime directory whose identity names `root` and whose process lives with the start time it recorded (a reused pid is none), a service that is `stopping` or draining included, newest first. `repo service host status` and `stop` act on this list, not only on the service of the implementation the caller computed, so a generation that is superseded, draining or stuck is found and ended too.
 * @see ../../⌨️command/🌐️host/🟨️.mjs */
export function liveServicesV1({directory,root,alive:exists=alive,read=name=>JSON.parse(readFileSync(join(directory,name),"utf8")),list=()=>readdirSync(directory)}){
 const found=[];
 for(const{other}of liveDescriptorsV1({directory,alive:exists,read,list})){
  if(other?.identity?.root===root)found.push({pid:other.pid,implementation:String(other.implementation??""),startedAt:Number(other.startedAt)||0,busy:Number(other.busy)||0,stopping:other.stopping===true,endpoint:String(other.endpoint??""),clients:Array.isArray(other.clients)?other.clients.map(String):[]});
 }
 return found.sort((left,right)=>right.startedAt-left.startedAt);
}

/** 🧬️ The live service generations of this checkout, newest first: every descriptor of the runtime directory with this identity whose process lives and that is not stopping, with its implementation and whether it still holds plans (`busy`). A client that wants a new generation while `generations` of them live rides the newest instead (see `settleHostImplementationV1`), so at most that many services share the host.
 * @see ../../🧪️tests/🧬️generation-cap/🟦️.ts */
export function liveGenerationsV1({directory,identity,alive:exists=alive,read=name=>JSON.parse(readFileSync(join(directory,name),"utf8")),list=()=>readdirSync(directory)}){
 const found=[];
 for(const{other}of liveDescriptorsV1({directory,alive:exists,read,list})){
  if(sameCheckoutV1(identity,other.identity)&&other.stopping!==true&&typeof other.implementation==="string")found.push({implementation:other.implementation,pid:other.pid,startedAt:Number(other.startedAt)||0,busy:Number(other.busy)||0});
 }
 return found.sort((left,right)=>right.startedAt-left.startedAt);
}

function probe(endpoint,timeout=500){
 return new Promise(resolve=>{
  const socket=connect(endpoint),done=value=>{socket.destroy();resolve(value);};
  socket.setTimeout(timeout,()=>done(false));socket.once("connect",()=>done(true));socket.once("error",()=>done(false));
 });
}

/** 🩹 Whether the content-addressed file at `path` exists and still hashes to `digest`: a file of that name whose content was damaged or left by a foreign writer is rewritten instead of trusted, because clients verify it against the digest and would refuse the plan. */
function spillIntactV1(path,digest){try{return createHash("sha256").update(readFileSync(path)).digest("hex")===digest;}catch{return false;}}

function atomicWrite(path,text,mode=0o600){
 const temporary=path+"."+randomBytes(4).toString("hex")+".tmp";
 try{writeFileSync(temporary,text,{mode});renameSync(temporary,path);}catch(error){rmSync(temporary,{force:true});throw error;}
}

/** 💽 Frees spilled slices, oldest first and never the one about to be written, until the directory's device has room for the next slice body; leftover temporary files of failed writes go first. The room comes from the device's own free-space quote, so a small runtime filesystem never fails a write that evicting a stale slice would have admitted. */
export function makeRoomV1(directory,keep,bytes){
 const entries=readdirSync(directory),free=()=>{const quote=freeSpaceSyncV1(directory);if(quote===undefined)throw refuseBuildV1("invalid","resident.resident-slice-free-space-could-not-be");return quote.availableBytes;};
 for(const name of entries)if(name.endsWith(".tmp"))rmSync(join(directory,name),{force:true});
 const spilled=entries.filter(name=>name.endsWith(".json")&&name!==keep).map(name=>({name,at:statSync(join(directory,name)).mtimeMs})).sort((a,b)=>a.at-b.at);
 for(const stale of spilled){if(free()>=bytes)break;rmSync(join(directory,stale.name),{force:true});}
}

/** 🪪️ Renders the gate's reason in the connection's language without naming unobserved capacity. */
export function renderSliceReservationV1({requested,wait,granted},seconds,languages=SUPPORTED_LANGUAGES_V1){
 const fields={seconds,requested};
 if(granted!==undefined)return renderTextV1("host-slice-reservation-granted",{...fields,granted},languages);
 if(wait===undefined)return renderTextV1("host-slice-reservation-pending",fields,languages);
 const {reason,active,queued,spareMegabytes:spare,floorMegabytes:floor,minimumMegabytes:minimum,waitedSeconds:waited}=wait,output={};
 for(const language of languages)if(SUPPORTED_LANGUAGES_V1.includes(language))Object.assign(output,renderTextV1("host-slice-reservation-wait",{...fields,reason:describeHostReasonV1(language,reason),active,queued,spare,floor,minimum,waited},[language]));
 return output;
}

/** 🔒️ Renders in each language of the connection why a slice load waits for a graph writer lock: which lock, its place in line, and who holds it (process, agent, how long, what it is doing), so the wait never reads as a silent stall. The lock may belong to a load of another selection that hashes to the same fact shard.
 * @see ../../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs */
export function renderLeaseWaitV1(wait,seconds,languages=SUPPORTED_LANGUAGES_V1){
 const output={},minutes=Math.floor(wait.seconds/60);
 for(const language of languages)if(SUPPORTED_LANGUAGES_V1.includes(language)){
  const say=(key,fields)=>renderTextV1(key,fields,[language])[language],lock=say("host-lease-lock-"+wait.lock.kind,{number:wait.lock.number??0,resource:wait.resource}),held=minutes>0?say("host-lease-held-minutes",{minutes}):say("host-lease-held-seconds",{seconds:wait.seconds}),agent=wait.agent===undefined?"":say("host-lease-agent",{agent:wait.agent}),state=wait.state===undefined?"":say("host-lease-state-"+wait.state,{}),progress=wait.phase===undefined?"":wait.done===undefined?say("host-lease-phase",{phase:wait.phase}):say("host-lease-progress",{phase:wait.phase,done:wait.done,total:wait.total}),eta=wait.etaMinutes===undefined?"":say("host-lease-eta",{minutes:wait.etaMinutes});
  Object.assign(output,renderTextV1("host-lease-wait",{seconds,lock,position:wait.position,queued:wait.queued,pid:wait.pid,agent,held,holder:state+progress+eta},[language]));
 }
 return output;
}

/** 🌐 Creates the service; call `start()`, then wait for `closed`. `access` (`{root,platform,home}`, default the working directory and the running system) names the checkout whose refusal by macOS is the missing file access consent: after answering such a request the service closes itself with the reason `access-denied` instead of staying alive without the consent. `ports.planner` is `{identify?,load,plan,contentDigest?,bind?}` (`contentDigest` and `bind` together let workspaces with equal captured inputs share one job, `bind` answering each client's own pin, manifest and revision) (see `createGraphPlannerPortV1`); `ports.admission` defaults to the fair governor. */
/** 🛟️ The standing grant of the graph service: every plan depends on the service, so the warden must never end it for lacking a capacity grant or for the memory it holds. `tick` claims it (infrastructure, never suspended, cancelled only at severe danger after every other cancellable subject) for each of `pids` with the larger of `minimumMegabytes` and `peakBasisPoints` of the largest resident set seen (`resident` reads it in megabytes), and `release` removes the claims; a claim is refreshed within the freshness window of the warden.
 * @see ../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts */
export function standingServiceClaimV1({pids,resident=()=>process.memoryUsage().rss/1048576,policy=HOST_POLICY_V1.serviceStandingGrant,claim=claimHostWardenSubjectV1,release=releaseHostWardenClaimV1}){
 let peak=0;const owned=[...new Set(pids)].filter(pid=>Number.isSafeInteger(pid)&&pid>1);
 return Object.freeze({
  tick(){peak=Math.max(peak,Number(resident())||0);const grantMegabytes=Math.max(policy.minimumMegabytes,Math.ceil(peak*policy.peakBasisPoints/10000));for(const pid of owned)try{claim(pid,{grantMegabytes,stopped:false,owner:"graph-service",infrastructure:true});}catch{}return grantMegabytes;},
  release(){for(const pid of owned)try{release(pid);}catch{}},
 });
}

const serviceCapacityCoordinatorsV1=new WeakMap();

/** 🛎️ Shares the service grant across startup and every concurrent plan. */
export function serviceCapacityCoordinatorV1(capacity){
 let current=serviceCapacityCoordinatorsV1.get(capacity);if(current)return current;
 let active=0,state="full",serial=Promise.resolve(),rebuilding;
 const ready=Promise.resolve(capacity.ready).then(value=>{if(value&&typeof value==="object"&&!value.SEMIO_HOST_CAPACITY_GRANT)state="bypassed";});
 const enqueue=work=>{const next=serial.then(work,work);serial=next.catch(()=>{});return next;};
 const serving=()=>enqueue(async()=>{await ready;if(active!==0||state!=="full")return;state="unknown";if(await capacity.serve())state="serving";});
 const wait=(promise,signal)=>{
  if(!signal)return promise;signal.throwIfAborted();
  return new Promise((resolve,reject)=>{const abort=()=>{signal.removeEventListener("abort",abort);reject(signal.reason??Error("cancelled"));};signal.addEventListener("abort",abort,{once:true});promise.then(value=>{signal.removeEventListener("abort",abort);resolve(value);},error=>{signal.removeEventListener("abort",abort);reject(error);});if(signal.aborted)abort();});
 };
 current=Object.freeze({
  start:async()=>{try{await serving();}catch{}},
  plan:async(planner,input)=>{
   const signal=input?.signal;signal?.throwIfAborted();active++;
   try{
    const admitted=enqueue(async()=>{await ready;if(active===0)return;if(state==="serving"||state==="unknown"){const controller=new AbortController();rebuilding=controller;try{if(!await capacity.rebuild(controller.signal))throw Error("Graph service capacity rebuild refused");state="full";}finally{if(rebuilding===controller)rebuilding=undefined;}}});
    await wait(admitted,signal);signal?.throwIfAborted();return await planner.plan(input);
   }finally{active--;if(active===0){rebuilding?.abort();const idle=serving().catch(()=>{});if(!signal?.aborted)await idle;}}
  },
 });
 serviceCapacityCoordinatorsV1.set(capacity,current);return current;
}

/** 🛎️ Runs every plan under the shared service grant. */
export function withServiceCapacityV1(planner,capacity){
 if(capacity===undefined)return planner;const coordinator=serviceCapacityCoordinatorV1(capacity);
 return Object.freeze({...planner,plan:input=>coordinator.plan(planner,input)});
}

/** 🛎️ Demotes startup only when no plan is active. */
export async function startServiceCapacityV1(capacity){await serviceCapacityCoordinatorV1(capacity).start();}

export function createHostServiceV1(options){
 const{runtime,ports,implementation,log=()=>{},now=()=>Date.now(),requireCapability=true,onExit=()=>{},environment=process.env}=options;
 const policy=Object.freeze({...HOST_POLICY_V1,...(options.policy??{}),reload:Object.freeze({...HOST_POLICY_V1.reload,...(options.policy?.reload??{})})});
 const failureStreak={cause:"",count:0},planner=withServiceCapacityV1(ports.planner,ports.serviceCapacity);
 const posix=process.platform!=="win32",instance=randomBytes(8).toString("hex"),startedAt=now();
 const route=serviceRouteV1(environment),idleLimit=route==="direct"?Math.min(policy.implicitIdleShutdownMilliseconds??policy.idleShutdownMilliseconds,policy.idleShutdownMilliseconds):policy.idleShutdownMilliseconds,owner={route,pid:process.ppid,idleSeconds:Math.ceil(idleLimit/1000)};
 const governor=ports.admission??createGovernorV1({maximumInFlight:policy.maximumInFlight,maximumQueued:policy.maximumQueued});
 const pool=createIndexPoolV1({maximumBytes:policy.maximumIndexBytes,maximumEntries:policy.maximumWorkspaces,now,onEvict:key=>{for(const memoKey of[...memo.keys()])if(memoKey.startsWith(key))memo.delete(memoKey);}});
 const memo=new Map(),workspaces=new Map(),connections=new Set(),spills=join(runtime.directory,"plans-"+runtime.tag);
 const counters={plans:0,hits:0,refused:0,evictedWorkspaces:0,jobs:0,coalesced:0,abandoned:0},jobs=new Map(),planned={budgetRefusals:0,load:undefined,computed:0,milliseconds:0,lastMilliseconds:0,captureFiles:0,captureProbes:0,unstaged:0};
 let standing,standingTimer,server,rootKey,keeper,closeResolve,closing=false,lastActivity=now(),idleTimer,residentTimer,cacheTimer,sweepTimer,reloadTimer,supersededSince,lastProgressAt=0,lastTickAt=0,stampedAt=0,workSequence=0;
 const closed=new Promise(resolve=>{closeResolve=resolve;});
 const touch=()=>{lastActivity=now();};

 const send=(connection,frame)=>sendHostFrameV1(connection,frame,now);
 const refuse=(connection,id,code,key,fields,retry)=>{
  counters.refused++;
  return send(connection,{t:"refused",...(id!==undefined?{id}:{}),code,message:renderBothV1(key,fields),retry,...code==="snapshot-stale"?{fields}:{}});
 };
 const text=(connection,key,fields)=>{try{return renderTextV1(key,fields,connection.languages??["en","de"])??renderBothV1(key,fields);}catch(error){log("message-key-unknown",String(error?.message??error));if(!key.startsWith("host-slice"))throw error;return renderBothV1(key.startsWith("host-slice-owners")?"host-slice-owners":"host-slice-detail",fields);}};

 const sweepPlans=(live=[])=>{
  try{
   const at=Date.now(),files=readdirSync(spills).map(name=>{try{const stat=statSync(join(spills,name));return{name,bytes:stat.size,ageMilliseconds:Math.max(0,at-stat.mtimeMs)};}catch{return undefined;}}).filter(Boolean);
   for(const name of planRetentionV1({files,live,policy:{retainMilliseconds:policy.planRetainMilliseconds,maximumAgeMilliseconds:policy.planMaximumAgeMilliseconds,maximumBytes:policy.planMaximumBytes,maximumEntries:policy.planMemoEntries}}))rmSync(join(spills,name),{force:true});
  }catch{}
 };
 const slicePresent=plan=>plan.slice===undefined||existsSync(join(spills,plan.slice.hash+".json"));
 const spill=plan=>{
  const body=JSON.stringify(plan),digest=createHash("sha256").update(body).digest("hex");
  mkdirSync(spills,{recursive:true,mode:0o700});
  const path=join(spills,digest+".json");
  if(!spillIntactV1(path,digest)){makeRoomV1(spills,digest+".json",Buffer.byteLength(body));atomicWrite(path,body);}else utimesSync(path,new Date(),new Date());
  sweepPlans([digest+".json"]);
  return{ref:{hash:digest,size:Buffer.byteLength(body)}};
 };

 const retainWorkspace=workspace=>{
  workspace.active++;
  return()=>{workspace.active--;workspace.lastUsedAt=now();};
 };
 const openWorkspace=frame=>{
  let workspace=workspaces.get(frame.workspace);
  if(workspace){workspaces.delete(frame.workspace);workspaces.set(frame.workspace,workspace);workspace.lastUsedAt=now();return workspace;}
  if(workspaceIdV1(frame.root)!==frame.workspace)return undefined;
  try{if(!lstatSync(frame.root).isDirectory())return undefined;}catch{return undefined;}
  for(const idle of[...workspaces.values()]){if(workspaces.size<policy.maximumWorkspaces)break;if(idle.active===0)closeWorkspace(idle.id);}
  workspace={id:frame.workspace,root:frame.root,lastUsedAt:now(),plans:0,active:0,handle:undefined,indexKey:undefined};
  workspaces.set(frame.workspace,workspace);
  return workspace;
 };
 const closeWorkspace=id=>{
  const workspace=workspaces.get(id);if(!workspace)return;
  workspaces.delete(id);counters.evictedWorkspaces++;
  workspace.handle?.release();workspace.handle=undefined;
 };
 const indexKeyOf=async(workspace,signal)=>workspace.handle?workspace.indexKey:(await ports.planner.identify?.({root:workspace.root,signal}))??sha("workspace\0"+workspace.id);
 const scopeOf=async(workspace,frame,signal)=>{
  const digest=ports.planner.contentDigest&&ports.planner.bind?await ports.planner.contentDigest({root:workspace.root,workspace:workspace.id,targets:frame.targets,arguments:frame.arguments,tool:frame.tool,graphPolicy:frame.graphPolicy,dirty:frame.dirty,signal}):undefined;
  return digest===undefined?"workspace:"+workspace.id+"\0"+workspace.root:"content:"+digest;
 };
 const ensureIndex=async(workspace,signal,phases,progress,key)=>{
  if(workspace.handle)return{hit:true};
  const started=performance.now();
  await progress("load",0,1,"host-load",{workspace:workspace.id});
  const handle=await pool.acquire(key,loadSignal=>ports.planner.load({root:workspace.root,workspace:workspace.id,signal:loadSignal}),signal);
  if(workspaces.get(workspace.id)!==workspace){handle.release();throw Object.assign(new Error("closed"),{code:"closed"});}
  if(workspace.handle)handle.release();else{workspace.handle=handle;workspace.indexKey=key;}
  phases.push({phase:"load",ms:Math.round((performance.now()-started)*1000)/1000});
  return{hit:handle.hit};
 };

 async function runPlan(connection,frame){
  counters.plans++;touch();
  if(closing)return refuse(connection,frame.id,"shutdown","shutdown",{},"fallback");
  if(supersededSince!==undefined&&connection.implementation!==implementation)return refuse(connection,frame.id,"stale","host-stale",{},"fallback");
  if(requireCapability){
   const token=frame.cap??connection.cap,caveats=token?verifyCapabilityV1(rootKey,token):undefined;
   if(!token)return refuse(connection,frame.id,"capability","capability-missing",{},"later");
   if(!caveats)return refuse(connection,frame.id,"capability","capability-forged",{tag:runtime.tag},"later");
   const denial=authorizeCapabilityV1(caveats,{commandClass:"query",command:"plan",cwd:frame.root,now:now(),projects:frame.targets.map(target=>target.split(":")[0]),worktree:frame.workspace,agent:frame.agent});
   if(denial?.code==="capability"&&denial.reason==="expired")return refuse(connection,frame.id,"capability","capability-expired",{},"later");
   if(denial)return refuse(connection,frame.id,denial.code,denial.code==="scope"?"scope":"capability",{class:"query"},"never");
  }
  const controller=new AbortController();connection.requests.set(frame.id,controller);
  const deadline=frame.deadlineMs?setTimeout(()=>controller.abort(Object.assign(new Error("deadline"),{code:"deadline"})),frame.deadlineMs):undefined;
  const client={connection,frame,controller,stage:"starting",aliveKey:"host-alive",job:undefined},began=now();
  const alive=setInterval(()=>{if(keepaliveDueV1({stage:client.stage,held:client.job?.clients.has(client),sentAt:connection.sentAt??began,now:now(),intervalMilliseconds:policy.requestKeepaliveMilliseconds}))void send(connection,{t:"progress",id:frame.id,phase:"alive",done:0,total:0,message:text(connection,client.aliveKey,{seconds:Math.round((now()-began)/1000)})});},Math.max(10,Math.floor(policy.requestKeepaliveMilliseconds/2)));alive.unref?.();
  let releaseWorkspace;
  try{
   await send(connection,{t:"accepted",id:frame.id,queue:governor.queued});
   controller.signal.throwIfAborted();
   const workspace=openWorkspace(frame);
   if(!workspace){await refuse(connection,frame.id,"invalid","host-unknown-workspace",{workspace:frame.workspace},"never");return;}
   if(frame.snapshot!==undefined&&!(options.snapshotHeld??snapshotReadHeldV1)(frame.snapshot,workspace.root)){await refuse(connection,frame.id,"invalid","host-unknown-snapshot",{digest:frame.snapshot.digest.slice(0,19),root:frame.snapshot.root},"never");return;}
   releaseWorkspace=retainWorkspace(workspace);
   client.aliveKey="host-alive-identify";
   const indexKey=await indexKeyOf(workspace,controller.signal);
   client.aliveKey="host-alive-scope";
   const scope=await scopeOf(workspace,frame,controller.signal);
   client.aliveKey="host-alive";
   let outcome,relieved=false;
   for(;;){
    do outcome=await attach(workspace,client,indexKey,scope);while(outcome.error?.code==="unanswered"&&!controller.signal.aborted);
    if(outcome.error&&!relieved&&!controller.signal.aborted&&diskFullOfV1(outcome.error)!==undefined){
     relieved=true;client.aliveKey="host-alive-relieve";
     const relief=await(options.relieveGraphImage??relieveFullGraphImageV1)(workspace.root,{signal:controller.signal});
     log("graph-image-relief",JSON.stringify(relief));client.aliveKey="host-alive";
     if(relief.relieved){client.job=undefined;continue;}
    }
    break;
   }
   if(outcome.error)throw outcome.error;
  }catch(error){
   if(error instanceof BusyErrorV1)await refuse(connection,frame.id,"busy","busy",{inFlight:error.inFlight,queued:error.queued},"later");
   else if(error?.code==="handover")await refuse(connection,frame.id,"handover","host-service-handover",{reason:String(error.reason)},"later");
   else if(error?.code==="memory-pressure"){planned.budgetRefusals++;await refuse(connection,frame.id,"memory","host-memory-pressure-"+error.kind,{value:error.value,limit:error.limit,seconds:error.seconds},"later");}
   else if(error?.code==="slice-worker-failing"){await refuse(connection,frame.id,"failed","host-slice-worker-failing",{count:error.count,exit:error.exit,cause:error.cause},"never");}
   else if(error?.code==="slice-snapshot-stale"){await refuse(connection,frame.id,"snapshot-stale","host-slice-snapshot-stale",error.fields,"later");}
   else if(error?.code==="slice-import-missing"){await refuse(connection,frame.id,"stale",error.key,error.fields,"later");}
   else if(error?.code==="slice-restarts"){await refuse(connection,frame.id,"stale","host-slice-restarts",{restarts:error.restarts,exit:error.exit},"later");}
   else if(error?.code==="memory-budget"){planned.budgetRefusals++;await refuse(connection,frame.id,"memory","host-memory-budget",{current:error.currentMegabytes,limit:error.limitMegabytes,margin:error.marginMegabytes},"later");}
   else if(error?.code==="plan-memory"){planned.budgetRefusals++;log("graph-plan-too-heavy",JSON.stringify({stage:error.stage,operation:error.operation,megabytes:error.currentMegabytes,limit:error.limitMegabytes,available:error.availableMegabytes,reserve:error.reserveMegabytes,reason:error.reason,worker:error.sample}));await refuse(connection,frame.id,"unserved","host-graph-plan-too-heavy",{stage:error.stage,operation:error.operation,megabytes:error.currentMegabytes,limit:error.limitMegabytes,available:error.availableMegabytes,reserve:error.reserveMegabytes},"later");}
   else if(error?.name==="RepoError"&&error.code==="stalled")await refuse(connection,frame.id,"stalled","host-stalled",{minutes:error.values?.minutes??0},error.values?.retry==="later"?"later":"never");
   else if(error?.code==="unknown-target")await refuse(connection,frame.id,"invalid","host-unknown-target",{target:error.target},"never");
   else if(controller.signal.aborted||error?.name==="AbortError"){
    const reason=controller.signal.reason;
    if(reason?.code==="deadline")await refuse(connection,frame.id,"deadline","deadline",{milliseconds:frame.deadlineMs},"never");
    else if(reason?.code==="handover")await refuse(connection,frame.id,"handover","host-service-handover",{reason:String(reason.reason)},"later");
    else await refuse(connection,frame.id,"shutdown","shutdown",{},"never");
   }else{
    await settleFailureMirrorV1();
    const failure=failureRefusalV1(error,{streak:failureStreak,sameCauseMaximum:policy.sliceRestartSameCauseMaximum,log,logPath:runtime.log,root:options.access?.root??process.cwd(),liveRoot:frame.root,snapshotRoot:frame.snapshot?.root,platform:options.access?.platform,home:options.access?.home});
    await refuse(connection,frame.id,failure.code,failure.key,failure.fields,failure.retry);
    if(failure.key==="access-denied")void drainAndExit("access-denied");
   }
  }finally{releaseWorkspace?.();clearTimeout(deadline);clearInterval(alive);connection.requests.delete(frame.id);touch();}
 }

 /** 🤝 Attaches a client to the running job of an identical request, or starts the job; resolves when the job answered this client, rejects-by-outcome when it failed, and detaches the client (cancelling the job with its last client) when the client goes away first. */
 function attach(workspace,client,indexKey,scope){
  const key=jobKeyV1(indexKey,scope,client.frame);
  client.workspace=workspace;
  let job=jobs.get(key);
  if(job)counters.coalesced++;else{job=startJob(key,workspace,client.frame,indexKey);}
  job.clients.add(client);client.job=job;client.stage="attached";
  for(const replay of job.progress.values())void sendProgress(client,replay);
  return new Promise(resolve=>{
   client.resolve=resolve;
   const gone=()=>{
    job.clients.delete(client);
    if(job.clients.size===0){if(jobs.get(key)===job)jobs.delete(key);job.controller.abort(Object.assign(new Error("abandoned"),{code:"abandoned"}));counters.abandoned++;}
    resolve({error:client.controller.signal.reason??new Error("aborted")});
   };
   if(client.controller.signal.aborted)gone();else client.controller.signal.addEventListener("abort",gone,{once:true});
   job.settled.then(()=>client.controller.signal.removeEventListener("abort",gone));
  });
 }

 const ownerLine=row=>row.name+" ("+(row.kind??"-")+", "+Math.round(row.seconds)+", "+(row.rows??0)+")";
 const withNoticeV1=(connection,notice,rest,message)=>{
  if(notice===undefined)return message;
  const extra=text(connection,"host-slice-owners-"+notice.key,{...rest,owners:"",used:notice.used,budget:notice.budget,kind:notice.kind??"",minimum:notice.minimum??0,floor:notice.floor??0,limit:notice.limit??0,cause:notice.cause??"",pid:notice.pid??0,phase:notice.phase??"-",cpu:notice.cpu??0,still:notice.still??0});
  if(typeof message!=="object"||message===null||typeof extra!=="object"||extra===null)return message;
  return Object.fromEntries(Object.entries(message).map(([language,line])=>[language,extra[language]===undefined?line:line+" | "+extra[language]]));
 };
 const sendProgress=(client,{phase,done,total,key,fields},observed=false)=>{const{running,decision,reservation,leaseWait,notice,...rest}=fields,owners=running===undefined?undefined:running.slice(0,3).map(ownerLine).join(", ");return send(client.connection,{t:"progress",id:client.frame.id,phase,done,total,...observed?{observed:true}:{},message:withNoticeV1(client.connection,notice,rest,leaseWait!==undefined?renderLeaseWaitV1(leaseWait,rest.seconds,client.connection.languages):reservation===undefined?text(client.connection,owners===undefined?key:decision===undefined?"host-slice-owners":sliceProgressTextKeyV1(decision),{...rest,...owners===undefined?{}:{owners},...decision===undefined?{}:{used:decision.used,budget:decision.budget,kind:decision.kind??"",minimum:decision.minimum??0,floor:decision.floor??0,limit:decision.limit??0,cause:decision.cause??""}}):renderSliceReservationV1(reservation,rest.seconds,client.connection.languages))});};

 const settleAfterJobV1=async()=>{if(jobs.size>0||governor.inFlight>0)return;try{await ports.settle?.();}catch{}};
 function startJob(key,workspace,frame,indexKey){
  const controller=new AbortController(),job={key,controller,clients:new Set(),answered:new Set(),progress:new Map()};
  jobs.set(key,job);counters.jobs++;
  const progress=(phase,done,total,messageKey,fields,observed=true)=>{
   lastTickAt=now();if(observed)lastProgressAt=now();
   const row={phase,done,total,key:messageKey,fields};job.progress.set(phase,row);
   return Promise.all([...job.clients].map(client=>sendProgress(client,row,observed===true&&phase==="slice")));
  };
  const finish=outcome=>{for(const client of[...job.clients])client.resolve?.(outcome.error===undefined&&!job.answered.has(client)?{error:Object.assign(refuseBuildV1("failed","resident.the-graph-job-ended-without-an-answer"),{code:"unanswered"})}:outcome);job.clients.clear();if(jobs.get(key)===job)jobs.delete(key);};
  job.settled=run(job,workspace,frame,progress,indexKey).then(()=>finish({}),error=>finish({error})).then(settleAfterJobV1);
  return job;
 }

 async function run(job,workspace,frame,progress,indexKey){
  const phases=[],releaseWorkspace=retainWorkspace(workspace);let release;
  try{
   const queued=performance.now();
   release=await governor.enter(frame.agent+"/"+frame.priority,job.controller.signal,position=>{void progress("queued",0,0,"queued",{position},false);});
   job.progress.delete("queued");
   phases.push({phase:"queued",ms:Math.round((performance.now()-queued)*1000)/1000});
   job.controller.signal.throwIfAborted();
   const{hit}=await ensureIndex(workspace,job.controller.signal,phases,progress,indexKey);
   const memoKey=jobKeyV1(workspace.indexKey,workspace.id,frame),started=performance.now();
   const cursor=frame.dirty?.cursor,live=frame.dirty!==undefined;
   let plan=live?undefined:memo.get(memoKey);
   if(plan!==undefined&&!slicePresent(plan)){memo.delete(memoKey);plan=undefined;}
   const planHit=plan!==undefined;
   if(planHit){memo.delete(memoKey);memo.set(memoKey,plan);if(plan.slice)try{utimesSync(join(spills,plan.slice.hash+".json"),new Date(),new Date());}catch{}}
   else{
    await progress("plan",0,frame.targets.length,frame.targets.includes("*:*")?"host-plan-roster":"host-plan",{targets:frame.targets.length});
     const subscribers=()=>[...job.clients].filter(client=>client.frame.sliceReport===true&&!client.controller.signal.aborted&&!client.reportPending);
     const reportProgress=(milliseconds,detail,observed)=>{
      if(detail?.semantic===true&&observed===true&&workSequence<Number.MAX_SAFE_INTEGER)workSequence++;
      if(detail?.decision!==undefined&&NOTICE_KEYS_V1.has(detail.decision.key))job.notice={decision:detail.decision,atMs:Date.now()};
      const now=Date.now();
      job.quietAt=sliceQuietSinceV1(job.quietAt,now,detail,observed);
      const quietMilliseconds=job.quietAt===undefined?0:now-job.quietAt;
      if(detail?.reservation!==undefined)job.reservation=detail.reservation;
      if(typeof detail?.sliceReport==="string")job.report=detail.sliceReport;
      if(quietMilliseconds>=policy.workerQuietNoticeMilliseconds){
       if(job.probedAt===undefined||now-job.probedAt>=policy.workerProbeMilliseconds){job.probedAt=now;job.facts=(ports.probeWorker??probeSliceWorkerV1)(job.report);}
       const state=workerStateV1({reservation:job.reservation,facts:job.facts,clock:job.clock,nowMs:now,hangMilliseconds:policy.workerHangMilliseconds});
       job.clock=state.clock;job.quietNotice=workerNoticeOfStateV1(state,Math.round(quietMilliseconds/1000));
      }else{job.quietNotice=undefined;job.facts=undefined;job.clock=undefined;job.probedAt=undefined;}
      if(detail?.sliceReport!==undefined){
       const report=detail.sliceReport;
       if(typeof report==="string"&&Buffer.byteLength(report)<=READY_SLICE_REPORT_POLICY_V1.fileBytes)return Promise.all(subscribers().map(client=>{
        client.reportPending=true;
        return send(client.connection,{t:"slice-report",id:client.frame.id,report}).finally(()=>{client.reportPending=false;});
       }));
       return;
      }
      return progress("slice",milliseconds,0,detail===undefined?"host-slice":detail.step===true?(detail.done>detail.total?"host-slice-step-over":"host-slice-step"):"host-slice-detail",{seconds:detail?.step===true?detail.done:Math.round(milliseconds/1000),...detail?{bound:detail.total,phase:detail.phase,done:detail.done,total:detail.total,...detail.reservation===undefined?{}:{reservation:detail.reservation},...detail.leaseWait===undefined?{}:{leaseWait:detail.leaseWait},...detail.running===undefined?{}:{running:detail.running,...detail.decision===undefined?{}:{decision:detail.decision}}}:{},...job.quietNotice!==undefined?{notice:job.quietNotice}:detail?.decision===undefined&&job.notice!==undefined&&Date.now()-job.notice.atMs<NOTICE_MILLISECONDS_V1?{notice:job.notice.decision}:{}},observed);
     };
     const answer=await planner.plan({index:workspace.handle,targets:frame.targets,revision:frame.revision,parent:frame.parent,dirty:frame.dirty,cursor,agent:frame.agent,priority:frame.priority,workspace:workspace.id,root:workspace.root,arguments:frame.arguments,tool:frame.tool,graphPolicy:frame.graphPolicy,grant:frame.grant,owner:frame.owner,snapshot:frame.snapshot,batch:frame.batch,signal:job.controller.signal,progress:reportProgress,wantsReport:()=>subscribers().length>0});
    if(answer.stats?.seal?.line)log("plan-seal",answer.stats.seal.line);
    planned.computed++;planned.lastMilliseconds=Math.round(performance.now()-started);planned.milliseconds+=planned.lastMilliseconds;planned.captureFiles=answer.stats?.captureFiles??0;planned.captureProbes=answer.stats?.captureProbes??0;planned.unstaged=answer.stats?.unstaged??0;planned.load=answer.stats?.load;
    plan={revision:answer.revision,tasks:answer.tasks,...answer.slice?{slice:spill(answer.slice).ref}:{},...answer.manifest?{manifest:answer.manifest}:{},...answer.pin?{pin:answer.pin}:{}};
    if(!live&&!answer.pin){memo.set(memoKey,plan);while(memo.size>policy.planMemoEntries)memo.delete(memo.keys().next().value);}
   }
   phases.push({phase:"plan",ms:Math.round((performance.now()-started)*1000)/1000});
   workspace.plans++;if(hit&&planHit)counters.hits++;
   const reply={t:"plan-reply",revision:plan.revision,...plan.manifest?{manifest:plan.manifest}:{},...plan.pin?{pin:plan.pin}:{},...plan.slice?{slice:plan.slice}:{},plan:plan.tasks.length>policy.maximumInlinePlanTasks?spill({tasks:plan.tasks}):{tasks:plan.tasks},progress:phases,cacheHits:hit&&planHit?1:0};
   if(validateReply({...reply,id:1}).length)throw refuseBuildV1("invalid","resident.planner-produced-an-invalid-reply",{validateReply:String(validateReply({...reply,id:1})[0])});
   const bound=client=>ports.planner.bind?ports.planner.bind({root:client.workspace.root,workspace:client.workspace.id,agent:client.frame.agent,reply,signal:job.controller.signal}):undefined;
   for(let pending=[...job.clients];pending.length>0;pending=[...job.clients].filter(client=>!job.answered.has(client)))await Promise.all(pending.map(async client=>{
    job.answered.add(client);
    const own=await bound(client),full={...reply,...own,id:client.frame.id};
    if(own&&validateReply(full).length)throw refuseBuildV1("invalid","resident.planner-bound-an-invalid-reply",{validateReply:String(validateReply(full)[0])});
    return send(client.connection,full);
   }));
  }finally{try{release?.();}finally{releaseWorkspace();}}
 }

 const status=id=>{
  const stats=pool.stats();
  return{t:"service-status",id,pid:process.pid,instance,implementation,startedAt,...runtime.identity?{identity:{...runtime.identity,tag:runtime.tag,directory:runtime.directory,endpoint:runtime.endpoint,log:runtime.log}}:{},owner,rssMb:Math.round(process.memoryUsage().rss/MiB*10)/10,indexBytes:stats.bytes,indexes:stats.indexes,
   workspaces:[...workspaces.values()].map(w=>({id:w.id,root:w.root,indexKey:w.indexKey??"0".repeat(64),indexBytes:w.indexKey===undefined?0:pool.size(w.indexKey),lastUsedAt:w.lastUsedAt,plans:w.plans})),sliceWorkers:ports.workers?.status?.()??[],memory:memoryStatusV1(ports.workers?.memory?.()),plans:{total:counters.plans,hits:counters.hits,computed:planned.computed,lastMilliseconds:planned.lastMilliseconds,totalMilliseconds:planned.milliseconds,captureFiles:planned.captureFiles,captureProbes:planned.captureProbes,unstaged:planned.unstaged,budgetRefusals:planned.budgetRefusals,...planned.load===undefined?{}:{load:planned.load}},clients:connections.size,queue:governor.queued,inFlight:governor.inFlight,...reload?{reload:reload.state()}:{}};
 };

 function handleConnection(socket){
  if(connections.size>=policy.maximumClients){socket.end(encodeFrameV1({t:"refused",code:"busy",message:renderBothV1("busy",{inFlight:governor.inFlight,queued:governor.queued}),retry:"later"}));return;}
  const connection={socket,languages:undefined,cap:undefined,requests:new Map(),helloDone:false,implementation:undefined,sentAt:undefined,waitingForDrain:undefined,statusOnly:false,planned:false};
  connections.add(connection);
  const decoder=createFrameDecoderV1({maximumFrameBytes:policy.maximumFrameBytes,
   onFrame:frame=>{
    const errors=validateClient(frame);
    if(errors.length){void refuse(connection,typeof frame?.id==="number"?frame.id:undefined,"invalid","invalid",{reason:errors[0]},"never").then(()=>hangUp(socket));return;}
    if(frame.t==="hello"){
     if(connection.helloDone){void refuse(connection,undefined,"invalid","invalid",{reason:"hello twice"},"never");return;}
     if(frame.implementation!==undefined&&frame.implementation!==implementation){void refuse(connection,undefined,"stale","host-stale",{},"fallback").then(()=>hangUp(socket));return;}
     connection.helloDone=true;connection.label=frame.client?(frame.client.lane??frame.client.name)+"@"+frame.client.pid:"unknown@0";connection.languages=frame.languages;connection.cap=frame.cap;connection.implementation=frame.implementation;
     void send(connection,{t:"welcome",v:1,features:["plan","host-status"],service:{pid:process.pid,instance,startedAt,implementation,generation:null,watcher:{backend:"none",trust:"none",cursor:"0"}},limits:{maximumFrameBytes:policy.maximumFrameBytes,maximumInFlight:policy.maximumInFlight}});
     return;
    }
    if(!connection.helloDone){void refuse(connection,undefined,"invalid","invalid",{reason:"hello first"},"never").then(()=>hangUp(socket));return;}
    if(frame.t==="ping"){void send(connection,{t:"pong",n:frame.n});return;}
    if(frame.t==="cancel"){connection.requests.get(frame.id)?.abort(Object.assign(new Error("cancelled"),{code:"cancelled"}));return;}
    if(frame.t==="host-status"){if(!connection.planned)connection.statusOnly=true;void send(connection,status(frame.id));return;}
    if(frame.t==="plan"){
     connection.planned=true;connection.statusOnly=false;
     if(connection.requests.has(frame.id)){void refuse(connection,frame.id,"invalid","invalid",{reason:"request id in use"},"never");return;}
     void runPlan(connection,frame);return;
    }
    void refuse(connection,frame.id,"unknown-command","unknown-command",{command:frame.t==="request"?frame.command:frame.t},"never");
   },
   onError:error=>{void refuse(connection,undefined,"invalid","invalid",{reason:error.message},"never").then(()=>hangUp(socket));},
  });
  socket.on("data",chunk=>decoder.push(chunk));
  socket.on("end",()=>{if(connection.requests.size===0)socket.end();});
  socket.on("error",()=>{});
  socket.on("close",()=>{connections.delete(connection);for(const controller of connection.requests.values())controller.abort(Object.assign(new Error("disconnected"),{code:"disconnected"}));if(!connection.statusOnly)touch();});
 }

 let listening=false;
 async function listen(){
  const tryListen=()=>new Promise((resolve,reject)=>{
   server=createServer({allowHalfOpen:false},handleConnection);
   server.once("error",reject);server.listen(runtime.endpoint,()=>{server.off("error",reject);resolve();});
  });
  try{await tryListen();}
  catch(error){
   if(error?.code!=="EADDRINUSE")throw error;
   if(await probe(runtime.endpoint)){
    const stopping=()=>{try{return JSON.parse(readFileSync(runtime.descriptor,"utf8")).stopping===true;}catch{return false;}};
    if(!stopping())throw new HostRunningErrorV1(runtime.endpoint);
    const deadline=now()+policy.takeoverMilliseconds;
    while(now()<deadline&&await probe(runtime.endpoint))await new Promise(resolve=>setTimeout(resolve,50));
    if(await probe(runtime.endpoint))throw new HostRunningErrorV1(runtime.endpoint);
   }
   if(posix)rmSync(runtime.endpoint,{force:true});
   await tryListen();
  }
  listening=true;
  if(posix)try{chmodSync(runtime.endpoint,0o600);}catch{}
 }

 let lastBusy=0,lastClients="",stuckLogged=false;const ownStartMs=ownStartMsV1();
 const clientLabels=()=>[...new Set([...connections].filter(c=>c.helloDone).map(c=>c.label))].sort();
 const writeDescriptor=(stopping=false)=>{
  try{atomicWrite(runtime.descriptor,JSON.stringify({v:1,pid:process.pid,startMs:ownStartMs,instance,startedAt,endpoint:runtime.endpoint,protocol:1,implementation,...runtime.identity?{identity:runtime.identity}:{},owner,busy:lastBusy,progressAt:Math.max(lastTickAt,startedAt),workSequence,clients:clientLabels(),...(stopping?{stopping:true}:{})}));}catch(error){log("descriptor-failed",String(error));}
 };

 const newerSibling=()=>{
  try{
   for(const name of readdirSync(runtime.directory)){
    if(!/^host-[0-9a-f]{12}\.json$/u.test(name)||name==="host-"+runtime.tag+".json")continue;
    const other=JSON.parse(readFileSync(join(runtime.directory,name),"utf8"));
    if(sameCheckoutV1(runtime.identity,other.identity)&&other.startedAt>startedAt&&!other.stopping&&alive(other.pid,other.startMs))return true;
   }
  }catch{}
  return false;
 };

 const plansInFlight=()=>Math.max(governor.inFlight,[...connections].reduce((count,connection)=>count+connection.requests.size,0));

 let restoring=false;
 const restoreSocket=()=>{
  if(restoring||!posix||!listening||closing||existsSync(runtime.endpoint))return;
  restoring=true;
  try{preparePrivateDirectoryV1(runtime.directory);const old=server;old.close();server=createServer({allowHalfOpen:false},handleConnection);server.once("error",error=>{restoring=false;log("socket-restore-failed",String(error?.message??error));});server.listen(runtime.endpoint,()=>{try{chmodSync(runtime.endpoint,0o600);}catch{}restoring=false;log("socket-restored",runtime.endpoint);writeDescriptor();});}
  catch(error){restoring=false;log("socket-restore-failed",String(error?.message??error));}
 };
 /** 💓 Keeps the busy count and the progress stamp of the descriptor current: the services that follow read it to tell a working predecessor from a stuck one, so it is stamped by the sweep and, while this service drains, by its own heartbeat. */
 const stampDescriptor=()=>{
  const busy=ports.workers?.active?.()??0;
  const held=clientLabels().join(",");
  if(listening&&(held!==lastClients||descriptorStampDueV1({busy,lastBusy,lastTickAt,stampedAt,heartbeatMilliseconds:5000}))){lastBusy=busy;lastClients=held;stampedAt=lastTickAt;writeDescriptor(closing);}
 };
 const sweep=()=>{
  const at=now();
  restoreSocket();
  if(keeper!==undefined&&!closing){const kept=keeper.tick();if(kept==="restored")log("key-restored",runtime.key);if(listening&&!existsSync(runtime.descriptor))writeDescriptor();}
  for(const workspace of[...workspaces.values()])if(workspace.active===0&&at-workspace.lastUsedAt>policy.workspaceIdleMilliseconds)closeWorkspace(workspace.id);
  const rss=(ports.resident?.rss??(()=>process.memoryUsage().rss))(),governed=(ports.workers?.active?.()??0)>0||governor.inFlight>0||[...workspaces.values()].some(workspace=>workspace.active>0)||[...connections].some(connection=>connection.requests.size>0);
  const idleLimit=Math.min(policy.maximumResidentBytes,idleBudgetMegabytesV1((ports.hostMegabytes??(()=>totalmem()/1048576))())*1048576);
  if(!governed&&rss>idleLimit){
   for(const id of[...workspaces.keys()])closeWorkspace(id);
   pool.clear();memo.clear();globalThis.Bun?.gc?.(true);
   if((ports.resident?.rss??(()=>process.memoryUsage().rss))()>idleLimit*1.25)void drainAndExit("memory");
  }
  stampDescriptor();
  supersededSince=newerSibling()?supersededSince??at:undefined;
  if(supersededSince!==undefined&&!stuckLogged&&drainVerdictV1({wanted:"",stallMs:policy.reload.drainStallMilliseconds,services:[{generation:implementation,clients:connections.size,inFlight:plansInFlight(),stalledMs:at-Math.max(supersededSince,lastProgressAt)}]})[0].stuck){stuckLogged=true;log("drain-stuck",String(connections.size)+" clients, "+String(plansInFlight())+" plans");}
  if(supersededDrainDueV1({supersededSinceMs:supersededSince,nowMs:at,connections:connections.size,inFlight:plansInFlight(),graceMilliseconds:policy.supersededGraceMilliseconds}))void drainAndExit("superseded");
 };

 /** 🥇️ Hands every plan that has not started its worker over to the service that follows once the drain is cut (never at the supersession itself: a read queued, waiting for capacity or restarting after a cut keeps its place and finishes on the code it pinned): the clients of a job still queued here (governor or slice pool) get the refusal `handover` (retry `later`) and ask the newer generation, so the queue lives in one generation; a worker that already runs is not touched.
 * @see ../../🧪️tests/🥇️generation-handover/🟦️.ts */
 function handOverQueued(reason){
  const error=Object.assign(new Error("handover"),{code:"handover",reason});
  for(const job of jobs.values())if(job.progress.has("queued"))job.controller.abort(error);
  try{ports.workers?.handover?.(error);}catch{}
 }
 const cacheStop=new AbortController();let cacheRunning=false;
 /** 🔄 The reload of this service onto a newer implementation (`ports.reload` = `{identify,replace}`, see `createHostReloadV1`): the replacement starts first, then this service drains: it refuses new plans, lets every plan with an awaiting consumer run to completion and ends with the reason `reload`. `identify` also learns whether nobody is connected and no plan runs, because a service with a pinned set gives way only then. */
 const reload=ports.reload?createHostReloadV1({implementation,identify:signal=>ports.reload.identify(signal,failureStreak.count>=policy.sliceRestartSameCauseMaximum,connections.size===0&&plansInFlight()===0),replace:ports.reload.replace,drain:()=>drainAndExit("reload"),policy:policy.reload,now,log}):undefined;
 /** 🗄 One tick of the host cache upkeep (`ports.cache.tick`): single-flight, cancelled with the service, a failure is logged and never reaches a client. */
 const cacheTick=()=>{
  if(cacheRunning||closing||!ports.cache?.tick)return;
  cacheRunning=true;
  Promise.resolve().then(()=>ports.cache.tick(cacheStop.signal)).catch(error=>{if(!cacheStop.signal.aborted)log("cache-tick-failed",String(error?.stack??error));}).finally(()=>{cacheRunning=false;});
 };

 /** 🚪️ Ends the service: it stops accepting, lets every plan in flight run (a reload or a superseded service until its last consumer is gone, only an explicit end such as `stop` after 5 s), then hands each plan still running over: its client gets the refusal `handover` (retry `later`) within `policy.handoverFlushMilliseconds`, asks the service that follows again, and that service continues the read from the persisted owner checkpoints and memo rows; only a service without file access ends its plans with `shutdown`.
 * @see ../../../🧭️invocation/🛰️plan/🟦️.ts `requestInvocationPlanV1`, the client that asks again after a hand-over */
 async function drainAndExit(reason){
  if(closing)return;
  closing=true;log("shutdown",reason);
  clearInterval(idleTimer);clearInterval(residentTimer);clearInterval(cacheTimer);clearInterval(reloadTimer);cacheStop.abort(new Error("shutdown"));
  const heartbeat=setInterval(stampDescriptor,Math.max(50,policy.residentCheckMilliseconds));heartbeat.unref?.();
  if(listening)writeDescriptor(true);
  for(const connection of connections)void send(connection,{t:"notice",kind:"draining",message:text(connection,"shutdown",{})});
  server?.close();
  const began=now(),awaiting=()=>[...connections].filter(c=>c.requests.size>0).length,cut=()=>drainCutDueV1({reason,nowMs:now(),beganMs:began,consumers:awaiting()});
  while((governor.inFlight>0||[...connections].some(c=>c.requests.size>0))&&!cut())await new Promise(resolve=>setTimeout(resolve,20));
  const handover=Object.assign(new Error("handover"),{code:"handover",reason}),flushed=performance.now();
  handOverQueued(reason);
  for(const connection of connections)for(const controller of connection.requests.values())controller.abort(reason==="access-denied"?new Error("shutdown"):handover);
  while([...connections].some(connection=>connection.requests.size>0)&&performance.now()-flushed<policy.handoverFlushMilliseconds)await new Promise(resolve=>setTimeout(resolve,10));
  clearInterval(heartbeat);
  for(const connection of connections)connection.socket.destroy();
  for(const id of[...workspaces.keys()])closeWorkspace(id);
  pool.clear();memo.clear();
  if(listening){if(posix)rmSync(runtime.endpoint,{force:true});rmSync(runtime.descriptor,{force:true});rmSync(runtime.key,{force:true});}
  clearInterval(standingTimer);standing?.release();clearInterval(sweepTimer);
  closeResolve(reason);onExit(reason);
 }

 return{
  instance,closed,pool,counters,
  async start(){
   preparePrivateDirectoryV1(runtime.directory);
   rootKey=openServiceKeyV1(runtime.key);
   keeper=keepRootKeyV1({path:runtime.key,key:rootKey,touch:[runtime.descriptor],refreshMilliseconds:policy.keyRefreshMilliseconds,now});
   await listen();writeDescriptor();
   if(ports.serviceCapacity!==undefined)void startServiceCapacityV1(ports.serviceCapacity);
   standing=ports.standingClaim===false?undefined:standingServiceClaimV1({pids:[process.pid,process.ppid],...ports.standingClaim??{}});standing?.tick();standingTimer=setInterval(()=>standing?.tick(),Math.max(50,policy.serviceStandingGrant.refreshMilliseconds));standingTimer.unref?.();
   sweepPlans();sweepTimer=setInterval(sweepPlans,Math.max(50,policy.planSweepMilliseconds));sweepTimer.unref?.();
   idleTimer=setInterval(()=>{if(connections.size===0&&governor.inFlight===0&&now()-lastActivity>idleLimit)void (ports.runInFlight??(()=>runInFlightV1(options.access?.root??process.cwd())))().then(running=>{if(running)lastActivity=now();else if(connections.size===0&&governor.inFlight===0&&now()-lastActivity>idleLimit)void drainAndExit("idle");});},Math.max(250,Math.min(idleLimit/4,30000)));idleTimer.unref?.();
   residentTimer=setInterval(sweep,Math.max(50,policy.residentCheckMilliseconds));residentTimer.unref?.();
   if(reload){reloadTimer=setInterval(()=>{void reload.tick(cacheStop.signal);},Math.max(50,policy.reload.checkMilliseconds));reloadTimer.unref?.();}
   if(ports.cache?.tick){cacheTimer=setInterval(cacheTick,Math.max(50,policy.cacheTickMilliseconds));cacheTimer.unref?.();cacheTick();}
   return{instance,endpoint:runtime.endpoint};
  },
  stop:reason=>drainAndExit(reason??"stop"),
  rootKey:()=>rootKey,
  status:()=>status(1),
  sweep,
  reload:reload?{tick:signal=>reload.tick(signal),state:reload.state}:undefined,
 };
}
