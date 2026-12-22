import {closeSync,fstatSync,lstatSync,mkdirSync,opendirSync,openSync,readSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {placementRegistrationsV1,resolveWorkerNameV1,retainedPlacementV1} from "../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🟦️.ts";
import {readyWorkerLivenessV1} from "../../🌐️remote-execution/🛰️sidecar/🚦️ready/💔️silence/🟦️.ts";
import type {fleetSchedulerRosterV1} from "../../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts";
import {cutCodePoints} from "../../../../🚧️blockers/✂️text/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};
import readinessSchema from "../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import rolesSchema from "../../🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🧬️schema/🔣️.json" with {type:"json"};
import {READY_SERVING_POLICY_V1,readyServingOfV1,type ReadyServingVerdictV1} from "../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts";

const policy=schema.policy,messages=schema.messages;
const readiness=readinessSchema.definitions.Policy.const;
const workerLimits=readinessSchema.definitions.WorkerReadPolicy.const,roles=rolesSchema.definitions.Policy.const;
const maximumRecordBytes=1024*1024;
const timestamp=(value:unknown):number|null=>typeof value==="number"&&Number.isSafeInteger(value)&&value>0?value:null;

/** 🔬️ The cause a timed stage run carries (`StageCause` of the readiness schema) and when that run ended. */
export type FleetRunCauseV1=Readonly<{endedMs:number|null;cause:Readonly<{kind:string;firstError:string|null;exitCode:number|null;signal:string|null;stoppedBy:string|null;summary:string;en:string;de:string}>}>;
/** 🔘️ The readiness role as the role-state record of the build agent decided it: `started`, `off` with its switch, or `failed`, and when. */
export type FleetReadyRoleV1=Readonly<{state:"started"|"failed";switch:null;atMs:number}|{state:"off";switch:string;atMs:number}>;
/** 🩺️ What the store says about one worker: the retirement record, the readiness role of its build agent ({@link fleetReadyRoleV1}), the readiness record (as the sidecar writes it), the memory guard, the fresh serve verdict it publishes (`🍽️serving`), the cause of the newest timed run of each stage that did not pass ({@link fleetLastCausesV1}) and whether the machine has a fleet registration. */
export type FleetBlockerEvidenceV1=Readonly<{origin:string;nowMs:number;readyRole?:FleetReadyRoleV1|null;serving?:ReadyServingVerdictV1|null;lastCauses?:Readonly<Record<string,FleetRunCauseV1>>;expectedGeneration?:string|null;heartbeatUpdatedMs?:number|null;syncHeld?:boolean;retired:Readonly<{retired:boolean;probationUntilMs:number|null}>|null;credential:boolean;memory:Readonly<{hold:boolean;level:string;availableMegabytes:number}>|null;ready:Readonly<{updatedMs:number|null;ready:boolean;stage:string|null;stageIndex:number;stageCount:number;refusal:string|null;reasonCode:string|null;fault:string|null;lastFault:string|null;lastCode:string|null;consentBlocked:boolean;generation?:string|null;fallback?:Readonly<{reason:string;digest:string}>|null;degraded?:Readonly<{stage:string;withheld:readonly string[];fault:string|null}>|null}>|null}>;
type SchedulerState="registered"|"missing"|"ambiguous"|"invalid"|"invalid-platform"|"unavailable";
type Observation=Readonly<{atMs:number;recordUpdatedMs:number|null;heartbeatUpdatedMs:number|null;freshness:"absent"|"unknown"|"future"|"stale"|"fresh";scheduler?:Readonly<{atMs:number;state:SchedulerState;kept?:true}>}>;
export type FleetBlockerKindV1="retired"|"probation"|"credential"|"roles-off"|"no-record"|"unverified-record"|"refusal"|"disk"|"memory"|"stage"|"not-serving"|"degraded"|"sealed-fallback"|"binary-behind"|"ready"|`scheduler-${Exclude<SchedulerState,"registered">}`;
/** 🧬️ What a worker says about the `repo` binary it runs against the generation of the group server: `current`, `behind` (it has not adopted the fresh binary), `unreported` (its readiness role predates the report) or `unknown` (the server reports none). */
export type FleetBinaryStateV1="current"|"behind"|"unreported"|"unknown";
export type FleetBlockerV1=Readonly<{origin:string;kind:FleetBlockerKindV1;en:string;de:string;observation:Observation;binary:Readonly<{state:FleetBinaryStateV1;generation:string|null;expected:string|null}>;lastCause?:FleetRunCauseV1&Readonly<{stage:string}>;serving?:ReadyServingVerdictV1}>;
export type FleetBlockerErrorV1=keyof typeof schema.errors;

/** 🗣️ The diagnostic for a command that could not observe the selected workers. */
export function fleetBlockerErrorTextV1(error:FleetBlockerErrorV1,language:"en"|"de",worker?:string):string{
 return schema.errors[error][language].replace("{worker}",()=>worker??"");
}

const text=(value:unknown):string|null=>typeof value==="string"?value:null;

/** 🔬️ The cause of the newest timed run of each stage in a `ready-timings.json` document (`runs`, newest last): a stage whose newest run carries a cause object with `kind`, `summary`, `en` and `de` texts keeps it (an exit code that is no safe integer and a text field that is no string read as `null`); a stage whose newest run passed, or whose cause is malformed, has none. A pure function.
 * @see ./🧪️cases.json `lastCauses` @see ./🐍️.py @see ../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json `Timings` */
export function fleetLastCausesV1(timings:unknown):Readonly<Record<string,FleetRunCauseV1>>{
 const runs=typeof timings==="object"&&timings!==null&&Array.isArray((timings as {runs?:unknown}).runs)?(timings as {runs:unknown[]}).runs:[],newest=new Map<string,Record<string,unknown>>();
 for(const run of runs)if(typeof run==="object"&&run!==null&&typeof (run as {stage?:unknown}).stage==="string")newest.set((run as {stage:string}).stage,run as Record<string,unknown>);
 return Object.fromEntries([...newest].flatMap(([stage,run])=>{
  const cause=run.cause as Record<string,unknown>|null|undefined;
  if(typeof cause!=="object"||cause===null||[cause.kind,cause.summary,cause.en,cause.de].some(value=>typeof value!=="string"))return[];
  return[[stage,{endedMs:timestamp(run.endedMs),cause:{kind:cause.kind as string,firstError:text(cause.firstError),exitCode:Number.isSafeInteger(cause.exitCode)?cause.exitCode as number:null,signal:text(cause.signal),stoppedBy:text(cause.stoppedBy),summary:cause.summary as string,en:cause.en as string,de:cause.de as string}}]];
 }));
}

/** 🎭️ The readiness role of a role-state record of the build agent (`roles.json` of the origin folder, `RoleState` of its schema): `null` unless the record is version 1 and decided the role with a time, and an `off` role names a known switch. A pure function.
 * @see ../../🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🧬️schema/🔣️.json */
export function fleetReadyRoleV1(record:unknown):FleetReadyRoleV1|null{
 const value=record as {version?:unknown;roles?:{ready?:{state?:unknown;switch?:unknown;atMs?:unknown}}}|null,role=value!==null&&typeof value==="object"&&value.version===1?value.roles?.ready:undefined,atMs=timestamp(role?.atMs);
 if(role===undefined||role===null||typeof role!=="object"||atMs===null)return null;
 if(role.state==="off")return typeof role.switch==="string"&&(rolesSchema.definitions.Switch.enum as readonly string[]).includes(role.switch)?{state:"off",switch:role.switch,atMs}:null;
 return role.state==="started"||role.state==="failed"?{state:role.state,switch:null,atMs}:null;
}

const rolesOff=(evidence:FleetBlockerEvidenceV1):string|null=>{
 const role=evidence.readyRole,updated=timestamp(evidence.ready?.updatedMs);
 return role?.state==="off"&&(updated===null||updated<role.atMs)?role.switch:null;
};

const cut=(text:string):string=>text.length<=policy.maximumDetailCharacters?text:text.slice(0,policy.maximumDetailCharacters);

function observe(evidence:FleetBlockerEvidenceV1):Observation{
 const atMs=evidence.nowMs,recordUpdatedMs=timestamp(evidence.ready?.updatedMs);
 let freshness:Observation["freshness"]="fresh";
 if(evidence.ready===null)freshness="absent";
 else if(recordUpdatedMs===null)freshness="unknown";
 else if(recordUpdatedMs>atMs)freshness="future";
 else if(atMs-recordUpdatedMs>=readiness.offlineMilliseconds)freshness="stale";
 return{atMs,recordUpdatedMs,heartbeatUpdatedMs:timestamp(evidence.heartbeatUpdatedMs),freshness};
}

const generationOf=(value:unknown):string|null=>typeof value==="string"&&/^[0-9a-f]{64}$/u.test(value)?value:null;

function binary(evidence:FleetBlockerEvidenceV1):FleetBlockerV1["binary"]{
 const generation=generationOf(evidence.ready?.generation),expected=generationOf(evidence.expectedGeneration);
 return{state:expected===null?"unknown":generation===null?"unreported":generation===expected?"current":"behind",generation,expected};
}

const staleCause=(observation:Observation,syncHeld:boolean):"sync-held"|"loop-stopped"|"machine-silent"=>syncHeld?"sync-held":observation.heartbeatUpdatedMs!==null&&observation.atMs-observation.heartbeatUpdatedMs<readiness.offlineMilliseconds?"loop-stopped":"machine-silent";
const minutesBetween=(from:number|null,to:number):string=>from===null?"":String(Math.max(0,Math.floor((to-from)/60000)));

function decide(evidence:FleetBlockerEvidenceV1,observation:Observation,validatedSetup:boolean):Readonly<{kind:FleetBlockerKindV1;detail:string}>{
 const {retired,ready,memory}=evidence;
 if(retired?.retired===true)return{kind:"retired",detail:""};
 if(retired?.probationUntilMs!=null&&retired.probationUntilMs>evidence.nowMs)return{kind:"probation",detail:""};
 if(!evidence.credential)return{kind:"credential",detail:"@detail-registration"};
 const off=rolesOff(evidence);
 if(off!==null)return{kind:"roles-off",detail:off};
 if(ready===null)return{kind:"no-record",detail:""};
 if(observation.freshness!=="fresh")return{kind:"unverified-record",detail:`@detail-record-${observation.freshness==="stale"?staleCause(observation,evidence.syncHeld===true):observation.freshness}`};
 if(ready.consentBlocked)return{kind:"credential",detail:"@detail-consent"};
 if(ready.refusal!==null&&ready.refusal!==""&&!((policy.retryRefusalCodes as readonly string[]).includes(ready.refusal)&&(ready.fault??ready.lastFault??"")!==""))return{kind:"refusal",detail:cut(ready.refusal)};
 if(ready.fallback!=null)return{kind:"sealed-fallback",detail:cut(ready.fallback.reason)};
 if(ready.ready){
  if(evidence.serving!=null&&!evidence.serving.serves)return{kind:"not-serving",detail:"@detail-serving"};
  if(ready.degraded!=null)return{kind:"degraded",detail:cut(ready.degraded.fault??"")};
  if(validatedSetup&&binary(evidence).state==="behind")return{kind:"binary-behind",detail:""};
  return validatedSetup?{kind:"ready",detail:evidence.serving?.reason==="previous"?"@detail-serving":""}:{kind:"unverified-record",detail:"@detail-record-invalid"};
 }
 const text=ready.fault??ready.lastFault??"";
 if(new RegExp(policy.diskPattern,"iu").test(text))return{kind:"disk",detail:cut(text)};
 if((memory?.hold===true&&policy.memoryLevels.includes(memory.level))||(ready.lastCode!==null&&policy.memoryCodes.includes(ready.lastCode))||(ready.reasonCode!==null&&policy.memoryCodes.includes(ready.reasonCode)))return{kind:"memory",detail:cut(text)||(memory===null?"":`${memory.level}, ${memory.availableMegabytes} MB free`)};
 return{kind:"stage",detail:cut(text)};
}

type SchedulerRoster=Awaited<ReturnType<typeof fleetSchedulerRosterV1>>;
type ScheduledWorker=Readonly<{origin:string;properties:readonly Readonly<{name:string;value:string}>[];draining:boolean}>;

function schedulerWorkers(roster:SchedulerRoster):readonly ScheduledWorker[]|"invalid"|"unavailable"{
 if(roster.state!=="observed")return roster.state;
 const object=(value:unknown):Record<string,unknown>=>typeof value==="object"&&value!==null?value as Record<string,unknown>:{};
 const workers=object(roster.body).workers;
 if(!Array.isArray(workers))return "invalid";
 const rows=workers.map(object);
 if(rows.some(row=>typeof row.origin!=="string"||row.origin===""||!Number.isFinite(row.concurrency)||!Number.isFinite(row.running)))return "invalid";
 return rows.map(row=>({origin:row.origin as string,properties:(Array.isArray(row.properties)?row.properties:[]).map(object)
  .flatMap(item=>typeof item.name==="string"&&typeof item.value==="string"?[{name:item.name,value:item.value}]:[]),draining:row.draining===true}));
}

/** 🧷️ The registrations the last answering scheduler read showed, kept on this machine so one read lost to the load of the coordinator does not turn every worker into a blocker. */
export type FleetSchedulerKeptV1=Readonly<{atMs:number;registered:readonly string[]}>;
/** 💓️ What the worker's own sidecar record says about its agent role: running, since when, and when the record was written. */
export type FleetAgentLifeV1=Readonly<{running:boolean;startedMs:number|null;recordMs:number|null}>;
/** 🧷️ Where the kept registrations live and how a worker's own agent is read. */
export type FleetSchedulerFallbackV1=Readonly<{read():FleetSchedulerKeptV1|undefined;write(row:FleetSchedulerKeptV1):void;agent(origin:string):FleetAgentLifeV1|undefined}>;

/** 🧷️ Whether a registration seen earlier still stands when the roster cannot be read: it was seen within `keptLeaseMilliseconds`, and the worker's own agent role runs, has not restarted since (a restart registers anew and would be unseen) and its sidecar record is younger than `agentRecordMaximumAgeMilliseconds`. A pure function.
 * @see ./🧪️cases.json `schedulerKept` @see ./🐍️kept.py */
export function fleetSchedulerKeptV1(input:Readonly<{kept:FleetSchedulerKeptV1|undefined;origin:string;nowMs:number;agent:FleetAgentLifeV1|undefined}>):boolean{
 const {kept,agent}=input,rule=policy.scheduler;
 if(kept===undefined||agent===undefined||!kept.registered.includes(input.origin))return false;
 const age=input.nowMs-kept.atMs;
 if(age<0||age>rule.keptLeaseMilliseconds)return false;
 if(!agent.running||agent.startedMs===null||agent.startedMs>kept.atMs)return false;
 return agent.recordMs!==null&&input.nowMs-agent.recordMs>=0&&input.nowMs-agent.recordMs<=rule.agentRecordMaximumAgeMilliseconds;
}

/** ⏱️ The deadline of attempt `attempt` (from 0) of the roster read: the base stretched by the load per core of the asking host (at least 1) and by the attempt, never above the maximum. A pure function.
 * @see ./🧪️cases.json `schedulerDeadlines` */
export const fleetSchedulerDeadlineV1=(loadPerCore:number,attempt:number):number=>Math.min(policy.scheduler.deadlineMaximumMilliseconds,Math.ceil(policy.scheduler.deadlineBaseMilliseconds*Math.max(1,Number.isFinite(loadPerCore)?loadPerCore:1)*(attempt+1)));

/** 📋️ Checks a single bounded scheduler observation for all workers with affirmative setup. An answered read is kept; an unanswered one falls back to the kept registration of a worker whose own agent vouches for it ({@link fleetSchedulerKeptV1}). */
export async function observeFleetSchedulerV1(workers:readonly FleetBlockerV1[],read:()=>Promise<SchedulerRoster>,now:()=>number=Date.now,fallback?:FleetSchedulerFallbackV1):Promise<readonly FleetBlockerV1[]>{
 if(!workers.some(worker=>worker.kind==="ready"))return workers;
 const roster=schedulerWorkers(await read()),atMs=now(),registered:string[]=[],kept=typeof roster==="string"&&fallback!==undefined?fallback.read():undefined;
 const rows=workers.map((worker):FleetBlockerV1=>{
  if(worker.kind!=="ready")return worker;
  let state:SchedulerState,at=atMs,stale=false;
  if(typeof roster==="string"){
   state=roster;
   if(roster==="unavailable"&&fallback!==undefined&&fleetSchedulerKeptV1({kept,origin:worker.origin,nowMs:atMs,agent:fallback.agent(worker.origin)})){state="registered";at=kept!.atMs;stale=true;}
  }else{
   const result=retainedPlacementV1({kind:"platform",observation:placementRegistrationsV1(worker.origin,roster)});
   state="platform" in result?"registered":"fault" in result&&result.fault==="worker-registration-missing"?"missing":
    "fault" in result&&result.fault==="worker-registration-ambiguous"?"ambiguous":"invalid-platform";
   if(state==="registered")registered.push(worker.origin);
  }
  const key=state==="registered"&&worker.serving?.reason==="previous"?"scheduler-registered-previous":`scheduler-${state}` as const,kind=state==="registered"?"ready":`scheduler-${state}` as const;
  const say=(language:"en"|"de"):string=>messages[language][key].replace("{origin}",()=>worker.origin).replace("{detail}",()=>worker.serving?.[language]??"");
  return {...worker,kind,en:say("en"),de:say("de"),
   observation:{...worker.observation,scheduler:{atMs:at,state,...stale?{kept:true as const}:{}}}};
 });
 if(typeof roster!=="string"&&fallback!==undefined)try{const looked=new Set(workers.filter(worker=>worker.kind==="ready").map(worker=>worker.origin));fallback.write({atMs,registered:[...new Set([...(fallback.read()?.registered??[]).filter(origin=>!looked.has(origin)),...registered])]});}catch{}
 return rows;
}

/** 💾️ The kept registrations in `.cache/f` of the worktree and the agent role of a worker as its sidecar record in the store tells it (`sidecars.json`: the role `build-agent`, `startedMs`, and the `wallMs` the record was written). */
export function createFleetSchedulerFallbackV1(input:Readonly<{root:string;storeRoot:string}>):FleetSchedulerFallbackV1{
 const file=join(input.root,".cache","f",policy.scheduler.keptName);
 return{
  read:()=>{const row=read(file,65536);return row!==null&&Number.isSafeInteger(row.atMs)&&Array.isArray(row.registered)&&row.registered.every((name:unknown)=>typeof name==="string")?{atMs:row.atMs as number,registered:row.registered as string[]}:undefined;},
  write:row=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(row));renameSync(temporary,file);},
  agent:origin=>{
   const record=read(join(input.storeRoot,"v1","origins",origin,"sidecars.json"),workerLimits.maximumStatusBytes);
   if(record===null||record.originId!==origin||!Array.isArray(record.roles))return undefined;
   const role=record.roles.find((row:Record<string,unknown>)=>row?.name==="build-agent") as Record<string,unknown>|undefined;
   return role===undefined?undefined:{running:role.state==="running",startedMs:timestamp(role.startedMs),recordMs:timestamp(record.wallMs)};
  },
 };
}

