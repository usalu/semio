import {spawnSync} from "node:child_process";
import {parsePosixProcessStartV1} from "../../🔖️identity/🟦️.ts";
import {killJournalNotesV1,recordKillV1} from "../../🎛️owned-execution/🪦️death-note/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🚦️ The declared limits of the guard.
 * @see ./🧬️schema/🔣️.json */
export const SIGNAL_GUARD_POLICY_V1=schema.definitions.Policy.const;
export type GuardSignalV1=keyof typeof SIGNAL_GUARD_POLICY_V1.maximumTargets;
export type GuardCodeV1=typeof schema.definitions.Codes.const[number];

/** 📸️ One process of a table: parent, process group, creation time (ms since the epoch, 0 unknown) and owner. */
export type GuardRowV1=Readonly<{pid:number;parent:number;group:number;start:number;uid:number}>;
/** 🪪️ The sender: its pid, its user and the pids of its ancestors, nearest first. */
export type GuardSelfV1=Readonly<{pid:number;uid:number;ancestors:readonly number[]}>;
/** 🎯️ One target: a process (`pid`, creation time pinned by `start`) or the whole group `pid` (`group`). */
export type GuardTargetV1=Readonly<{pid:number;start?:number;group?:boolean}>;
/** 📨️ A request: the signal, the pinned root of the owned tree and the targets that must lie inside it. */
export type GuardRequestV1=Readonly<{signal:string;root:Readonly<{pid:number;start:number}>;targets:readonly GuardTargetV1[]}>;
export type GuardRefusalV1=Readonly<{target:number;code:GuardCodeV1}>;
/** 🧮️ What a request reaches (`sent`: a pid, a group as its negative pgid) and what it was refused. */
export type GuardPlanV1=Readonly<{sent:readonly number[];refused:readonly GuardRefusalV1[]}>;
export type GuardResultV1=Readonly<GuardPlanV1&{failed:readonly GuardRefusalV1[]}>;
export type GuardPortsV1=Readonly<{table?:()=>readonly GuardRowV1[]|undefined;self?:(rows:readonly GuardRowV1[])=>GuardSelfV1;send?:(target:number,signal:GuardSignalV1)=>void;journal?:(entry:Readonly<{reason:string;target:number;signal:string}>)=>void;report?:(line:string)=>void;platform?:string}>;

const refuse=(target:number,code:GuardCodeV1):GuardPlan=>({sent:[],refused:[{target,code}]});
type GuardPlan=GuardPlanV1;
const valid=(pid:number):boolean=>Number.isSafeInteger(pid)&&pid>=SIGNAL_GUARD_POLICY_V1.minimumPid;
const supported=(signal:string,policy:typeof SIGNAL_GUARD_POLICY_V1=SIGNAL_GUARD_POLICY_V1):signal is GuardSignalV1=>Object.hasOwn(policy.maximumTargets,signal)&&(policy.signals as readonly string[]).includes(signal);

