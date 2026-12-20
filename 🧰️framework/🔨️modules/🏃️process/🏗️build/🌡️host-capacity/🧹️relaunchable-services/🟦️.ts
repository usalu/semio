import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readGuardTableV1,sendGuardedSignalV1,type GuardResultV1,type GuardRequestV1,type GuardRowV1} from "../../../🪓️termination/🚦️guard/🟦️.ts";

/** 🧹️ The declared relaunchable per-user services, their thresholds and timings.
 * @see ./🧬️schema/🔣️.json */
export const RELAUNCHABLE_SERVICE_POLICY_V1=schema.definitions.Policy.const;
export type RelaunchableServicePolicyV1=typeof RELAUNCHABLE_SERVICE_POLICY_V1;
const T=schema.definitions.Texts.const;

/** 🪪️ One process as the decision reads it: owner and creation time from the signal guard table, command and footprint from the warden table. */
export type RelaunchableRowV1=Readonly<{pid:number;uid:number;start:number;command:string;megabytes:number}>;
/** 📸️ What one decision reads: the guard level, the physical memory, the user of the warden, the clock, the processes and the end of each service last time. */
export type RelaunchableInputV1=Readonly<{platform:string;level:"calm"|"guard"|"danger";totalMegabytes:number;selfUid:number;nowMs:number;rows:readonly RelaunchableRowV1[];last?:ReadonlyMap<string,number>}>;
export type RelaunchableVictimV1=Readonly<{name:string;pid:number;start:number;megabytes:number;thresholdMegabytes:number}>;
export type RelaunchableRecentV1=Readonly<{name:string;pid:number;megabytes:number;atMs:number;outcome:"SIGTERM"|"SIGKILL"|"observed"|"refused";text:Readonly<{en:string;de:string}>}>;

/** 📏️ The footprint at which a service is ended: the larger of its absolute minimum and its share of the physical memory. */
export const relaunchableThresholdV1=(entry:Pick<RelaunchableServicePolicyV1["services"][number],"thresholdMinimumMegabytes"|"thresholdBasisPoints">,totalMegabytes:number):number=>Math.max(entry.thresholdMinimumMegabytes,Math.floor(totalMegabytes*entry.thresholdBasisPoints/10000));

const listed=(policy:RelaunchableServicePolicyV1,command:string)=>policy.services.find(entry=>"executable" in entry?command===entry.executable||command.startsWith(entry.executable+" "):new RegExp(entry.commandPattern,"u").test(command));

/** 🔎️ The listed services at or above their threshold, without any owner check: the cheap pre-filter that decides whether the process table of the guard is read at all. */
export function exceedingRelaunchableServicesV1(policy:RelaunchableServicePolicyV1,platform:string,totalMegabytes:number,rows:readonly Pick<RelaunchableRowV1,"pid"|"command"|"megabytes">[]):readonly Pick<RelaunchableRowV1,"pid">[]{
 if(!(policy.platforms as readonly string[]).includes(platform))return Object.freeze([]);
 return Object.freeze(rows.filter(row=>{const entry=listed(policy,row.command);return entry!==undefined&&row.megabytes>=relaunchableThresholdV1(entry,totalMegabytes);}));
}

/** 🧮️ Decides which relaunchable services are ended now: pure, no clock, no I/O, the same answer in every language.
 * @see ./🧪️tests/🔣️.json */
export function decideRelaunchableServicesV1(policy:RelaunchableServicePolicyV1,input:RelaunchableInputV1):readonly RelaunchableVictimV1[]{
 if(!(policy.platforms as readonly string[]).includes(input.platform))return Object.freeze([]);
 const found:RelaunchableVictimV1[]=[];
 for(const row of input.rows){
  const entry=listed(policy,row.command);
  if(entry===undefined||row.uid!==input.selfUid||!(row.start>0)||row.pid<2)continue;
  const base=relaunchableThresholdV1(entry,input.totalMegabytes),calm="calmThresholdMegabytes" in entry?entry.calmThresholdMegabytes:undefined;
  const threshold=(policy.levels as readonly string[]).includes(input.level)?base:calm===undefined?Infinity:Math.max(base,calm);
  if(row.megabytes<threshold||input.nowMs-(input.last?.get(entry.name)??-Infinity)<policy.minimumIntervalMilliseconds)continue;
  found.push({name:entry.name,pid:row.pid,start:row.start,megabytes:row.megabytes,thresholdMegabytes:threshold});
 }
 return Object.freeze(found.sort((left,right)=>right.megabytes-left.megabytes||left.pid-right.pid).slice(0,policy.maximumPerTick));
}