/** 🚦️ Reports a blocker or an observation failure with the readiness exit convention. */
export function fleetBlockerExitV1(workers:readonly FleetBlockerV1[]):0|1|2{
 return workers.some(row=>row.kind==="scheduler-unavailable"||row.kind==="scheduler-invalid")?2:workers.some(row=>row.kind!=="ready")?1:0;
}

/** 🩺️ The first blocker of one worker, in English and German: retired, probation, credential, a readiness role switched off by its switch in the service environment (unless a readiness record was written after that decision), no record, refusal, disk, memory, stage, a ready worker that does not serve until promoted, degraded, else ready (serving its previous implementation, when it says so); a disk, memory, stage or degraded blocker ends with the last cause of its stage (`policy.cause`); a pure function.
 * @see ./🧪️cases.json @see ./🐍️.py */
export function fleetBlockerV1(evidence:FleetBlockerEvidenceV1,validatedSetup:boolean=true):FleetBlockerV1{
 const observation=observe(evidence),{kind,detail}=decide(evidence,observation,validatedSetup),ready=evidence.ready,row=binary(evidence);
 const causeStage=policy.cause.kinds.includes(kind)?kind==="degraded"?ready?.degraded?.stage??null:ready?.stage??null:null,found=causeStage!==null&&evidence.lastCauses!==undefined&&Object.hasOwn(evidence.lastCauses,causeStage)?evidence.lastCauses[causeStage]:undefined,last=found===undefined?undefined:{stage:causeStage!,...found};
 const ages={age:minutesBetween(observation.recordUpdatedMs,observation.atMs),beat:minutesBetween(observation.heartbeatUpdatedMs,observation.atMs),silent:minutesBetween(Math.max(observation.recordUpdatedMs??0,observation.heartbeatUpdatedMs??0)||null,observation.atMs)} as Readonly<Record<string,string>>;
 const say=(language:"en"|"de"):string=>{
  const table=messages[language] as Readonly<Record<string,string>>,key=(kind==="stage"||kind==="degraded")&&detail===""?`${kind}-plain`:kind==="ready"&&detail!==""?"ready-previous":kind==="stage"&&(ready?.fault??"")===""?"stage-previous":kind;
  const fields:Record<string,string>={origin:evidence.origin,detail:detail.startsWith("@")?table[detail.slice(1)]!.replace(/\{(\w+)\}/gu,(_all,name:string)=>name==="serving"?evidence.serving?.[language]??"":ages[name]??""):detail,minutes:String(kind==="probation"?Math.ceil((evidence.retired!.probationUntilMs!-evidence.nowMs)/60000):0),stage:cut(kind==="degraded"?ready!.degraded!.stage:ready?.stage??""),withheld:cut(kind==="degraded"?ready!.degraded!.withheld.join(", "):""),generation:(row.generation??"").slice(0,12),expected:(row.expected??"").slice(0,12),index:kind==="stage"?String(ready?.stageIndex??0):"",count:String(ready?.stageCount??"")};
  const sentence=table[key]!.replace(/\{(\w+)\}/gu,(_all,name:string)=>fields[name]??"");
  return last===undefined?sentence:table["last-cause"]!.replace(/\{(\w+)\}/gu,(_all,name:string)=>({text:sentence.replace(/\.$/u,""),stage:last.stage,cause:cutCodePoints(last.cause[language],policy.cause.maximumCharacters)} as Record<string,string>)[name]??"");
 };
 return{origin:evidence.origin,kind,en:say("en"),de:say("de"),observation,binary:row,...last===undefined?{}:{lastCause:last},...evidence.serving==null?{}:{serving:evidence.serving}};
}

