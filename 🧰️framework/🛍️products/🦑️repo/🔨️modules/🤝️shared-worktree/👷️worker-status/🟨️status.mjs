import {spawn,spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {appendFileSync,chmodSync,closeSync,existsSync,fstatSync,mkdirSync,openSync,readFileSync,readSync,rmSync,watch} from "node:fs";
import {createConnection,createServer} from "node:net";
import {homedir,userInfo} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {readDarwinProcessStartV1} from "../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {readTopologyV1} from "./🟨️topology.mjs";
import {readMachinesV1} from "./🟨️machines.mjs";
import {startIdentityPublisherV1} from "./🟨️identity.mjs";
import {accountsCatalogV1,readAccountsSaltV1,readAccountsV1,redactAccountsV1,revealAccountV1,startAccountsPublisherV1} from "./🟨️accounts.mjs";
import {clearV1,planClearV1,readStorageV1,storageTargetsV1} from "./💽️storage/🟨️.mjs";
import service from "./🧬️service.json" with {type:"json"};

const PEER=/^[a-z0-9][a-z0-9-]{0,39}$/u,VERB=/^[a-z][a-z-]{0,39}$/u,ID=/^[a-f0-9]{32}$/u,MAXIMUM_TIME=253402300799999;
const STATES=["running","succeeded","failed","refused","interrupted"],OPERATIONS=["identity","status","watch","transcript","topology","drain","machines","storage","clear-plan","clear","accounts","account-reveal"],TARGET=/^[a-z][a-z0-9-]{0,39}$/u;

/** 🏷️ The launchd label, systemd unit and scheduled task of the worker status service of an account. */
export const workerStatusServiceV1=Object.freeze({macos:"tech.semio.fleet.worker-status",linux:"semio-fleet-worker-status.service",windows:"semio-fleet-worker-status"});

/** ⏱️ The rules of the service: heartbeat freshness of the components, the refresh of `watch`, the bounds of the journal tail, the default and maximum page, the drain deadline and the client restart back-off. */
export const workerStatusPolicyV1=Object.freeze({...service.$defs.bounds.const,replicaFreshMs:20000,buildAgentFreshMs:30000,meshFreshMs:15000,meshPort:22977,watchMs:5000,tailBytes:4*1048576,limit:5000,maximumLimit:100000,searchTranscripts:2000,drainMs:10000,backoffMs:1000,backoffMaximumMs:60000,stableMs:60000,probeMs:1000});

/** 💬️ One bilingual notice of the service. */
export function workerStatusNoticeV1(key,values={}){
 const fill=text=>text.replace(/\{(\w+)\}/gu,(_,name)=>String(values[name]??""));
 const texts={
  "status.bad-request":["The request is not a valid worker status request: {reason}","Die Anfrage ist keine gültige Worker-Status-Anfrage: {reason}"],
  "status.draining":["The worker status service is draining and accepts no new requests","Der Worker-Status-Dienst leert sich und nimmt keine neuen Anfragen an"],
  "status.transcript-missing":["No transcript is stored for {id}","Für {id} ist kein Protokoll gespeichert"],
  "status.failed":["The worker status request failed: {error}","Die Worker-Status-Anfrage ist fehlgeschlagen: {error}"],
  "status.already-running":["The worker status service already runs as pid {pid}","Der Worker-Status-Dienst läuft bereits als PID {pid}"],
  "status.identity-failed":["The identity of this machine could not be published: {error}","Die Identität dieser Maschine konnte nicht veröffentlicht werden: {error}"],
  "status.accounts-failed":["The tool accounts of this machine could not be published: {error}","Die Werkzeugkonten dieser Maschine konnten nicht veröffentlicht werden: {error}"],
  "status.starting":["The worker status service starts as pid {pid} and binds {socket}","Der Worker-Status-Dienst startet als PID {pid} und bindet {socket}"],
  "status.listening":["The worker status service listens on {socket}","Der Worker-Status-Dienst lauscht auf {socket}"],
  "status.client-exited":["The menu bar client exited with {code}; restart in {delay} ms","Der Menüleisten-Client endete mit {code}; Neustart in {delay} ms"],
  "status.client-quit":["The menu bar client was quit by the user and stays closed until the next start","Der Menüleisten-Client wurde vom Benutzer beendet und bleibt bis zum nächsten Start geschlossen"],
  "status.drained":["The worker status service drained and stopped","Der Worker-Status-Dienst wurde geleert und beendet"],
  "status.recycling":["The worker status service holds {megabytes} MB (budget {budget} MB) and ends so that its supervisor starts it fresh","Der Worker-Status-Dienst belegt {megabytes} MB (Budget {budget} MB) und endet, damit sein Aufseher ihn frisch startet"],
  "status.watch-stalled":["A watch client did not read for {seconds} s ({bytes} bytes unsent); its connection is closed","Ein Watch-Client hat {seconds} s lang nicht gelesen ({bytes} Bytes ungesendet); seine Verbindung wird geschlossen"]
 }[key];
 return {key,en:fill(texts[0]),de:fill(texts[1])};
}

/** 📂️ The per-account mesh directory where the fleet gate writes its journals (same rule as `meshDirectoryV1` of the mesh, `SEMIO_FLEET_MESH_DIR` overrides it).
 * @see ../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs */
export function workerStatusMeshDirectoryV1(environment=process.env,platform=process.platform){
 if(environment.SEMIO_FLEET_MESH_DIR)return environment.SEMIO_FLEET_MESH_DIR;
 const home=environment.HOME??environment.USERPROFILE??homedir();
 return platform==="darwin"?join(home,"Library","Application Support","semio","fleet","mesh"):platform==="win32"?join(home,"AppData","Local","semio","fleet","mesh"):join(home,".local","share","semio","fleet","mesh");
}

/** 📁️ The owner-only folder of the service (socket, access audit, installed client): outside every worktree and every folder that asks for a consent. `SEMIO_WORKER_STATUS_DIR` overrides it (tests). */
export function workerStatusDirectoryV1(environment=process.env,platform=process.platform){
 if(environment.SEMIO_WORKER_STATUS_DIR)return environment.SEMIO_WORKER_STATUS_DIR;
 const home=environment.HOME??environment.USERPROFILE??homedir();
 return platform==="darwin"?join(home,"Library","Application Support","semio","fleet","worker-status"):platform==="win32"?join(environment.LOCALAPPDATA??join(home,"AppData","Local"),"semio","fleet","worker-status"):join(environment.XDG_DATA_HOME??join(home,".local","share"),"semio","fleet","worker-status");
}

/** 🔌️ The local interface of the service: a Unix domain socket in the owner-only service folder, a named pipe of the account on Windows. `SEMIO_WORKER_STATUS_SOCKET` overrides it. */
export function workerStatusSocketV1(environment=process.env,platform=process.platform){
 if(environment.SEMIO_WORKER_STATUS_SOCKET)return environment.SEMIO_WORKER_STATUS_SOCKET;
 return platform==="win32"?`\\\\.\\pipe\\semio-worker-status-${userInfo().username}`:join(workerStatusDirectoryV1(environment,platform),"status.sock");
}

const integer=value=>Number.isSafeInteger(value)?value:null;
const time=value=>Number.isSafeInteger(value)&&value>0&&value<=MAXIMUM_TIME?value:null;

/** 🧮️ Projects the gate journals into command rows, newest first: an outcome with an `id` closes its start, an outcome without a valid verb is a refusal, a start without an outcome is `running` while its process lives (`alive(pid,atMs)`) and `interrupted` otherwise. Same rules as `ActivityReader.Project` of the Windows client; fixture `🧪️activity.json`.
 * @see ./🪟️windows/Activity.cs */
export function projectActivityV1(starts,completed,alive){
 const rows=[],finished=new Set();
 for(const row of completed){
  const atMs=time(row?.atMs),peer=row?.peer,verb=row?.verb,id=typeof row?.id==="string"?row.id:"";
  if(atMs===null||typeof peer!=="string"||!PEER.test(peer)||typeof row.ok!=="boolean")continue;
  if(ID.test(id)){if(finished.has(id))continue;finished.add(id);}
  const valid=typeof verb==="string"&&VERB.test(verb);
  rows.push({id:ID.test(id)?id:null,atMs,peer,verb:valid?verb:null,state:row.ok?"succeeded":valid?"failed":"refused",
   capture:row.capture==="present"||row.capture==="failed"?row.capture:null,durationMs:integer(row.durationMs)!==null&&row.durationMs>=0?row.durationMs:null,exitCode:integer(row.exitCode)});
 }
 for(const row of starts){
  const atMs=time(row?.atMs),id=row?.id,pid=row?.pid;
  if(row?.version!==1||atMs===null||typeof id!=="string"||!ID.test(id)||typeof row.peer!=="string"||!PEER.test(row.peer)||typeof row.verb!=="string"||!VERB.test(row.verb)||!Number.isSafeInteger(pid)||pid<=0||finished.has(id))continue;
  finished.add(id);
  rows.push({id,atMs,peer:row.peer,verb:row.verb,state:alive(pid,atMs)?"running":"interrupted",capture:null,durationMs:null,exitCode:null});
 }
 return rows.sort((left,right)=>right.atMs-left.atMs);
}

/** 📜️ The JSON lines of the last `bytes` of a journal (a cut first line is dropped, broken lines are skipped); `[]` when it cannot be read. */
export function readJournalTailV1(file,bytes=workerStatusPolicyV1.tailBytes){
 let handle;
 try{
  handle=openSync(file,"r");
  const size=fstatSync(handle).size,length=Math.min(size,bytes),buffer=Buffer.alloc(length);
  readSync(handle,buffer,0,length,size-length);
  const lines=buffer.toString("utf8").split("\n");
  if(length<size)lines.shift();
  return lines.flatMap(line=>{if(line.trim()==="")return [];try{const value=JSON.parse(line);return value!==null&&typeof value==="object"?[value]:[];}catch{return [];}});
 }catch{return [];}
 finally{if(handle!==undefined)closeSync(handle);}
}

const laterProcesses=new Set(),LATER_MAXIMUM=4096;
/** 💓️ Whether the process `pid` lives and was started no later than `atMs` (a reused pid of a later process is not the command that started then). The kernel tells the start where it can; only where it does not (another account's process) the process table is asked. A number that was read as belonging to a later process never returns to the command, so that answer is kept; a look that read no start (`ps` timed out or said nothing) is not kept, and the next one decides.
 * @see ./🧪️process-alive.json */
export function processAliveV1(pid,atMs,platform=process.platform,nowMs=Date.now(),{start=readDarwinProcessStartV1,table=spawnSync,later=laterProcesses}={}){
 const key=pid+":"+atMs;
 if(later.has(key))return false;
 try{process.kill(pid,0);}catch(error){if(error?.code!=="EPERM")return false;}
 if(platform==="win32")return true;
 const judge=startMs=>{
  if(startMs<=atMs+1000)return true;
  if(later.size>=LATER_MAXIMUM)later.clear();
  later.add(key);
  return false;
 };
 const startMs=start(pid,platform);
 if(startMs!==undefined)return judge(startMs);
 const out=table("ps",["-o","etime=","-p",String(pid)],{encoding:"utf8",timeout:2000});
 const match=/^\s*(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+)\s*$/u.exec(out.stdout??"");
 if(match===null)return out.status===0;
 return judge(nowMs-(((Number(match[1]??0)*24+Number(match[2]??0))*60+Number(match[3]))*60+Number(match[4]))*1000);
}

const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
const fresh=(value,nowMs,limit)=>{const at=time(value?.wallMs??value?.atMs);return {state:at===null?"missing":nowMs-at<limit?"running":"stopped",atMs:at};};

/** 🔎️ Keeps the rows that match every given filter: origin, verb, outcome and time window exactly, `text` as a case-insensitive part of the origin, the verb or, for the newest `searchTranscripts` rows with a stored transcript, its command, stdout or stderr. */
export function filterActivityV1(rows,filter={},transcript=()=>null,policy=workerStatusPolicyV1){
 const text=typeof filter.text==="string"?filter.text.toLowerCase():undefined;
 let searched=0;
 return rows.filter(row=>{
  if(filter.peer!==undefined&&row.peer!==filter.peer||filter.verb!==undefined&&row.verb!==filter.verb||filter.state!==undefined&&row.state!==filter.state)return false;
  if(filter.sinceMs!==undefined&&row.atMs<filter.sinceMs||filter.untilMs!==undefined&&row.atMs>filter.untilMs)return false;
  if(text===undefined||row.peer.includes(text)||(row.verb??"").includes(text))return true;
  if(row.capture!=="present"||searched>=policy.searchTranscripts)return false;
  searched++;
  const record=transcript(row.id);
  return record!==null&&[record.command,record.stdout,record.stderr].some(part=>typeof part==="string"&&part.toLowerCase().includes(text));
 });
}

/** 📼️ The stored transcript `id` of the gate (schema `🧬️transcript.json`), `null` for an invalid id, a missing or unreadable file or a record of another id. */
export function readTranscriptV1(meshDirectory,id){
 if(typeof id!=="string"||!ID.test(id))return null;
 const record=readJson(join(meshDirectory,"gate-transcripts",`${id}.json`));
 return record?.id===id&&record.version===1?record:null;
}

/** 📊️ The status snapshot of this worker (schema `🧬️status.json`): replica, build agent and mesh listener from their heartbeats, and the gate commands after `filter`, at most `limit` of them. */
export function readWorkerStatusV1({worktree,meshDirectory,nowMs=Date.now(),limit=workerStatusPolicyV1.limit,filter={},alive=processAliveV1,policy=workerStatusPolicyV1}){
 const cache=join(worktree,".cache","f"),origin=readJson(join(meshDirectory,"origin.json"))?.originId??readJson(join(cache,"machine.json"))?.originId;
 const serve=readJson(join(meshDirectory,"serve.json")),meshAlive=Number.isSafeInteger(serve?.sshdPid)&&serve.sshdPid>0&&alive(serve.sshdPid,nowMs);
 const mesh=fresh(serve,nowMs,policy.meshFreshMs);
 const rows=projectActivityV1(readJournalTailV1(join(meshDirectory,"gate-starts.jsonl"),policy.tailBytes),readJournalTailV1(join(meshDirectory,"gate.jsonl"),policy.tailBytes),alive);
 const kept=filterActivityV1(rows,filter,id=>readTranscriptV1(meshDirectory,id),policy);
 return {version:1,observedAtMs:nowMs,origin:typeof origin==="string"&&PEER.test(origin)?origin:null,
  components:{replica:fresh(readJson(join(cache,"boot","beat.json")),nowMs,policy.replicaFreshMs),buildAgent:fresh(readJson(join(cache,"sidecars","build-agent.json")),nowMs,policy.buildAgentFreshMs),
   mesh:{state:mesh.state==="running"&&!meshAlive?"stopped":mesh.state,atMs:mesh.atMs,port:policy.meshPort}},
  active:rows.filter(row=>row.state==="running").length,total:kept.length,activity:kept.slice(0,Math.min(limit,policy.maximumLimit))};
}

/** 🪣️ What a watch connection gets at `nowMs`: `send` while its unsent `backlogBytes` are within `watchBacklogBytes`, `hold` (no snapshot, the backlog stays what it is) while it is above for less than `watchStalledMilliseconds`, `close` once it stayed above that long; `stalledSinceMs` (0 = not stalled) is the state to pass on the next call. Pure, schema `🧬️service.json#/$defs/bounds`; fixture `🧪️bounds.json`.
 * @see ./🧪️bounds.py */
export function decideWatchBacklogV1(policy,{backlogBytes,stalledSinceMs,nowMs}){
 if(backlogBytes<=policy.watchBacklogBytes)return {action:"send",stalledSinceMs:0};
 const since=stalledSinceMs>0?stalledSinceMs:nowMs;
 return {action:nowMs-since>=policy.watchStalledMilliseconds?"close":"hold",stalledSinceMs:since};
}

/** ♻️ Whether a service of `megabytes` resident memory keeps running or is recycled: above `residentBudgetMegabytes` it ends with `recycleExitCode` and its supervisor starts it fresh. Pure; fixture `🧪️bounds.json`.
 * @see ./🧪️bounds.py */
export function decideResidentV1(policy,megabytes){return megabytes>policy.residentBudgetMegabytes?"recycle":"keep";}

/** ✅️ The reason a request line is refused, `undefined` for a valid request (rules of `🧬️service.json#/$defs/request`). */
export function workerStatusRequestErrorV1(request){
 if(request===null||typeof request!=="object"||Array.isArray(request))return "not an object";
 const extra=Object.keys(request).find(key=>!["op","id","purpose","limit","filter","target","scope"].includes(key));
 if(extra!==undefined)return `unknown field ${extra}`;
 if(!OPERATIONS.includes(request.op))return "unknown op";
 if(request.op==="transcript"&&(typeof request.id!=="string"||!ID.test(request.id)||!["view","export"].includes(request.purpose)))return "transcript needs id and purpose";
 if(request.target!==undefined&&(typeof request.target!=="string"||!TARGET.test(request.target)))return "bad target";
 if((request.op==="clear-plan"||request.op==="clear")&&request.target===undefined)return "clear needs target";
 if(request.op==="account-reveal"&&!accountsCatalogV1.some(row=>row.id===request.target))return "account-reveal needs a tool target";
 if(request.scope!==undefined&&(typeof request.scope!=="string"||request.scope.length<1||request.scope.length>200||/(^|\/)\.\.(\/|$)/u.test(request.scope)))return "bad scope";
 if(request.limit!==undefined&&(!Number.isSafeInteger(request.limit)||request.limit<0||request.limit>workerStatusPolicyV1.maximumLimit))return "limit out of range";
 const filter=request.filter;
 if(filter===undefined)return undefined;
 if(filter===null||typeof filter!=="object"||Array.isArray(filter))return "filter not an object";
 for(const [key,value] of Object.entries(filter)){
  if((key==="peer"||key==="verb")&&(typeof value!=="string"||value.length>40))return `bad ${key}`;
  else if(key==="state"&&!STATES.includes(value))return "bad state";
  else if((key==="sinceMs"||key==="untilMs")&&(!Number.isSafeInteger(value)||value<0))return `bad ${key}`;
  else if(key==="text"&&(typeof value!=="string"||value.length<1||value.length>200))return "bad text";
  else if(!["peer","verb","state","sinceMs","untilMs","text"].includes(key))return `unknown filter ${key}`;
 }
 return undefined;
}

/** 🔐️ The first 16 hex digits of the sha-256 of this implementation, the topology reader and the tool accounts reader: the identity a status reports and a rollback compares, so a changed reader restarts the service. */
/** 🚦️ The environment the macOS and Linux service definitions carry so that the service is not queued in the host capacity admission (`🧬️service.json#/$defs/admission`). */
export const workerStatusAdmissionV1=Object.freeze({environment:Object.freeze({...service.$defs.admission.const.environment})});

/** ⏲️ The wait policy of the lifecycle (`🧬️service.json#/$defs/lifecycle`). */
export const workerStatusLifecycleV1=Object.freeze(service.$defs.lifecycle.const);

/** 🌱️ Whether `identity` is a service that answers, does not drain and started at or after `sinceMs`: the proof that a boot reached a fresh process, independent of which sealed snapshot the launcher serves it from. */
export const workerStatusFreshV1=(identity,sinceMs)=>identity!==undefined&&identity!==null&&!identity.draining&&(sinceMs===undefined||identity.startedAtMs>=sinceMs);

/** ⏳️ Asks `ports.identity` every poll interval of the lifecycle policy until a fresh service answers (`sinceMs`) or, with `gone`, until none answers; returns the last answer once the policy's wait is spent. */
export async function settleWorkerStatusV1(ports,{gone=false,sinceMs,answerMilliseconds=workerStatusLifecycleV1.answerMilliseconds}={}){
 const {pollMilliseconds}=workerStatusLifecycleV1;
 for(let waited=0;waited<answerMilliseconds;waited+=pollMilliseconds){
  const identity=await ports.identity();
  if(gone?identity===undefined:workerStatusFreshV1(identity,sinceMs))return identity;
  await ports.sleep(pollMilliseconds);
 }
 return await ports.identity();
}

/** 🔁️ Starts the service with `start(attempt)` (it answers the trouble it met, empty when none) and waits for a fresh answer; a silent service is started again after a doubling backoff up to the attempts of the lifecycle policy, so the first start of a loaded machine is retried and never given up on the first silence. Answers the fresh identity, or `undefined` with the last trouble. */
export async function bootWorkerStatusV1(ports,start,{sinceMs=Date.now()}={}){
 const {attempts,backoffMilliseconds,answerMilliseconds,retryAnswerMilliseconds}=workerStatusLifecycleV1;
 let trouble="";
 for(let attempt=0;attempt<attempts;attempt++){
  if(attempt>0)await ports.sleep(backoffMilliseconds*2**(attempt-1));
  trouble=await start(attempt);
  const identity=await settleWorkerStatusV1(ports,{sinceMs,answerMilliseconds:attempt===0?answerMilliseconds:retryAnswerMilliseconds});
  if(workerStatusFreshV1(identity,sinceMs))return {identity,trouble:""};
 }
 return {identity:undefined,trouble};
}

export function workerStatusImplementationV1(){
 const hash=createHash("sha256");
 for(const name of ["🟨️status.mjs","🟨️topology.mjs","🟨️accounts.mjs"])hash.update(readFileSync(join(dirname(fileURLToPath(import.meta.url)),name)));
 return hash.digest("hex").slice(0,16);
}

/** 📞️ Sends one request to the service at `socket` and collects its answer lines until it closes the connection, `stop` returns true for a line or `signal` aborts; rejects when nothing listens. */
export function workerStatusRequestV1(socket,request,{signal,timeoutMs=15000,stop=()=>true}={}){
 return new Promise((done,fail)=>{
  const lines=[],connection=createConnection(socket);
  let buffer="",settled=false;
  const finish=error=>{if(settled)return;settled=true;clearTimeout(timer);signal?.removeEventListener("abort",abort);connection.destroy();error===undefined?done(lines):fail(error);};
  const abort=()=>finish(Object.assign(Error("cancelled"),{code:"ABORT_ERR"}));
  const timer=setTimeout(()=>finish(Object.assign(Error("timeout"),{code:"ETIMEDOUT"})),timeoutMs);
  signal?.addEventListener("abort",abort,{once:true});
  connection.on("connect",()=>connection.write(`${JSON.stringify(request)}\n`));
  connection.on("data",chunk=>{
   buffer+=chunk.toString("utf8");
   for(let index=buffer.indexOf("\n");index>=0;index=buffer.indexOf("\n")){
    const line=buffer.slice(0,index);buffer=buffer.slice(index+1);
    try{const value=JSON.parse(line);lines.push(value);if(stop(value))return finish();}catch(error){return finish(error);}
   }
  });
  connection.on("error",finish);
  connection.on("close",()=>finish());
 });
}

/** 🍎️ Whether this process runs in the graphical login session of macOS, where a menu bar client can show (`launchctl managername` answers `Aqua`). */
export function graphicalSessionV1(platform=process.platform,environment=process.env){
 if(platform==="darwin")return spawnSync("launchctl",["managername"],{encoding:"utf8",timeout:2000}).stdout?.trim()==="Aqua";
 if(platform==="linux")return Boolean(environment.WAYLAND_DISPLAY||environment.DISPLAY);
 return true;
}

/** 🛎️ The worker status service: answers the requests of `🧬️service.json` on the owner-only `socket`, keeps the optional desktop `client` running (restart with back-off after a failure, closed after a user quit), audits every transcript read, and ends with 0 after a drain or `signal`, or at once when another instance already answers. Its memory is bounded (`🧬️service.json#/$defs/bounds`): a watch connection that does not read gets no further snapshot and is closed after `watchStalledMilliseconds`, journal changes are coalesced per connection, and above `residentBudgetMegabytes` of resident memory (`resident()`, checked every `residentCheckMilliseconds`) the service drains and ends with `recycleExitCode` so that its supervisor starts a fresh process. The socket and the mesh folder default to those of `environment`, the very paths the installer and its probe resolve from the same environment (a service whose environment names no socket binds `<service folder>/status.sock`), and the first line logged is the start (`status.starting`) so a silent service is told apart from one that never ran. Every request is cancelled when its client closes the connection. */
export async function serveWorkerStatusV1({environment=process.env,socket=workerStatusSocketV1(environment),worktree,meshDirectory=workerStatusMeshDirectoryV1(environment),client,signal,log=notice=>process.stdout.write(`${new Date().toISOString()} ${notice.en} / ${notice.de}\n`),graphical=graphicalSessionV1,policy=workerStatusPolicyV1,resident=()=>Math.floor(process.memoryUsage.rss()/1048576),label=workerStatusServiceV1[process.platform==="darwin"?"macos":process.platform==="win32"?"windows":"linux"]}){
 log(workerStatusNoticeV1("status.starting",{pid:process.pid,socket}));
 try{
  const [answer]=await workerStatusRequestV1(socket,{op:"identity"},{timeoutMs:policy.probeMs});
  if(answer?.ok===true){log(workerStatusNoticeV1("status.already-running",{pid:answer.value.pid}));return 0;}
 }catch{}
 const folder=dirname(socket),home=workerStatusDirectoryV1(environment),startedAtMs=Date.now(),implementation=workerStatusImplementationV1(),audit=join(home,"access.jsonl");
 mkdirSync(home,{recursive:true,mode:0o700});
 if(process.platform!=="win32"){chmodSync(home,0o700);if(!existsSync(folder))mkdirSync(folder,{recursive:true,mode:0o700});if(folder===home||existsSync(folder)&&folder.startsWith(`${home}/`))chmodSync(folder,0o700);}
 if(process.platform!=="win32")rmSync(socket,{force:true});
 const origin=()=>readJson(join(meshDirectory,"origin.json"))?.originId??null;
 const state={client:{state:client===undefined?"none":"starting",pid:null,restarts:0},draining:false};
 const pending=new Set(),watchers=new Set(),lifetime=new AbortController();
 let child,clientTimer,residentTimer,stopping=false,exitCode=0,finish;
 const ended=new Promise(done=>{finish=done;});
 const identity=()=>({version:1,label,pid:process.pid,startedAtMs,implementation,socket,origin:origin(),client:{...state.client},draining:state.draining});
 const status=request=>readWorkerStatusV1({worktree,meshDirectory,limit:request.limit??policy.limit,filter:request.filter??{},policy});
 const launch=()=>{
  if(stopping||client===undefined)return;
  if(!existsSync(client)){state.client={...state.client,state:"missing",pid:null};return;}
  if(!graphical()){state.client={...state.client,state:"headless",pid:null};return;}
  const started=Date.now();
  child=spawn(client,[],{stdio:"ignore",env:{...environment,SEMIO_WORKER_STATUS_SOCKET:socket}});
  state.client={...state.client,state:"running",pid:child.pid??null};
  child.on("error",()=>{});
  child.on("exit",code=>{
   child=undefined;
   if(stopping)return;
   if(code===0){state.client={...state.client,state:"quit",pid:null};log(workerStatusNoticeV1("status.client-quit"));return;}
   const delay=Date.now()-started>policy.stableMs?policy.backoffMs:Math.min(policy.backoffMaximumMs,policy.backoffMs*2**Math.min(state.client.restarts,6));
   state.client={state:"failed",pid:null,restarts:state.client.restarts+1};
   log(workerStatusNoticeV1("status.client-exited",{code:String(code),delay:String(delay)}));
   clientTimer=setTimeout(launch,delay);
  });
 };
 const shutdown=async(code=0)=>{
  if(stopping)return;
  stopping=true;state.draining=true;exitCode=code;clearInterval(residentTimer);
  server.close();
  const deadline=new Promise(done=>setTimeout(done,policy.drainMs).unref());
  await Promise.race([Promise.allSettled([...pending]),deadline]);
  lifetime.abort();
  for(const end of watchers)end();
  clearTimeout(clientTimer);
  if(child!==undefined){const exited=new Promise(done=>child.once("exit",done));child.kill("SIGTERM");await Promise.race([exited,new Promise(done=>setTimeout(done,5000).unref())]);child?.kill("SIGKILL");}
  if(process.platform!=="win32")rmSync(socket,{force:true});
  log(workerStatusNoticeV1("status.drained"));
  finish(exitCode);
 };
 const answer=async(request,write,cancel,link)=>{
  if(request.op==="identity")return write({ok:true,op:"identity",value:identity()});
  if(request.op==="drain"){state.draining=true;write({ok:true,op:"drain",value:identity()});return void setImmediate(()=>void shutdown());}
  if(request.op==="status")return write({ok:true,op:"status",value:status(request)});
  if(request.op==="transcript"){
   const record=readTranscriptV1(meshDirectory,request.id);
   try{appendFileSync(audit,`${JSON.stringify({atMs:Date.now(),op:"transcript",id:request.id,purpose:request.purpose,found:record!==null})}\n`,{mode:0o600});}catch{}
   return write(record===null?{ok:false,op:"transcript",error:workerStatusNoticeV1("status.transcript-missing",{id:request.id})}:{ok:true,op:"transcript",value:record});
  }
  if(request.op==="topology"){const value=await readTopologyV1(worktree);if(!cancel.aborted)write({ok:true,op:"topology",value});return;}
  if(request.op==="machines"){const storeRoot=readJson(join(worktree,".cache","f","machine.json"))?.storeRoot;const value=await readMachinesV1({storeRoot:typeof storeRoot==="string"?storeRoot:join(worktree,"missing-store"),observer:origin()});if(!cancel.aborted)write({ok:true,op:"machines",value});return;}
  if(request.op==="accounts"){const root=storeRoot(),salt=root===undefined?null:await readAccountsSaltV1({storeRoot:root}).catch(()=>null),value={accounts:await readAccountsV1({origin:origin()??"unknown",salt}),catalog:accountsCatalogV1};if(!cancel.aborted)write({ok:true,op:"accounts",value});return;}
  if(request.op==="account-reveal"){
   try{appendFileSync(audit,`${JSON.stringify({atMs:Date.now(),op:"account-reveal",target:request.target})}\n`,{mode:0o600});}catch{}
   const value=await revealAccountV1({id:request.target});if(!cancel.aborted)write({ok:true,op:"account-reveal",value});return;
  }
  if(request.op==="storage"){const value={storage:await readStorageV1({worktree,meshDirectory,signal:cancel}),targets:storageTargetsV1};if(!cancel.aborted)write({ok:true,op:"storage",value});return;}
  if(request.op==="clear-plan"||request.op==="clear"){
   if(!storageTargetsV1.some(target=>target.id===request.target))return write({ok:false,op:request.op,error:workerStatusNoticeV1("status.bad-request",{reason:`unknown target ${request.target}`})});
   const context={worktree,meshDirectory,signal:cancel,...request.scope===undefined?{}:{scope:request.scope}};
   if(request.op==="clear-plan")return write({ok:true,op:"clear-plan",value:await planClearV1(request.target,context)});
   try{appendFileSync(audit,`${JSON.stringify({atMs:Date.now(),op:"clear",target:request.target,scope:request.scope??null})}\n`,{mode:0o600});}catch{}
   const result=await clearV1(request.target,{...context,progress:message=>write({ok:true,op:"clear",value:{phase:"progress",message:String(message?.en??message)}})});
   if(!cancel.aborted)write({ok:true,op:"clear",value:{phase:"done",...result}});
   return;
  }
  let last="",timer,closer,settle,sentAtMs=0,stalledSinceMs=0;
  const send=force=>{
   if(cancel.aborted)return;
   const nowMs=Date.now(),backlog=link.backlog(),verdict=decideWatchBacklogV1(policy,{backlogBytes:backlog,stalledSinceMs,nowMs});
   stalledSinceMs=verdict.stalledSinceMs;
   if(verdict.action==="close")log(workerStatusNoticeV1("status.watch-stalled",{seconds:String(Math.round((nowMs-stalledSinceMs)/1000)),bytes:String(backlog)}));
   if(verdict.action==="close")link.close();
   if(verdict.action!=="send")return;
   const value=status(request),signature=JSON.stringify({...value,observedAtMs:0});
   if(force||signature!==last){last=signature;sentAtMs=nowMs;write({ok:true,op:"watch",value});}
  };
  const changed=()=>{
   if(settle!==undefined||cancel.aborted)return;
   settle=setTimeout(()=>{settle=undefined;send(false);},Math.max(0,sentAtMs+policy.watchMinimumIntervalMilliseconds-Date.now()));
  };
  const changes=(()=>{try{return watch(meshDirectory,(_,name)=>{if(typeof name==="string"&&name.startsWith("gate"))changed();});}catch{return undefined;}})();
  await new Promise(done=>{closer=done;watchers.add(done);cancel.addEventListener("abort",done,{once:true});send(true);timer=setInterval(()=>send(true),policy.watchMs);});
  clearInterval(timer);clearTimeout(settle);changes?.close();watchers.delete(closer);
 };
 const server=createServer(connection=>{
  const cancel=new AbortController(),stopOnDrain=()=>cancel.abort();
  lifetime.signal.addEventListener("abort",stopOnDrain,{once:true});
  connection.on("close",()=>lifetime.signal.removeEventListener("abort",stopOnDrain));
  let buffer="",handled=false;
  const write=value=>{if(!connection.destroyed)connection.write(`${JSON.stringify(value)}\n`);};
  connection.on("close",()=>cancel.abort());
  connection.on("error",()=>cancel.abort());
  connection.on("data",chunk=>{
   if(handled)return;
   buffer+=chunk.toString("utf8");
   const index=buffer.indexOf("\n");
   if(index<0){if(buffer.length>65536){handled=true;write({ok:false,op:null,error:workerStatusNoticeV1("status.bad-request",{reason:"line too long"})});connection.end();}return;}
   handled=true;
   let request;
   try{request=JSON.parse(buffer.slice(0,index));}catch{write({ok:false,op:null,error:workerStatusNoticeV1("status.bad-request",{reason:"not JSON"})});return void connection.end();}
   const reason=workerStatusRequestErrorV1(request);
   if(reason!==undefined){write({ok:false,op:typeof request?.op==="string"?request.op:null,error:workerStatusNoticeV1("status.bad-request",{reason})});return void connection.end();}
   if(state.draining&&request.op!=="identity"){write({ok:false,op:request.op,error:workerStatusNoticeV1("status.draining")});return void connection.end();}
   const job=answer(request,write,cancel.signal,{backlog:()=>connection.writableLength,close:()=>connection.destroy()}).catch(error=>write({ok:false,op:request.op,error:workerStatusNoticeV1("status.failed",{error:String(error?.message??error).slice(0,200)})})).finally(()=>{pending.delete(job);connection.end();});
   if(request.op!=="watch")pending.add(job);
  });
 });
 await new Promise((done,fail)=>{server.once("error",fail);server.listen(socket,()=>{server.off("error",fail);done();});});
 if(process.platform!=="win32")chmodSync(socket,0o600);
 log(workerStatusNoticeV1("status.listening",{socket}));
 signal?.addEventListener("abort",()=>void shutdown(),{once:true});
 if(signal?.aborted)void shutdown();
 const storeRoot=()=>{const root=readJson(join(worktree,".cache","f","machine.json"))?.storeRoot;return typeof root==="string"?root:undefined;};
 void startAccountsPublisherV1({target:()=>({storeRoot:storeRoot(),origin:origin()??undefined}),signal:lifetime.signal,failed:error=>log(workerStatusNoticeV1("status.accounts-failed",{error:redactAccountsV1(error?.message??error).slice(0,200)}))});
 void startIdentityPublisherV1({target:()=>({storeRoot:storeRoot(),origin:origin()??undefined}),signal:lifetime.signal,failed:error=>log(workerStatusNoticeV1("status.identity-failed",{error:String(error?.message??error).slice(0,200)}))});
 launch();
 residentTimer=setInterval(()=>{
  const megabytes=resident();
  if(decideResidentV1(policy,megabytes)==="keep")return;
  log(workerStatusNoticeV1("status.recycling",{megabytes:String(megabytes),budget:String(policy.residentBudgetMegabytes)}));
  void shutdown(policy.recycleExitCode);
 },policy.residentCheckMilliseconds);
 residentTimer.unref();
 return ended;
}

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const [command,worktree]=process.argv.slice(2);
 if(command!=="snapshot"||worktree===undefined){process.exitCode=2;}
 else process.stdout.write(`${JSON.stringify(readWorkerStatusV1({worktree:resolve(worktree),meshDirectory:workerStatusMeshDirectoryV1()}))}\n`,()=>process.exit(0));
}