/** 🧮️ Decides a request against a process table without touching a process: pure, the same answer in every language.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export function planGuardedSignalV1(request:GuardRequestV1,rows:readonly GuardRowV1[],self:GuardSelfV1,policy:typeof SIGNAL_GUARD_POLICY_V1=SIGNAL_GUARD_POLICY_V1):GuardPlanV1{
 const {signal,root,targets}=request,byPid=new Map(rows.map(row=>[row.pid,row] as const)),undo=signal==="SIGCONT";
 if(!supported(signal,policy))return refuse(root.pid,"signal-unknown");
 const ancestry=new Set([self.pid,...self.ancestors]),protectedGroups=new Set([...ancestry].flatMap(pid=>byPid.has(pid)?[byPid.get(pid)!.group]:[]));
 const members=new Set<number>();
 if(!undo){
  if(!valid(root.pid))return refuse(root.pid,"root-reserved");
  const live=byPid.get(root.pid);
  if(live===undefined)return refuse(root.pid,"root-missing");
  if(!(root.start>0)||live.start!==root.start)return refuse(root.pid,"root-identity");
  if(self.ancestors.includes(root.pid))return refuse(root.pid,"root-ancestor");
  if(live.uid!==self.uid)return refuse(root.pid,"root-uid");
  const children=new Map<number,number[]>();for(const row of rows)(children.get(row.parent)??children.set(row.parent,[]).get(row.parent)!).push(row.pid);
  for(const queue=[root.pid];queue.length>0;){const next=queue.shift()!;if(members.has(next)||!valid(next))continue;members.add(next);queue.push(...children.get(next)??[]);}
 }
 const sent:number[]=[],refused:GuardRefusalV1[]=[],reached=new Set<number>();
 for(const target of targets){
  if(target.group===true){
   if(!valid(target.pid)){refused.push({target:0-target.pid,code:"group-reserved"});continue;}
   if(protectedGroups.has(target.pid)){refused.push({target:0-target.pid,code:"group-own"});continue;}
   const inside=rows.filter(row=>row.group===target.pid);
   if(inside.length===0){refused.push({target:0-target.pid,code:"target-missing"});continue;}
   if(inside.some(row=>row.uid!==self.uid||!undo&&!members.has(row.pid)||ancestry.has(row.pid))){refused.push({target:0-target.pid,code:"group-escapes"});continue;}
   if(!sent.includes(0-target.pid)){sent.push(0-target.pid);for(const row of inside)reached.add(row.pid);}
   continue;
  }
  if(!valid(target.pid)){refused.push({target:target.pid,code:"pid-reserved"});continue;}
  const row=byPid.get(target.pid);
  if(row===undefined){refused.push({target:target.pid,code:"target-missing"});continue;}
  if(target.start===undefined?undo:row.start!==target.start){refused.push({target:target.pid,code:"identity"});continue;}
  if(row.uid!==self.uid){refused.push({target:target.pid,code:"uid"});continue;}
  if(!undo&&target.pid===self.pid){refused.push({target:target.pid,code:"self"});continue;}
  if(!undo&&self.ancestors.includes(target.pid)){refused.push({target:target.pid,code:"ancestor"});continue;}
  if(!undo&&!members.has(target.pid)){refused.push({target:target.pid,code:"outside-tree"});continue;}
  if(!sent.includes(target.pid)){sent.push(target.pid);reached.add(target.pid);}
 }
 if(reached.size>policy.maximumTargets[signal])return refuse(root.pid,"cap");
 return{sent,refused};
}

/** 📋️ The process table of the host with creation times and owners, `undefined` on Windows or when `ps` fails (the guard then refuses everything).
 * @see https://pubs.opengroup.org/onlinepubs/9799919799/utilities/ps.html */
export function readGuardTableV1():readonly GuardRowV1[]|undefined{
 if(process.platform==="win32")return undefined;
 const snapshot=spawnSync("ps",["-axo","pid=,ppid=,pgid=,uid=,lstart="],{encoding:"utf8",windowsHide:true,env:{...process.env,LC_ALL:"C",TZ:"UTC0"}});
 if(snapshot.status!==0||typeof snapshot.stdout!=="string")return undefined;
 return snapshot.stdout.split("\n").flatMap((line):GuardRowV1[]=>{
  const found=/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(.*?)\s*$/u.exec(line);
  return found===null?[]:[{pid:Number(found[1]),parent:Number(found[2]),group:Number(found[3]),uid:Number(found[4]),start:parsePosixProcessStartV1(found[5]!)??0}];
 });
}

/** 🪪️ The sender of a signal read from a table: this process, its user and its ancestry up to the init process. */
export function guardSelfV1(rows:readonly GuardRowV1[]):GuardSelfV1{
 const byPid=new Map(rows.map(row=>[row.pid,row] as const)),ancestors:number[]=[];
 for(let row=byPid.get(process.pid);row!==undefined&&row.parent>0&&!ancestors.includes(row.parent)&&ancestors.length<4096;row=byPid.get(row.parent))ancestors.push(row.parent);
 return{pid:process.pid,uid:process.getuid?.()??-1,ancestors};
}