function read(path:string,maximum=maximumRecordBytes):Record<string,any>|null{
 try{
  if(!statSync(path).isFile())return null;
  const file=openSync(path,"r");
  try{
   const stat=fstatSync(file);
   if(!stat.isFile()||stat.size>maximum)return null;
   const bytes=Buffer.allocUnsafe(stat.size+1);
   let length=0;
   while(length<bytes.length){
    const count=readSync(file,bytes,length,bytes.length-length,null);
    if(count===0)break;
    length+=count;
   }
   if(length>stat.size)return null;
   const value:unknown=JSON.parse(bytes.toString("utf8",0,length));
   return value!==null&&typeof value==="object"&&!Array.isArray(value)?value as Record<string,any>:null;
  }finally{closeSync(file);}
 }catch{return null;}
}

function heartbeat(directory:string):number|null{
 let latest=0;
 for(const name of readiness.heartbeatNames){
  try{latest=Math.max(latest,Math.floor(statSync(join(directory,name)).mtimeMs));}catch{}
 }
 return timestamp(latest);
}

type FleetBlockerQueryV1=Readonly<{storeRoot:string;nowMs?:number;worker?:string}>;

/** 🚧️ A roster that could not be observed as a whole. */
export class FleetObservationError extends Error{
 readonly code:Extract<FleetBlockerErrorV1,"observation-limit"|"store-unavailable">;
 constructor(code:Extract<FleetBlockerErrorV1,"observation-limit"|"store-unavailable">){super(code);this.code=code;}
}

