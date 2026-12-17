import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import{createHash}from"node:crypto";
import{userInfo}from"node:os";
import{join}from"node:path";
import policyData from"./🔣️.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{validateJsonSchemaSubset}from"../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{DRAIN_POLICY_V1,drainVerdictV1}from"../🛡️drain/🟦️.ts";
import{noticeLanguagesV1}from"../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";

/** 🏠️ The core of the one repo daemon of a machine: its identity (the sealed tool snapshot and the user, never a checkout or a code edit), the memory plan that keeps all clients and worktrees inside one budget, the table that attributes every request to an agent and cancels it with its connection, and the hand-over between two snapshots. The wire (frames, capabilities, cancel, progress) stays the one of `🏡️resident/📨️protocol`.
 * @see ./🧬️schema/🔣️.json the records, ./🔣️.json the budget and the EN/DE texts, ../🏛️service/🟨️.mjs the service that serves one worktree today, ../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs the per-worktree endpoint this replaces */
export type DaemonLanguageV1="en"|"de";
export type DaemonPolicyV1=Readonly<typeof policyData>;
export type DaemonDocumentV1="Policy"|"MemoryInput"|"MemoryPlan"|"HandoverPlan";
export type DaemonWorktreeV1=Readonly<{id:string;warmBytes:number;inFlight:number;lastUsedMilliseconds:number}>;
export type DaemonReadV1=Readonly<{id:string;declaredBytes:number}>;
export type DaemonMemoryInputV1=Readonly<{clients:number;worktrees:readonly DaemonWorktreeV1[];reads:readonly DaemonReadV1[];nowMilliseconds:number}>;
export type DaemonEvictionV1=Readonly<{worktree:string;reason:"idle"|"pressure"}>;
export type DaemonReadVerdictV1=Readonly<{id:string;verdict:"admit"|"defer"|"refuse"}>;
export type DaemonMemoryPlanV1=Readonly<{baseBytes:number;clientBytes:number;warmBytes:number;readBytes:number;usedBytes:number;budgetBytes:number;fits:boolean;evict:readonly DaemonEvictionV1[];reads:readonly DaemonReadVerdictV1[]}>;
export type DaemonProcessV1=Readonly<{snapshot:string;inFlight:number;clients:number;idleMilliseconds:number}>;
export type DaemonHandoverRowV1=Readonly<{snapshot:string;action:"retain"|"drain"|"stop"}>;
export type DaemonHandoverPlanV1=Readonly<{start:boolean;rows:readonly DaemonHandoverRowV1[]}>;

export const daemonPolicyV1:DaemonPolicyV1=policyData;

/** ✅️ Validates a document against the closed schema; an empty list means valid. */
export function validateDaemonDocumentV1(definition:DaemonDocumentV1,value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}
export const daemonLanguagesV1=(environment:Readonly<Record<string,string|undefined>>=process.env,policy:DaemonPolicyV1=daemonPolicyV1):readonly DaemonLanguageV1[]=>noticeLanguagesV1(policy.languages as unknown as readonly DaemonLanguageV1[],environment);

const fill=(template:string,values:Readonly<Record<string,string|number>>):string=>template.replace(/\{(\w+)\}/gu,(_all,key:string)=>String(values[key]??"?"));
export const daemonTextV1=(language:DaemonLanguageV1,key:keyof DaemonPolicyV1["texts"],values:Readonly<Record<string,string|number>>={},policy:DaemonPolicyV1=daemonPolicyV1):string=>fill(policy.texts[key][language],values);
const both=(key:keyof DaemonPolicyV1["texts"],values:Readonly<Record<string,string|number>>,policy:DaemonPolicyV1)=>({en:daemonTextV1("en",key,values,policy),de:daemonTextV1("de",key,values,policy)});

/** 🔑️ The twelve hex digits that name the one daemon of a sealed snapshot, a user and a machine state root; two checkouts of the same snapshot share it, a new snapshot starts a new one. */
export function daemonTagV1(snapshot:string,owner:string,state:string,policy:DaemonPolicyV1=daemonPolicyV1):string{
 return createHash("sha256").update(`${policy.identity.salt}\0${snapshot}\0${owner}\0${state}`).digest("hex").slice(0,policy.identity.tagLength);
}