const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""));
const say=(ports:GuardPortsV1,signal:string,refusal:GuardRefusalV1,reason:string):void=>{
 const write=ports.report??(line=>{process.stderr.write(line+"\n");});
 for(const language of["en","de"] as const)try{write(fill(schema.definitions.Texts.const[language].refused,{signal,target:refusal.target,code:refusal.code,reason}));}catch{}
};
const note=(ports:GuardPortsV1,reason:string,target:number,signal:string):void=>{try{(ports.journal??(entry=>{recordKillV1(entry);}))({reason,target,signal});}catch{}};

/** 🧨️ The only place that calls `kill(2)`: delivers one planned target and answers the code of a failure. */
function deliver(ports:GuardPortsV1,target:number,signal:GuardSignalV1):GuardCodeV1|undefined{
 try{(ports.send??((to,name)=>{process.kill(to,name);}))(target,signal);return undefined;}
 catch(error){return (error as NodeJS.ErrnoException).code==="ESRCH"?undefined:"send-failed";}
}

/** 🛡️ Decides, journals, reports and delivers a request: every signal except SIGCONT is journaled before it is sent, every refusal and failure is journaled and reported in English and German, nothing is swallowed. */
export function sendGuardedSignalV1(request:GuardRequestV1,reason:string,ports:GuardPortsV1=Object.freeze({})):GuardResultV1{
 const refusedAll=(code:GuardCodeV1):GuardResultV1=>{const refusal={target:request.root.pid,code};note(ports,`refused:${code} ${reason}`,refusal.target,request.signal);say(ports,request.signal,refusal,reason);return{sent:[],refused:[refusal],failed:[]};};
 if(!supported(request.signal))return refusedAll("signal-unknown");
 if((ports.platform??process.platform)==="win32"&&(request.signal==="SIGSTOP"||request.signal==="SIGCONT"))return refusedAll("platform");
 const rows=(ports.table??readGuardTableV1)();
 if(rows===undefined)return refusedAll("table-unreadable");
 const plan=planGuardedSignalV1(request,rows,(ports.self??guardSelfV1)(rows)),failed:GuardRefusalV1[]=[],sent:number[]=[];
 for(const refusal of plan.refused){note(ports,`refused:${refusal.code} ${reason}`,refusal.target,request.signal);say(ports,request.signal,refusal,reason);}
 for(const target of plan.sent){
  if(killJournalNotesV1(request.signal))note(ports,reason,target,request.signal);
  const code=deliver(ports,target,request.signal);
  if(code===undefined)sent.push(target);
  else{const refusal={target,code};failed.push(refusal);note(ports,`refused:${code} ${reason}`,target,request.signal);say(ports,request.signal,refusal,reason);}
 }
 return{sent,refused:plan.refused,failed};
}

/** 🔏️ A pause of the owned tree below `rootPid`: `stop` captures the tree (creation time of every member) under the start-time-pinned root and stops it, `resume` continues exactly the captured members whose creation time still matches. The root is the live process of `rootPid` now, `spareRoot` leaves it running.
 * @see ./🧬️schema/🔣️.json */