const isWorker=(name:string)=>/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u.test(name)&&!name.endsWith(readiness.serverSuffix);

function workerNames(directory:string,requested:string|undefined):string[]{
 if(requested!==undefined&&isWorker(requested)){
  try{if(lstatSync(join(directory,requested),{throwIfNoEntry:false})?.isDirectory())return[requested];}
  catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw new FleetObservationError("store-unavailable");}
 }
 const names:string[]=[];
 let entries=0;
 let roster;
 try{roster=opendirSync(directory);}catch(error){
  if((error as NodeJS.ErrnoException).code==="ENOENT")return[];
  throw new FleetObservationError("store-unavailable");
 }
 try{
  for(let entry=roster.readSync();entry!==null;entry=roster.readSync()){
   if(++entries>workerLimits.maximumEntries)throw new FleetObservationError("observation-limit");
   if(!entry.isDirectory()||!isWorker(entry.name))continue;
   if(names.length>=workerLimits.maximumOrigins)throw new FleetObservationError("observation-limit");
   names.push(entry.name);
  }
 }catch(error){
  if(error instanceof FleetObservationError)throw error;
  throw new FleetObservationError("store-unavailable");
 }finally{roster.closeSync();}
 return names.sort();
}

/** 🧬️ The `repo` generation the group server reports in its own readiness record (the newest record of an origin with the server suffix that names one): what the workers are compared with, `null` when no server reports one. */
function serverGeneration(directory:string):string|null{
 let newest:{updated:number;generation:string}|undefined;
 try{
  for(const name of opendirSyncNames(directory)){
   if(!name.endsWith(readiness.serverSuffix))continue;
   const record=read(join(directory,name,readiness.statusName),workerLimits.maximumStatusBytes),generation=generationOf(record?.generation),updated=timestamp(record?.updatedMs)??0;
   if(generation!==null&&(newest===undefined||updated>newest.updated))newest={updated,generation};
  }
 }catch{}
 return newest?.generation??null;
}