export type DaemonEndpointsV1=Readonly<{tag:string;directory:string;endpoint:string;key:string;descriptor:string;lock:string;log:string}>;
/** 📍️ Socket (or pipe on Windows), key, descriptor, start lock and log of the machine daemon; the socket path is chosen below the per-user runtime directory so that it stays within `sockaddr_un`. Throws when no candidate fits. */
export function daemonEndpointsV1(snapshot:string,options:Readonly<{environment?:Readonly<Record<string,string|undefined>>;platform?:string;user?:string;state?:string;policy?:DaemonPolicyV1}>={}):DaemonEndpointsV1{
 const policy=options.policy??daemonPolicyV1,environment=options.environment??process.env,platform=options.platform??process.platform,owner=options.user??(()=>{try{return String(userInfo().uid);}catch{return"0";}})();
 const tag=daemonTagV1(snapshot,owner,options.state??"",policy),prefix=policy.identity.socketPrefix;
 const files=(directory:string,endpoint:string)=>({tag,directory,endpoint,key:join(directory,`key-${tag}`),descriptor:join(directory,`daemon-${tag}.json`),lock:join(directory,`start-${tag}.lock`),log:join(directory,`daemon-${tag}.log`)});
 if(platform==="win32"){const directory=join(environment.LOCALAPPDATA||"C:\\Users\\Public","semio","repo","daemon");return files(directory,`\\\\.\\pipe\\semio-repo-daemon-${owner}-${tag}`);}
 const base=(environment.XDG_RUNTIME_DIR||(environment.TMPDIR||"/tmp").replace(/\/+$/u,"")),socket=`${prefix}${tag}.sock`;
 const found=[join(base,policy.identity.directoryName,owner),join(base,`${policy.identity.shortDirectoryPrefix}${owner}`)].find(candidate=>Buffer.byteLength(join(candidate,socket))<=policy.identity.socketMaximumBytes);
 if(found===undefined)throw refuseBuildV1("failed","resident.the-machine-daemon-has-no-usable-socket",{base:String(base),socketMaximumBytes:String(policy.identity.socketMaximumBytes)});
 return files(found,join(found,socket));
}

/** 🧮️ The memory plan of one moment. Fixed: the daemon and its thin clients. Elastic: the warm state of the worktrees (released when idle for the limit, then least recently used first while the budget is exceeded, never one with a request in flight) and the declared bytes of the graph reads (admitted while they fit the read reserve, one oversize read alone, otherwise deferred; a read that can never fit is refused). The plan is a pure function; the daemon applies it after every request and every second. */
export function planDaemonMemoryV1(input:DaemonMemoryInputV1,policy:DaemonPolicyV1=daemonPolicyV1):DaemonMemoryPlanV1{
 const budget=policy.budget,base=budget.daemonBaseBytes,clientBytes=input.clients*budget.thinClientBytes,total=budget.totalBytes;
 const available=total-base-clientBytes-budget.worktreeFloorBytes,reads:DaemonReadVerdictV1[]=[];let readBytes=0;
 for(const read of input.reads){
  if(read.declaredBytes>available)reads.push({id:read.id,verdict:"refuse"});
  else if(readBytes+read.declaredBytes<=budget.readReserveBytes||readBytes===0){reads.push({id:read.id,verdict:"admit"});readBytes+=read.declaredBytes;}
  else reads.push({id:read.id,verdict:"defer"});
 }
 const order=(left:DaemonWorktreeV1,right:DaemonWorktreeV1)=>left.lastUsedMilliseconds-right.lastUsedMilliseconds||(left.id<right.id?-1:left.id>right.id?1:0);
 const evict:DaemonEvictionV1[]=[];let kept=[...input.worktrees];
 for(const row of kept.filter(item=>item.inFlight===0&&input.nowMilliseconds-item.lastUsedMilliseconds>=budget.idleEvictMilliseconds).sort(order))evict.push({worktree:row.id,reason:"idle"});
 kept=kept.filter(row=>!evict.some(item=>item.worktree===row.id));
 const warm=()=>kept.reduce((sum,row)=>sum+row.warmBytes,0);
 for(;;){
  const over=base+clientBytes+warm()+readBytes>total||kept.length>budget.maximumWorktrees,victim=kept.filter(row=>row.inFlight===0).sort(order)[0];
  if(!over||victim===undefined)break;
  evict.push({worktree:victim.id,reason:"pressure"});kept=kept.filter(row=>row.id!==victim.id);
 }
 const used=base+clientBytes+warm()+readBytes;
 return{baseBytes:base,clientBytes,warmBytes:warm(),readBytes,usedBytes:used,budgetBytes:total,fits:used<=total&&kept.length<=budget.maximumWorktrees,evict,reads};
}

/** 🤝️ What to do with the daemons of a machine when the promoted snapshot is `wanted`: keep the one that runs it, start one when none does, let the others keep their clients and requests (drain) and stop them only once they have neither. */
export function planDaemonHandoverV1(wanted:string,daemons:readonly DaemonProcessV1[]):DaemonHandoverPlanV1{
 const verdicts=drainVerdictV1({wanted,stallMs:DRAIN_POLICY_V1.stuckAfterMilliseconds,services:daemons.map(row=>({generation:row.snapshot,clients:row.clients,inFlight:row.inFlight,stalledMs:0}))});
 return{start:!daemons.some(row=>row.snapshot===wanted),rows:verdicts.map(row=>({snapshot:row.generation,action:row.action}))};
}

/** 🛑 A request the daemon refuses, with both languages. */
export class DaemonRefusedErrorV1 extends Error{
  readonly code: "anonymous-agent"|"too-many-clients";
 readonly text: Readonly<{en:string;de:string}>;
 constructor(code:"anonymous-agent"|"too-many-clients",text:Readonly<{en:string;de:string}>){super(`${text.en} / ${text.de}`); this.code=code;this.text=text;this.name="DaemonRefusedErrorV1";}
}

