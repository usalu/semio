import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import readiness from "../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import {readyPromotedOfV1} from "../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/📅️promoted/🟦️.ts";
import type {PromotionFailureRecordV1} from "../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts";
import waiters from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⏳️published-waiters/🔣️.json" with {type:"json"};
import type {PublishedWaitersV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⏳️published-waiters/🟦️.ts";
import {AWAKE_POLICY_V1,type AwakeRecordV1,type AwakeStateV1} from "../../🌐️remote-execution/🛰️sidecar/☕️awake/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 🖥️ The host sample of one origin and the one coordinator view over all workers: this file is the pure part (sample assembly, power model, free or busy decision, totals, text); the platform probes live in `📟️probe`, the publisher in `🛰️sidecar`, the command in `⌨️command`.
 * @see ./🧬️schema/🔣️.json the closed schema of record, report, policy, watt model and the EN+DE texts, ./🧪️tests/🐍️.py the independent oracle */
export type HostsLanguageV1="en"|"de";
export type HostPlatformV1="darwin"|"linux"|"win32";
export type HostPowerV1=Readonly<{watts:number|null;kind:"measured"|"estimated"|"unavailable";basis:"ioreg-telemetry"|"battery"|"rapl"|"hwmon"|"energy-meter"|"model"|"none";model?:string}>;
export type HostThermalStateV1="nominal"|"fair"|"serious"|"critical"|"unknown";
export type HostThermalV1=Readonly<{state:HostThermalStateV1;celsius:number|null;speedLimitPercent?:number|null;source:"pmset"|"thermal-zone"|"hwmon"|"typeperf"|"none"}>;
export type HostRecordV1=Readonly<{version:1;origin:string;host:string;platform:HostPlatformV1;atMs:number;intervalMilliseconds:number;model:Readonly<{id:string|null;chip:string|null}>;cpu:Readonly<{cores:number;physicalCores:number|null;load:readonly [number,number,number]|null;busyPercent:number|null;gpuBusyPercent:number|null}>;memory:Readonly<{totalMegabytes:number;availableMegabytes:number;pressure:"normal"|"warn"|"critical";swapUsedMegabytes:number|null;swapOutMegabytesPerSecond:number|null;compressedMegabytes:number|null}>;disk:Readonly<{totalBytes:number;freeBytes:number}>|null;power:HostPowerV1;thermal:HostThermalV1}>;
export type HostExecutionV1=Readonly<{state:"idle"|"busy"|"refusing"|"absent";running:number;concurrency:number|null;queued:number;headroom:boolean}>;
export type HostReasonV1="cpu"|"load"|"memory"|"pressure"|"thermal"|"disk"|"remote-execution"|"headroom";
export type HostStateV1="free"|"busy"|"stale"|"offline"|"unknown";
export type HostWorkerV1=Readonly<{origin:string;platform:HostPlatformV1|null;state:HostStateV1;reasons:readonly HostReasonV1[];source:"host"|"fallback"|"none";ageSeconds:number|null;model:string|null;cores:number|null;cpuBusyPercent:number|null;load:number|null;memory:Readonly<{totalMegabytes:number|null;availableMegabytes:number|null;pressure:"normal"|"warn"|"critical"|null}>;swapUsedMegabytes:number|null;diskFreeBytes:number|null;power:HostPowerV1;thermal:HostThermalStateV1;execution:HostExecutionV1|null;awake:HostAwakeV1|null;screenLocked:boolean|null}>;
/** ☕️ Whether a live worker is held awake: the state its agent published, `unreported` without a fresh record. */
export type HostAwakeV1=AwakeStateV1|"unreported";
export type HostsTotalsV1=Readonly<{workers:Readonly<Record<"total"|HostStateV1,number>>;cores:Readonly<{total:number;used:number;free:number;reporting:number}>;memory:Readonly<{totalMegabytes:number;availableMegabytes:number;usedMegabytes:number}>;power:Readonly<{measuredWatts:number;estimatedWatts:number;totalWatts:number;unavailable:number;outletWatts:number|null}>;execution:Readonly<{workers:number;running:number;concurrency:number;queued:number}>}>;
export type HostsSourceV1=Readonly<{id:"store"|"scheduler"|"power";ok:boolean;error?:string}>;
export type HostsReportV1=Readonly<{version:1;atMs:number;workers:readonly HostWorkerV1[];totals:HostsTotalsV1;sources:readonly HostsSourceV1[];findings?:readonly HostsFindingV1[]}>;
/** 📣️ What `origins/<origin>/attest.json` says about publishing: the fields of the fleet attestation the findings judge. */
export type HostsAttestV1=Readonly<{wallMs:number;sync:boolean;publishGround?:string}>;
/** 🤷️ Why tools are old, when the records of the worker say it: its promotion was refused, its renewal waits for memory, or `idle`: no renewal waits and none was refused. Absent when no reason is recorded. */
export type HostsWhyV1=Readonly<{kind:"refused";refusal:string}|{kind:"waiting";since:string}|{kind:"idle"}>;
/** 🔇️ An origin whose edits are not published, a hub that attests sync off, a worker that has run old repo tools for long, or a live worker that is not held awake or shows the lock screen. */
export type HostsFindingV1=Readonly<{id:"receive-only"|"hub-sync-off"|"old-tools"|"not-awake"|"screen-locked";severity:"alert"|"warn";origin:string;ground?:"unsealed"|"basis"|"register";awake?:Exclude<HostAwakeV1,"held">;promotedAt?:string;why?:HostsWhyV1;ageSeconds:number}>;
/** 🧺️ What the view reads: per origin the host record, the warden memory mirror (`memory.json`) and the scheduler machine and worker rows; any may be absent. */
export type HostsMirrorV1=Readonly<{atMs:number;totalMegabytes:number;availableMegabytes:number;swapUsedMegabytes:number|null;pressure:"normal"|"warn"|"critical"}>;
export type HostsSchedulerMachineV1=Readonly<{platform:string;cores:number;load:number|null;pressure:"normal"|"warn"|"critical";availableMegabytes:number|null;queued:number;headroom:boolean;state:"absent"|"idle"|"busy"|"refusing"}>;
export type HostsSchedulerWorkerV1=Readonly<{concurrency:number;running:number;headroom:boolean;draining:boolean}>;
export type HostsFactsV1=Readonly<{atMs:number;origins:readonly string[];records:Readonly<Record<string,HostRecordV1|null>>;mirrors:Readonly<Record<string,HostsMirrorV1|null>>;machines:Readonly<Record<string,HostsSchedulerMachineV1|null>>;workers:Readonly<Record<string,readonly HostsSchedulerWorkerV1[]>>;outletWatts:number|null;sources:readonly HostsSourceV1[];attests?:Readonly<Record<string,HostsAttestV1|null>>;awakes?:Readonly<Record<string,AwakeRecordV1|null>>;promoted?:Readonly<Record<string,unknown>>;refusals?:Readonly<Record<string,unknown>>;waiting?:Readonly<Record<string,unknown>>}>;

const definitions=schema.definitions,policy=definitions.Policy.const,models=definitions.PowerModels.const,messages=definitions.Messages.const as Readonly<Record<string,Readonly<Record<HostsLanguageV1,string>>>>;
export const HOSTS_POLICY_V1=policy;
const round=(value:number,digits:number):number=>Math.round(value*10**digits)/10**digits;

/** 🗣️ A text of the hosts schema in one language with `{name}` placeholders filled. */
export function hostsTextV1(language:HostsLanguageV1,key:string,values:Readonly<Record<string,string|number>>={}):string{
 const row=messages[key];if(row===undefined)throw Error("unknown hosts text "+key);
 return row[language].replace(/\{([A-Za-z]+)\}/gu,(_,name:string)=>String(values[name]??""));
}

/** 🔋️ The watts of an Apple Silicon or Intel Mac, or of a generic x86 machine, from its CPU and GPU use: idle + cpu x busy + gpu x busy, never more than the three added; the model is the longest chip name that starts the brand string. Always an estimate. */
export function hostPowerEstimateV1(platform:HostPlatformV1,chip:string|null,cpuBusyPercent:number|null,gpuBusyPercent:number|null):HostPowerV1{
 if(cpuBusyPercent===null)return {watts:null,kind:"unavailable",basis:"none"};
 const row=platform==="darwin"?models.chips.find(entry=>chip?.startsWith(entry.chip)===true)??models.default:platform==="linux"?models.generic.linux:models.generic.win32;
 const clamp=(value:number|null):number=>Math.min(100,Math.max(0,value??0))/100;
 return {watts:round(row.idleWatts+row.cpuWatts*clamp(cpuBusyPercent)+row.gpuWatts*clamp(gpuBusyPercent),1),kind:"estimated",basis:"model",model:row.id};
}

/** 🌡️ The thermal state from a temperature in Celsius or a CPU speed limit in percent (the worse of both); unknown when neither is known. */
export function hostThermalStateV1(celsius:number|null,speedLimitPercent:number|null):HostThermalStateV1{
 const limit=policy.thermal;let level=-1;
 if(celsius!==null)level=Math.max(level,celsius>=limit.celsius.critical?3:celsius>=limit.celsius.serious?2:celsius>=limit.celsius.fair?1:0);
 if(speedLimitPercent!==null)level=Math.max(level,speedLimitPercent<limit.speedLimitPercent.critical?3:speedLimitPercent<limit.speedLimitPercent.serious?2:speedLimitPercent<limit.speedLimitPercent.fair?1:0);
 return level<0?"unknown":(["nominal","fair","serious","critical"] as const)[level]!;
}

/** 🧭️ Whether the arguments of `fleet status` ask for the hosts section (`--section=hosts` or `--section hosts`). */
export const hostsRequestedV1=(args:readonly string[]):boolean=>args[0]==="status"&&args.some((argument,at)=>argument==="--section=hosts"||(argument==="--section"&&args[at+1]==="hosts"));

/** 🧪️ Validates a host record against its closed schema; the problems, none when it is valid. */
export const validateHostRecordV1=(value:unknown):readonly string[]=>validateJsonSchemaSubset(definitions.Record as never,value,schema as never);

/** 🧪️ Validates a hosts report against its closed schema; the problems, none when it is valid. */
export const validateHostsReportV1=(value:unknown):readonly string[]=>validateJsonSchemaSubset(definitions.Report as never,value,schema as never);

/** 🛰️ One worker row: the freshest facts of the origin (the host record, else the scheduler row and the memory mirror), the decision free or busy with its reasons, and the join with the remote execution worker. */
export function hostWorkerV1(origin:string,facts:HostsFactsV1):HostWorkerV1{
 const record=facts.records[origin]??null,mirror=facts.mirrors[origin]??null,machine=facts.machines[origin]??null,rows=(facts.workers[origin]??[]),free=policy.free,fresh=policy.freshness;
 const execution:HostExecutionV1|null=machine===null&&rows.length===0?null:{state:machine?.state??(rows.some(row=>row.running>0)?"busy":"idle"),running:rows.reduce((sum,row)=>sum+row.running,0),concurrency:rows.length===0?null:rows.reduce((sum,row)=>sum+row.concurrency,0),queued:machine?.queued??0,headroom:rows.length>0?rows.some(row=>row.headroom&&!row.draining):machine?.headroom??false};
 const at=record?.atMs??mirror?.atMs??null,ageSeconds=at===null?null:Math.max(0,Math.floor((facts.atMs-at)/1000));
 const cores=record?.cpu.cores??machine?.cores??null,load=record?.cpu.load?.[0]??machine?.load??null,busy=record?.cpu.busyPercent??null;
 const memory=record!==null?{totalMegabytes:record.memory.totalMegabytes,availableMegabytes:record.memory.availableMegabytes,pressure:record.memory.pressure}:{totalMegabytes:mirror?.totalMegabytes??null,availableMegabytes:mirror?.availableMegabytes??machine?.availableMegabytes??null,pressure:mirror?.pressure??machine?.pressure??null};
 const thermal=record?.thermal.state??"unknown",diskFreeBytes=record?.disk?.freeBytes??null,reasons:HostReasonV1[]=[];
 if(busy!==null&&busy>=free.cpuBusyBelowPercent)reasons.push("cpu");
 if(load!==null&&cores!==null&&load/cores>=free.loadPerCoreBelow)reasons.push("load");
 if(memory.availableMegabytes!==null&&memory.availableMegabytes<free.availableMegabytesAtLeast)reasons.push("memory");
 if(memory.pressure!==null&&!(free.pressures as readonly string[]).includes(memory.pressure))reasons.push("pressure");
 if(!(free.thermals as readonly string[]).includes(thermal))reasons.push("thermal");
 if(diskFreeBytes!==null&&diskFreeBytes<free.diskFreeBytesAtLeast)reasons.push("disk");
 if(execution!==null&&execution.concurrency!==null&&execution.running>=execution.concurrency)reasons.push("remote-execution");
 if(execution!==null&&execution.concurrency!==null&&!execution.headroom&&!reasons.includes("remote-execution"))reasons.push("headroom");
 const state:HostStateV1=ageSeconds===null?"unknown":ageSeconds>fresh.offlineSeconds?"offline":ageSeconds>fresh.liveSeconds?"stale":reasons.length===0?"free":"busy";
 const platform=record?.platform??(machine===null?null:machine.platform.startsWith("darwin")?"darwin":machine.platform.startsWith("linux")?"linux":machine.platform.startsWith("win")?"win32":null);
 const live=state==="free"||state==="busy",told=facts.awakes?.[origin]??null,fact=told!==null&&facts.atMs-told.atMs<=AWAKE_POLICY_V1.staleSeconds*1000?told:null;
 return {origin,platform,state,reasons:live?reasons:[],source:record!==null?"host":at!==null?"fallback":"none",ageSeconds,model:record?.model.chip??record?.model.id??null,cores,cpuBusyPercent:busy,load:load===null?null:round(load,2),memory,swapUsedMegabytes:record?.memory.swapUsedMegabytes??mirror?.swapUsedMegabytes??null,diskFreeBytes,power:record?.power??{watts:null,kind:"unavailable",basis:"none"},thermal,execution,awake:!live||facts.awakes===undefined?null:fact?.state??"unreported",screenLocked:live?fact?.screenLocked??null:null};
}

/** 🔇️ The receive-only findings of the attestations no older than `freshness.liveSeconds`: a publish ground other than `ok` (alert for the hub, the origin with the group server suffix, else warn) and a hub that attests sync off; alerts first, then by origin. An older attestation says nothing about now and an absent ground is unknown.
 * @see ./🧪️tests/🧫️receive-only.json @see ./🧪️tests/🔇️receive-only.py */
export function receiveOnlyFindingsV1(attests:Readonly<Record<string,HostsAttestV1|null>>,atMs:number):readonly HostsFindingV1[]{
 const grounds=definitions.Finding.properties.ground.enum,findings:HostsFindingV1[]=[];
 for(const [origin,attest] of Object.entries(attests)){
  if(attest===null)continue;
  const ageSeconds=Math.max(0,Math.floor((atMs-attest.wallMs)/1000)),hub=origin.endsWith(readiness.definitions.Policy.const.serverSuffix),ground=grounds.find(name=>name===attest.publishGround) as HostsFindingV1["ground"];
  if(ageSeconds>policy.freshness.liveSeconds)continue;
  if(ground!==undefined)findings.push({id:"receive-only",severity:hub?"alert":"warn",origin,ground,ageSeconds});
  if(hub&&!attest.sync)findings.push({id:"hub-sync-off",severity:"alert",origin,ageSeconds});
 }
 const key=(row:HostsFindingV1):string=>`${row.severity} ${row.origin} ${row.id}`;
 return findings.sort((left,right)=>key(left)<key(right)?-1:1);
}

const minuteV1=(atMs:number):string=>new Date(atMs).toISOString().slice(0,16)+"Z";

/** 🙊️ Untrusted record text as one printable line: no terminal sequences or control and format characters (the zero width joiner of emoji stays), at most `oldTools.refusal.maximumCharacters` code points. */
function shownLineV1(text:string):string{
 const points=[...text.replace(/\u001b\[[0-9;?]*[ -/]*[@-~]/gu,"").replace(/(?:(?!\u200d)[\p{Cc}\p{Cf}\p{Cs}\p{Z}])+/gu," ").trim()],maximum=policy.oldTools.refusal.maximumCharacters;
 return points.length>maximum?points.slice(0,maximum-1).join("")+"…":points.join("");
}

/** 🚫️ What the failure record of a worker says about the renewal pending since `notBeforeMs`: the sentence of its refusal (else its last line that is no wrapper), and whether it is certain that none was refused (no record, or an older one). A broken record says neither. */
function refusalV1(value:unknown,origin:string,notBeforeMs:number):Readonly<{refusal?:string;none:boolean}>{
 if(value===undefined||value===null)return {none:true};
 if(validateJsonSchemaSubset(readiness.definitions.PromotionFailure as never,value,readiness as never).length>0||(value as PromotionFailureRecordV1).origin!==origin)return {none:false};
 const record=value as PromotionFailureRecordV1;
 if(record.updatedMs<notBeforeMs)return {none:true};
 const sentence=new RegExp(policy.oldTools.refusal.sentence,"u"),skipped=new RegExp(policy.oldTools.refusal.skipped,"u"),lines=record.lines.map(shownLineV1).filter(line=>line!=="");
 return {refusal:lines.findLast(line=>sentence.test(line))??lines.findLast(line=>!skipped.test(line)),none:false};
}

/** ⏳️ What a fresh waiting record says about the renewal: since when its longest listed request waits, and whether it is certain that none waits (every waiter is listed and none could be a renewal). A stale or broken record says neither. */
function renewalWaitV1(value:unknown,origin:string,atMs:number):Readonly<{sinceMs?:number;none:boolean}>{
 if(validateJsonSchemaSubset(waiters.Record as never,value).length>0)return {none:false};
 const record=value as PublishedWaitersV1,priorities=policy.oldTools.waiting;
 if(record.origin!==origin||atMs-record.atMs>policy.freshness.liveSeconds*1000)return {none:false};
 const seconds=record.longest.filter(row=>row.priority===priorities.priority).map(row=>row.waitingSeconds),sinceMs=seconds.length===0?0:record.atMs-Math.max(...seconds)*1000;
 return {...sinceMs>0?{sinceMs}:{},none:seconds.length===0&&record.count<=record.longest.length&&record.longest.every(row=>row.priority!==priorities.unattendedPriority)};
}

/** 🤷️ The reason of one worker whose tools are old: a refusal wins over waiting; `idle` needs both records to rule out their reason. */
function oldToolsWhyV1(refused:ReturnType<typeof refusalV1>,wait:ReturnType<typeof renewalWaitV1>):HostsWhyV1|undefined{
 if(refused.refusal!==undefined)return {kind:"refused",refusal:refused.refusal};
 if(wait.sinceMs!==undefined)return {kind:"waiting",since:minuteV1(wait.sinceMs)};
 return refused.none&&wait.none?{kind:"idle"}:undefined;
}

/** 📅️ The workers whose fresh `promoted.json` says they have been behind the live tree for more than `oldTools.behindMinutesAbove` (alert for the hub, else warn), with the minute their tools are from and why, as far as their failure and waiting records say it; alerts first, then by origin. A stale or broken record says nothing.
 * @see ./🧪️tests/🧫️old-tools.json @see ./🧪️tests/📅️old-tools.py */
export function oldToolsFindingsV1(promoted:Readonly<Record<string,unknown>>,atMs:number,refusals:Readonly<Record<string,unknown>>={},waiting:Readonly<Record<string,unknown>>={}):readonly HostsFindingV1[]{
 const findings:HostsFindingV1[]=[];
 for(const [origin,value] of Object.entries(promoted)){
  const record=readyPromotedOfV1(value,origin,atMs);
  if(record===null||record.behindSinceMs===null||atMs-record.behindSinceMs<=policy.oldTools.behindMinutesAbove*60000)continue;
  const why=oldToolsWhyV1(refusalV1(refusals[origin],origin,Math.max(record.behindSinceMs,record.promotedAtMs)),renewalWaitV1(waiting[origin],origin,atMs));
  findings.push({id:"old-tools",severity:origin.endsWith(readiness.definitions.Policy.const.serverSuffix)?"alert":"warn",origin,promotedAt:minuteV1(record.promotedAtMs),...why===undefined?{}:{why},ageSeconds:Math.floor((atMs-record.behindSinceMs)/1000)});
 }
 const key=(row:HostsFindingV1):string=>`${row.severity} ${row.origin}`;
 return findings.sort((left,right)=>key(left)<key(right)?-1:1);
}

/** ☕️ The findings of the live workers that are not held awake or show the lock screen, alert for the hub, else warn.
 * @see ./🧪️tests/🧫️awake.json @see ./🧪️tests/☕️awake.py */
export function awakeFindingsV1(workers:readonly HostWorkerV1[]):readonly HostsFindingV1[]{
 return workers.flatMap(row=>{
  const about={severity:row.origin.endsWith(readiness.definitions.Policy.const.serverSuffix)?"alert":"warn",origin:row.origin,ageSeconds:row.ageSeconds??0} as const;
  return [...row.awake===null||row.awake==="held"?[]:[{id:"not-awake",...about,awake:row.awake} as const],...row.screenLocked===true?[{id:"screen-locked",...about} as const]:[]];
 });
}

/** 📣️ The findings of a report as one line each in one language; old tools get one more sentence saying why. */
export const hostsFindingLinesV1=(language:HostsLanguageV1,report:HostsReportV1):readonly string[]=>(report.findings??[]).map(row=>{
 const line=`${hostsTextV1(language,"severity."+row.severity)}: ${hostsTextV1(language,"finding."+row.id,{origin:row.origin,ground:row.ground??"",awake:row.awake===undefined?"":hostsTextV1(language,"awake."+row.awake),promotedAt:row.promotedAt??"",minutes:Math.floor(row.ageSeconds/60),age:row.ageSeconds})}`;
 return row.id==="old-tools"?line+" "+hostsTextV1(language,"finding.old-tools."+(row.why?.kind??"unrecorded"),row.why):line;
});

/** 🧮️ The report: one row per origin in the natural order of the origin ids and the totals of the live workers (free or busy); stale and offline rows count only in the worker counts. */
export function hostsReportV1(facts:HostsFactsV1):HostsReportV1{
 const key=(origin:string):[string,number]=>{const match=/^(.*?)(\d*)$/u.exec(origin)!;return [match[1]!,match[2]===""?-1:Number(match[2])];};
 const ordered=[...new Set(facts.origins)].sort((left,right)=>{const a=key(left),b=key(right);return a[0]<b[0]?-1:a[0]>b[0]?1:a[1]-b[1];});
 const workers=ordered.map(origin=>hostWorkerV1(origin,facts)),live=workers.filter(row=>row.state==="free"||row.state==="busy");
 const count=(state:HostStateV1):number=>workers.filter(row=>row.state===state).length;
 const usedOf=(row:HostWorkerV1):number=>row.cores===null?0:row.cpuBusyPercent!==null?row.cores*row.cpuBusyPercent/100:Math.min(row.cores,row.load??0);
 const cores=live.reduce((sum,row)=>sum+(row.cores??0),0),used=live.reduce((sum,row)=>sum+usedOf(row),0);
 const total=live.reduce((sum,row)=>sum+(row.memory.totalMegabytes??0),0),available=live.reduce((sum,row)=>sum+(row.memory.availableMegabytes??0),0);
 const watts=(kind:"measured"|"estimated"):number=>round(live.filter(row=>row.power.kind===kind).reduce((sum,row)=>sum+(row.power.watts??0),0),1);
 const executing=workers.filter(row=>row.execution!==null&&row.execution.concurrency!==null);
 const findings=[...receiveOnlyFindingsV1(facts.attests??{},facts.atMs),...oldToolsFindingsV1(facts.promoted??{},facts.atMs,facts.refusals,facts.waiting),...awakeFindingsV1(workers)].sort((left,right)=>left.severity===right.severity?0:left.severity==="alert"?-1:1);
 return {version:1,atMs:facts.atMs,workers,...findings.length===0?{}:{findings},totals:{
  workers:{total:workers.length,free:count("free"),busy:count("busy"),stale:count("stale"),offline:count("offline"),unknown:count("unknown")},
  cores:{total:cores,used:round(used,1),free:round(cores-used,1),reporting:live.length},
  memory:{totalMegabytes:total,availableMegabytes:available,usedMegabytes:Math.max(0,total-available)},
  power:{measuredWatts:watts("measured"),estimatedWatts:watts("estimated"),totalWatts:round(watts("measured")+watts("estimated"),1),unavailable:live.filter(row=>row.power.kind==="unavailable").length,outletWatts:facts.outletWatts},
  execution:{workers:executing.length,running:executing.reduce((sum,row)=>sum+row.execution!.running,0),concurrency:executing.reduce((sum,row)=>sum+row.execution!.concurrency!,0),queued:executing.reduce((sum,row)=>sum+row.execution!.queued,0)},
 },sources:facts.sources};
}

const gigabytes=(megabytes:number|null):string=>megabytes===null?"-":(megabytes/1024).toFixed(1);

/** 🖨️ The report as a text table in one language: the title with the counts, one line per worker (state, age, cores, CPU, load, memory, swap, disk, power with measured (m) or estimated (e), thermal state, remote execution running over slots, the reasons it is not free), the totals and the legend. */
export function hostsTextLinesV1(language:HostsLanguageV1,report:HostsReportV1):readonly string[]{
 const say=(key:string,values:Readonly<Record<string,string|number>>={})=>hostsTextV1(language,key,values),width=policy.table,counts=report.totals.workers;
 const time=new Date(report.atMs).toISOString().slice(11,19);
 const lines=[say("title",{time,workers:counts.total,free:counts.free,busy:counts.busy,stale:counts.stale,offline:counts.offline,unknown:counts.unknown}),...hostsFindingLinesV1(language,report)];
 const row=(cells:readonly [string,string,string,string,string,string,string,string,string,string,string,string,string,string]):string=>[cells[0].padEnd(width.origin),cells[1].padEnd(width.state),cells[2].padStart(width.age),cells[3].padStart(width.cores),cells[4].padStart(width.cpu),cells[5].padStart(width.load),cells[6].padStart(width.memory),cells[7].padStart(width.swap),cells[8].padStart(width.disk),cells[9].padStart(width.power),cells[10].padStart(width.thermal),cells[11].padStart(width.execution),cells[12].padStart(width.awake),cells[13]].join(" ").trimEnd();
 lines.push(row(["origin","state","age","cores","cpu","load","memory","swap","disk","power","thermal","execution","awake","reasons"].map(name=>say("column."+name)) as unknown as Parameters<typeof row>[0]));
 for(const worker of report.workers){
  const execution=worker.execution===null?"-":`${worker.execution.running}/${worker.execution.concurrency??"-"}`,power=worker.power.watts===null?say("power.unavailable"):`${worker.power.watts.toFixed(1)}(${worker.power.kind==="measured"?"m":"e"})`;
  lines.push(row([worker.origin+(worker.source==="fallback"?"*":""),say("state."+worker.state),worker.ageSeconds===null?"-":String(worker.ageSeconds),worker.cores===null?"-":String(worker.cores),worker.cpuBusyPercent===null?"-":worker.cpuBusyPercent.toFixed(0),worker.load===null?"-":worker.load.toFixed(1),worker.memory.availableMegabytes===null?"-":`${gigabytes(worker.memory.availableMegabytes)}/${gigabytes(worker.memory.totalMegabytes)}`,worker.swapUsedMegabytes===null?"-":gigabytes(worker.swapUsedMegabytes),worker.diskFreeBytes===null?"-":(worker.diskFreeBytes/2**30).toFixed(0),power,worker.thermal,execution,worker.awake===null?"-":say(worker.awake==="held"?"awake.yes":"awake.no"),worker.reasons.map(reason=>say("reason."+reason)).join(",")]));
 }
 const totals=report.totals,outlets=totals.power.outletWatts===null?say("totals.noOutlets"):say("totals.outlets",{watts:totals.power.outletWatts.toFixed(1)});
 lines.push(say("totals.cores",{used:totals.cores.used.toFixed(1),total:totals.cores.total,free:totals.cores.free.toFixed(1),reporting:totals.cores.reporting}));
 lines.push(say("totals.memory",{available:gigabytes(totals.memory.availableMegabytes),total:gigabytes(totals.memory.totalMegabytes),used:gigabytes(totals.memory.usedMegabytes)}));
 lines.push(say("totals.power",{total:totals.power.totalWatts.toFixed(1),measured:totals.power.measuredWatts.toFixed(1),estimated:totals.power.estimatedWatts.toFixed(1),unavailable:totals.power.unavailable,outlets}));
 lines.push(say("totals.execution",{running:totals.execution.running,concurrency:totals.execution.concurrency,workers:totals.execution.workers,queued:totals.execution.queued}));
 lines.push(say("legend",{live:policy.freshness.liveSeconds,offline:policy.freshness.offlineSeconds}));
 if(report.workers.some(worker=>worker.source==="fallback"))lines.push(say("source.fallback"));
 for(const source of report.sources)if(!source.ok)lines.push(say("source.failed",{id:source.id,error:source.error??"?"}));
 return lines;
}