/** 💬️ One notice line in one language. */
export function formatRelaunchableServiceV1(language:"en"|"de",key:keyof typeof T,values:Readonly<Record<string,string|number>>):string{
 return T[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
}

/** 🔌️ How the watch reaches the machine: the process table of the signal guard, the user of the warden and the guarded send. */
export type RelaunchableServicePortV1=Readonly<{table:()=>readonly GuardRowV1[]|undefined;uid:()=>number;send:(request:GuardRequestV1,reason:string)=>GuardResult}>;
type GuardResult=GuardResultV1;

/** 🏁️ The port of the running machine: only on the platforms of the policy, elsewhere `null`; every signal goes through the signal guard. */
export function relaunchableServicePortV1(platform:NodeJS.Platform=process.platform,policy:RelaunchableServicePolicyV1=RELAUNCHABLE_SERVICE_POLICY_V1):RelaunchableServicePortV1|null{
 if(!(policy.platforms as readonly string[]).includes(platform)||policy.services.length===0)return null;
 return Object.freeze({table:readGuardTableV1,uid:()=>process.getuid?.()??-1,send:(request,reason)=>sendGuardedSignalV1(request,reason)});
}

/** 🩺️ One watch over the relaunchable services, kept by the warden across ticks: a tick reads the guard table only when a listed process is above its threshold or an earlier SIGTERM awaits its grace, ends the victims of [[decideRelaunchableServicesV1]] with SIGTERM through the signal guard (class `relaunchable-service`, creation time pinned), sends SIGKILL after the grace to exactly the same process, writes every outcome in English and German and keeps the last ones for the warden state. `act` is false in observe mode: the watch then only reports once per process.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../🪓️termination/🚦️guard/🧬️schema/🔣️.json */
export function createRelaunchableServiceWatchV1(port:RelaunchableServicePortV1,write:(line:string)=>void,act:()=>boolean=()=>true,platform:string=process.platform,policy:RelaunchableServicePolicyV1=RELAUNCHABLE_SERVICE_POLICY_V1):Readonly<{tick:(input:Readonly<{level:"calm"|"guard"|"danger";totalMegabytes:number;nowMs:number;rows:readonly Readonly<{pid:number;command:string;memoryKilobytes:number}>[]}>)=>boolean;recent:()=>readonly RelaunchableRecentV1[]}>{
 const last=new Map<string,number>(),pending=new Map<string,Readonly<{name:string;pid:number;start:number;atMs:number}>>(),seen=new Set<string>(),recent:RelaunchableRecentV1[]=[];
 const say=(outcome:RelaunchableRecentV1["outcome"],key:keyof typeof T,victim:Readonly<{name:string;pid:number;megabytes:number}>,nowMs:number,values:Readonly<Record<string,string|number>>):void=>{
  const text=Object.freeze({en:formatRelaunchableServiceV1("en",key,{...victim,...values}),de:formatRelaunchableServiceV1("de",key,{...victim,...values})});
  write(text.en);write(text.de);
  recent.push(Object.freeze({name:victim.name,pid:victim.pid,megabytes:victim.megabytes,atMs:nowMs,outcome,text}));
  if(recent.length>policy.recentMaximum)recent.splice(0,recent.length-policy.recentMaximum);
 };
 const request=(signal:"SIGTERM"|"SIGKILL",pid:number,start:number):GuardRequestV1=>({signal,root:{pid,start},targets:[{pid,start}]});
 return Object.freeze({
  recent:()=>recent,
  tick:input=>{
   if(!(policy.platforms as readonly string[]).includes(platform))return false;
   const rows=input.rows.map(row=>({pid:row.pid,command:row.command,megabytes:Math.floor(row.memoryKilobytes/1024)})),hits=exceedingRelaunchableServicesV1(policy,platform,input.totalMegabytes,rows);
   if(hits.length===0&&pending.size===0)return false;
   const table=port.table();
   if(table===undefined)return false;
   const byPid=new Map(table.map(row=>[row.pid,row] as const));
   let changed=false;
   for(const [key,entry] of[...pending]){
    const live=byPid.get(entry.pid);
    if(live===undefined||live.start!==entry.start){pending.delete(key);continue;}
    if(input.nowMs-entry.atMs<policy.graceMilliseconds||!act())continue;
    const found=rows.find(row=>row.pid===entry.pid);
    pending.delete(key);
    port.send(request("SIGKILL",entry.pid,entry.start),`${policy.class} ${entry.name} survived SIGTERM`);
    say("SIGKILL","killed",{name:entry.name,pid:entry.pid,megabytes:found?.megabytes??0},input.nowMs,{seconds:Math.round((input.nowMs-entry.atMs)/1000)});changed=true;
   }
   const owned=rows.flatMap(row=>{const live=byPid.get(row.pid);return live===undefined?[]:[{...row,uid:live.uid,start:live.start}];});
   const victims=decideRelaunchableServicesV1(policy,{platform,level:input.level,totalMegabytes:input.totalMegabytes,selfUid:port.uid(),nowMs:input.nowMs,rows:owned,last});
   for(const victim of victims){
    const key=`${victim.pid}.${victim.start}`,values={threshold:victim.thresholdMegabytes,level:input.level};
    if(pending.has(key))continue;
    if(!act()){if(!seen.has(key)){seen.add(key);say("observed","observed",victim,input.nowMs,values);changed=true;}continue;}
    last.set(victim.name,input.nowMs);
    const result=port.send(request("SIGTERM",victim.pid,victim.start),`${policy.class} ${victim.name} ${victim.megabytes} MB above ${victim.thresholdMegabytes} MB at level ${input.level}`);
    if(result.sent.includes(victim.pid)){pending.set(key,{name:victim.name,pid:victim.pid,start:victim.start,atMs:input.nowMs});say("SIGTERM","terminated",victim,input.nowMs,values);}
    else say("refused","refused",victim,input.nowMs,values);
    changed=true;
   }
   for(const key of[...seen])if(!owned.some(row=>`${row.pid}.${row.start}`===key))seen.delete(key);
   return changed;
  }
 });
}