export type DaemonHelloV1=Readonly<{agent:string;pid:number;worktree:string}>;
export type DaemonOperationV1=Readonly<{key:string;agent:string;connection:string;worktree:string;command:string;startedAtMilliseconds:number;signal:AbortSignal}>;
/** 🪪️ Who asks and what runs for whom: every connection announces an agent (anonymous names are refused), every request becomes an operation with its own cancellation signal, a `cancel` frame cancels one, and a closed connection cancels all of its operations, so no abandoned client keeps work running. */
export function createDaemonClientsV1(options:Readonly<{policy?:DaemonPolicyV1;now?:()=>number}>={}){
 const policy=options.policy??daemonPolicyV1,now=options.now??Date.now,pattern=new RegExp(policy.agent.pattern,"u");
 const connections=new Map<string,DaemonHelloV1&{operations:Map<string,AbortController&{info:Omit<DaemonOperationV1,"signal">}>}>();
 return{
  open(connection:string,hello:DaemonHelloV1):void{
   const agent=hello.agent;
   if(!pattern.test(agent)||policy.agent.refused.includes(agent.toLowerCase()))throw new DaemonRefusedErrorV1("anonymous-agent",both("anonymousAgent",{},policy));
   if(!connections.has(connection)&&connections.size>=policy.budget.maximumClients)throw new DaemonRefusedErrorV1("too-many-clients",both("tooManyClients",{maximum:policy.budget.maximumClients,clients:connections.size},policy));
   connections.set(connection,{...hello,operations:new Map()});
  },
  begin(connection:string,id:number|string,command:string):DaemonOperationV1{
   const row=connections.get(connection);if(row===undefined)throw refuseBuildV1("invalid","resident.unknown-connection",{connection:String(connection)});
   const key=`${connection}:${id}`,controller=Object.assign(new AbortController(),{info:{key,agent:row.agent,connection,worktree:row.worktree,command,startedAtMilliseconds:now()}});
   row.operations.set(String(id),controller);return{...controller.info,signal:controller.signal};
  },
  finish(connection:string,id:number|string):void{connections.get(connection)?.operations.delete(String(id));},
  cancel(connection:string,id:number|string,reason:unknown="cancel"):boolean{
   const row=connections.get(connection),operation=row?.operations.get(String(id));if(operation===undefined)return false;
   operation.abort(reason);row!.operations.delete(String(id));return true;
  },
  close(connection:string):readonly string[]{
   const row=connections.get(connection),keys:string[]=[];if(row===undefined)return keys;
   for(const[id,operation]of row.operations){operation.abort("connection-closed");keys.push(`${connection}:${id}`);}
   connections.delete(connection);return keys.sort();
  },
  cancelAgent(agent:string,reason:unknown="operator"):readonly string[]{
   const keys:string[]=[];
   for(const[connection,row]of connections)if(row.agent===agent)for(const[id,operation]of row.operations){operation.abort(reason);keys.push(`${connection}:${id}`);row.operations.delete(id);}
   return keys.sort();
  },
  summary():readonly Readonly<{agent:string;clients:number;operations:number}>[]{
   const rows=new Map<string,{agent:string;clients:number;operations:number}>();
   for(const row of connections.values()){const entry=rows.get(row.agent)??{agent:row.agent,clients:0,operations:0};entry.clients++;entry.operations+=row.operations.size;rows.set(row.agent,entry);}
   return[...rows.values()].sort((left,right)=>left.agent<right.agent?-1:left.agent>right.agent?1:0);
  },
  get clients():number{return connections.size;},
 };
}

const mebibytes=(bytes:number):string=>`${Math.round(bytes/1048576)} MiB`;
/** 📜️ The one-line status of a plan in the given language, and one line per release and per delayed or refused read. */
export function renderDaemonPlanV1(language:DaemonLanguageV1,plan:DaemonMemoryPlanV1,input:DaemonMemoryInputV1,policy:DaemonPolicyV1=daemonPolicyV1):readonly string[]{
 const lines=[daemonTextV1(language,"summary",{clients:input.clients,worktrees:input.worktrees.length-plan.evict.length,used:mebibytes(plan.usedBytes),budget:mebibytes(plan.budgetBytes)},policy)];
 for(const row of plan.evict)lines.push(daemonTextV1(language,"evicted",{worktree:row.worktree,reason:daemonTextV1(language,row.reason==="idle"?"reasonIdle":"reasonPressure",{},policy)},policy));
 const declared=new Map(input.reads.map(row=>[row.id,row.declaredBytes]));
 const available=policy.budget.totalBytes-policy.budget.daemonBaseBytes-plan.clientBytes-policy.budget.worktreeFloorBytes;
 for(const row of plan.reads){
  if(row.verdict==="refuse")lines.push(daemonTextV1(language,"readTooLarge",{read:row.id,need:mebibytes(declared.get(row.id)!),available:mebibytes(available)},policy));
  if(row.verdict==="defer")lines.push(daemonTextV1(language,"readDeferred",{read:row.id,need:mebibytes(declared.get(row.id)!)},policy));
 }
 return lines;
}