function opendirSyncNames(directory:string):string[]{
 const names:string[]=[],roster=opendirSync(directory);
 try{for(let entry=roster.readSync();entry!==null&&names.length<workerLimits.maximumEntries;entry=roster.readSync())if(entry.isDirectory())names.push(entry.name);}finally{roster.closeSync();}
 return names.sort();
}

/** 📖️ Reads each selected worker's first blocker with both translations, sorted by origin. A unique short name selects one worker. */
export function readFleetBlockersV1(input:FleetBlockerQueryV1):readonly FleetBlockerV1[]{
 const directory=join(input.storeRoot,"v1","origins");
 const known=workerNames(directory,input.worker);
 const named=input.worker===undefined?undefined:resolveWorkerNameV1(input.worker,known);
 if(input.worker!==undefined&&named===null)return[];
 const expected=serverGeneration(directory);
 return known.filter(origin=>named===undefined||origin===named).map(origin=>{
  const folder=join(directory,origin),retired=read(join(folder,"retired.json")),ready=read(join(folder,readiness.statusName),workerLimits.maximumStatusBytes),memory=read(join(folder,"memory.json"));
  const heartbeatUpdatedMs=heartbeat(folder),credential=read(join(folder,"fleet-auth.json"))!==null,nowMs=input.nowMs??Date.now(),serving=readyServingOfV1(read(join(folder,READY_SERVING_POLICY_V1.name),READY_SERVING_POLICY_V1.maximumBytes),origin,nowMs),lastCauses=fleetLastCausesV1(read(join(folder,readiness.timingsName),workerLimits.maximumTimingsBytes));
  const validatedSetup=ready!==null&&ready.version===1&&ready.origin===origin&&ready.state==="ready"
   &&readinessSchema.definitions.Status.properties.platform.enum.some(platform=>platform===ready.platform)
   &&readyWorkerLivenessV1({status:ready,heartbeatMs:heartbeatUpdatedMs,nowMs}).liveness==="ready";
  const readyRole=fleetReadyRoleV1(read(join(folder,roles.storeName),roles.maximumBytes)),held=read(join(input.storeRoot,"v1","fleet","heal","loop",`${origin}.json`),4096),syncHeld=held!==null&&held.version===1&&held.peer===origin&&held.state==="sync-held"&&Number.isSafeInteger(held.atMs)&&nowMs-held.atMs>=0&&nowMs-held.atMs<readiness.offlineMilliseconds;
  return fleetBlockerV1({origin,nowMs,heartbeatUpdatedMs,credential,serving,readyRole,lastCauses,...syncHeld?{syncHeld}:{},expectedGeneration:expected,
   retired:retired===null?null:{retired:retired.retired===true,probationUntilMs:Number.isFinite(retired.probation?.untilMs)?retired.probation.untilMs:null},
   memory:memory===null?null:{hold:memory.hold===true,level:String(memory.level??""),availableMegabytes:Number(memory.host?.availableMegabytes??0)},
   ready:ready===null?null:{updatedMs:timestamp(ready.updatedMs),ready:ready.ready===true,stage:typeof ready.stage==="string"?ready.stage:null,stageIndex:Number(ready.stageIndex??0),stageCount:Number(ready.stageCount??0),refusal:typeof ready.refusal?.code==="string"?ready.refusal.code:null,reasonCode:ready.reason?.code??null,fault:ready.fault??null,lastFault:ready.lastFailure?.fault??null,lastCode:ready.lastFailure?.code??null,consentBlocked:ready.consentBlocked!==null&&ready.consentBlocked!==undefined&&ready.consentBlocked!==false,generation:generationOf(ready.generation),fallback:typeof ready.fallback?.reason==='string'?{reason:ready.fallback.reason,digest:String(ready.fallback.digest??'')}:null,degraded:typeof ready.degraded?.stage==="string"?{stage:ready.degraded.stage,withheld:Array.isArray(ready.degraded.capabilitiesWithheld)?ready.degraded.capabilitiesWithheld.filter((name:unknown)=>typeof name==="string"):[],fault:typeof ready.degraded.fault==="string"?ready.degraded.fault:null}:null}},validatedSetup);
 });
}

/** 🪧️ Projects the store's blockers to the requested language for text readers. */
export function fleetWhyNotReadyV1(input:FleetBlockerQueryV1&Readonly<{language:"en"|"de"}>):readonly Readonly<{origin:string;kind:FleetBlockerKindV1;text:string}>[]{
 return readFleetBlockersV1(input).map(row=>({origin:row.origin,kind:row.kind,text:row[input.language]}));
}