export function createOwnedPauseV1(rootPid:number,reason:string,ports:GuardPortsV1=Object.freeze({})):Readonly<{stop:(options?:Readonly<{spareRoot?:boolean}>)=>GuardResultV1;resume:()=>GuardResultV1;paused:()=>number}>{
 let captured:readonly GuardTargetV1[]=[],root={pid:rootPid,start:0};
 return Object.freeze({
  stop:(options={})=>{
   const rows=(ports.table??readGuardTableV1)(),empty:GuardResultV1={sent:[],refused:[],failed:[]};
   if(rows===undefined||!valid(rootPid))return sendGuardedSignalV1({signal:"SIGSTOP",root:{pid:rootPid,start:0},targets:[]},reason,{...ports,table:()=>rows});
   const start=rows.find(row=>row.pid===rootPid)?.start??0,children=new Map<number,number[]>(),found:number[]=[];
   for(const row of rows)(children.get(row.parent)??children.set(row.parent,[]).get(row.parent)!).push(row.pid);
   for(const queue=[rootPid];queue.length>0;){const next=queue.shift()!;if(found.includes(next)||!valid(next))continue;found.push(next);queue.push(...children.get(next)??[]);}
   const byPid=new Map(rows.map(row=>[row.pid,row] as const)),targets=found.filter(pid=>options.spareRoot!==true||pid!==rootPid).map(pid=>({pid,start:byPid.get(pid)!.start}));
   if(targets.length===0)return empty;
   const result=sendGuardedSignalV1({signal:"SIGSTOP",root:{pid:rootPid,start},targets},reason,{...ports,table:()=>rows});
   root={pid:rootPid,start};captured=targets.filter(target=>result.sent.includes(target.pid));
   return result;
  },
  resume:()=>{
   const targets=captured;captured=[];
   return targets.length===0?{sent:[],refused:[],failed:[]}:sendGuardedSignalV1({signal:"SIGCONT",root,targets},reason,ports);
  },
  paused:()=>captured.length
 });
}

/** 🚧️ Delivers `signal` to a target a legacy sender already chose (a pid, or a process group as its negative pgid): the minimal door for the termination and warden paths that hold their own verified tree. It refuses the reserved ids, the process groups of the sender's own ancestry and an unreadable table for a group, journals and reports like [[sendGuardedSignalV1]]. */
export function deliverGuardedSignalV1(target:number,signal:string,reason:string,ports:GuardPortsV1=Object.freeze({})):boolean{
 const refusal=(code:GuardCodeV1):false=>{const row={target,code};note(ports,`refused:${code} ${reason}`,target,signal);say(ports,signal,row,reason);return false;};
 if(!supported(signal))return refusal("signal-unknown");
 if((ports.platform??process.platform)==="win32"&&(target<0||signal==="SIGSTOP"||signal==="SIGCONT"))return refusal("platform");
 if(!Number.isSafeInteger(target)||Math.abs(target)<SIGNAL_GUARD_POLICY_V1.minimumPid)return refusal(target<0?"group-reserved":"pid-reserved");
 if(target<0){
  const rows=(ports.table??readGuardTableV1)();
  if(rows===undefined)return refusal("table-unreadable");
  const self=(ports.self??guardSelfV1)(rows),byPid=new Map(rows.map(row=>[row.pid,row] as const));
  if([self.pid,...self.ancestors].some(pid=>byPid.get(pid)?.group===-target))return refusal("group-own");
 }
 if(killJournalNotesV1(signal))note(ports,reason,target,signal);
 const code=deliver(ports,target,signal);
 return code===undefined?true:refusal(code);
}

/** 🧱️ Whether a sender that chose its own tree of `count` processes must be refused because the tree exceeds the declared cap of `signal`; the refusal is journaled and reported like every other. */
export function refuseOversizedSignalV1(signal:string,count:number,root:number,reason:string,ports:GuardPortsV1=Object.freeze({})):boolean{
 if(!supported(signal)){const refusal:GuardRefusalV1={target:root,code:"signal-unknown"};note(ports,`refused:signal-unknown ${reason}`,root,signal);say(ports,signal,refusal,reason);return true;}
 if(count<=SIGNAL_GUARD_POLICY_V1.maximumTargets[signal])return false;
 const refusal:GuardRefusalV1={target:root,code:"cap"};note(ports,`refused:cap ${reason}`,root,signal);say(ports,signal,refusal,reason);
 return true;
}
