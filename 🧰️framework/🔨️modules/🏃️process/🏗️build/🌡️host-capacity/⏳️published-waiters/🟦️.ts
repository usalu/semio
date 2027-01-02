import {execFile} from "node:child_process";
import schema from "./🔣️.json" with {type:"json"};
import {evaluateHostCapacityV1,withUnmanagedHostV1,type HostCapacityPolicyV1,type HostEvaluationV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../📏️decision/🟦️.ts";
import {systemDarwinFootprintPortV1,type DarwinFootprintPortV1} from "../🍏️native-footprint/🟦️.ts";
import {publishedGrantLabelV1} from "../🏆️published-grants/🟦️.ts";
import {readHostProcessRowsV1,type HostProcessRowV1} from "../🧺️unmanaged/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** ⏳️ One waiting call: what it runs, what it wants, how long it waits, what it holds itself meanwhile and whether its caller still runs. */
export type PublishedWaiterRowV1=Readonly<{operation:string;label?:string;priority:string;wantedMegabytes:number;leastMegabytes:number;waitingSeconds:number;reason:string;programs:number|null;heldMegabytes:number|null;grantMegabytes:number|null;callerAlive:boolean|null;chain?:readonly Readonly<{word:string;megabytes:number}>[]}>;
export type PublishedWaitersV1=Readonly<{version:1;origin:string;atMs:number;count:number;wantedMegabytes:number;grantableMegabytes:number;measure:"footprint"|"resident"|null;programs:number|null;heldMegabytes:number|null;callerGone:number|null;longest:readonly PublishedWaiterRowV1[]}>;
type ProcessV1=Pick<HostProcessRowV1,"pid"|"ppid"|"kilobytes"|"name">&Readonly<{arguments?:string}>;
type ProgramWordsV1=Readonly<{repoNames:readonly string[];bunNames:readonly string[];optionsWithValue:readonly string[];script:string;names:Readonly<Record<string,string>>;scripts:readonly Readonly<{part:string;word:string}>[];commands:readonly Readonly<{words:readonly string[];word:string}>[]}>;
/** 🏷️ The fixed words for programs; `undefined` while the rules file of a machine does not have them yet, and then no chain is published. */
const programWords=(schema as Readonly<{programWords?:ProgramWordsV1}>).programWords,{maximumChain=0,linesMilliseconds=3000}=schema as Readonly<{maximumChain?:number;linesMilliseconds?:number}>;

/** 📁️ The name of the file beside `grants.json`. */
export const PUBLISHED_WAITERS_FILE_V1=schema.file;

const own=new Set<string>(schema.ownNames);

/** 🌳️ The programs of one call: from the waiting process up through its own starters (`ownNames`, at most `maximumClimb`), never into a parent that carries several of them (a server or an agent, not this call), then everything below; the caller is the parent of the topmost, gone when that is the init process or not in the table. `above` are the processes over the call, which may hold a booking it waits inside of. `undefined` when the waiting process itself is not in the table. Pure. */
export function waitingCallProgramsV1(rows:readonly ProcessV1[],pid:number):Readonly<{pids:ReadonlySet<number>;above:ReadonlySet<number>;callerAlive:boolean}>|undefined{
 const by=new Map(rows.map(row=>[row.pid,row])),below=new Map<number,ProcessV1[]>();
 for(const row of rows){const list=below.get(row.ppid);if(list===undefined)below.set(row.ppid,[row]);else list.push(row);}
 let root=by.get(pid);
 if(root===undefined)return undefined;
 for(let step=0;step<schema.maximumClimb;step++){
  const parent=by.get(root.ppid);
  if(parent===undefined||parent.pid<=1||!own.has(parent.name)||(below.get(parent.pid)??[]).filter(row=>own.has(row.name)).length>1)break;
  root=parent;
 }
 const pids=new Set<number>(),open=[root.pid];
 while(open.length>0){const next=open.pop()!;if(pids.has(next))continue;pids.add(next);for(const row of below.get(next)??[])open.push(row.pid);}
 const above=new Set<number>();
 for(let next=by.get(root.ppid);next!==undefined&&next.pid>1&&!above.has(next.pid);next=by.get(next.ppid))above.add(next.pid);
 return{pids,above,callerAlive:root.ppid>1&&by.has(root.ppid)};
}

/** 🏷️ One program as one word of the fixed list: the command of the repository's own program, what a runtime was started with by a part of its path, else the kind of the program. Whatever the list does not know is `other`; nothing of the command line itself is ever answered. Pure.
 * @see ./🔣️.json `programWords` */
export function programWordV1(name:string,line:string|undefined,rules:ProgramWordsV1):string{
 if(rules.repoNames.includes(name)){
  const tokens=(line??"").split(/\s+/u),words:string[]=[];
  for(let at=1;at<tokens.length;at++){const token=tokens[at]!;if(rules.optionsWithValue.includes(token))at++;else if(token!==""&&!token.startsWith("-"))words.push(token);}
  if(words[0]?.endsWith(rules.script)===true)return"repo-script";
  return rules.commands.find(row=>row.words.every((word,index)=>words[index]===word))?.word??"repo";
 }
 if(rules.bunNames.includes(name))return rules.scripts.find(row=>line?.includes(row.part)===true)?.word??"bun";
 return Object.hasOwn(rules.names,name)?rules.names[name]!:"other";
}

/** 🪜️ The programs over a waiting one, itself first, each as a word and what it holds; at most `maximumChain`, and never the first process of the machine. */
function programChainV1(by:ReadonlyMap<number,ProcessV1>,pid:number,rules:ProgramWordsV1):PublishedWaiterRowV1["chain"]{
 const chain:{word:string;megabytes:number}[]=[],seen=new Set<number>();
 for(let row=by.get(pid);row!==undefined&&row.pid>1&&!seen.has(row.pid)&&chain.length<maximumChain;row=by.get(row.ppid)){seen.add(row.pid);chain.push({word:programWordV1(row.name,row.arguments,rules),megabytes:Math.ceil(row.kilobytes/1024)});}
 return chain;
}

/** 🧾️ The command lines of the programs over the waiting ones, read only to choose their words; they stay in this process. A table that does not answer in time is ended and answers no line: the queue of a machine is published whether or not its programs can be named. */
export function readProgramLinesV1(pids:readonly number[],{program="ps",milliseconds=linesMilliseconds,platform=process.platform}:Readonly<{program?:string;milliseconds?:number;platform?:NodeJS.Platform}>={}):Promise<ReadonlyMap<number,string>>{
 if(pids.length===0||platform==="win32")return Promise.resolve(new Map());
 return new Promise(done=>{
  const child=execFile(program,["-ww","-o","pid=,args=","-p",pids.join(",")],{maxBuffer:16*1048576,env:{...process.env,LC_ALL:platform==="darwin"?"en_US.UTF-8":"C.UTF-8"}},(_,text)=>{clearTimeout(timer);done(new Map((text??"").split("\n").flatMap(line=>{const match=/^\s*(\d+)\s+(.*)$/u.exec(line);return match?[[Number(match[1]),match[2]!] as const]:[];})));});
  const timer=setTimeout(()=>{child.kill("SIGKILL");child.stdout?.destroy();child.stderr?.destroy();child.unref();done(new Map());},milliseconds);
 });
}

/** 🧮️ The record of the waiting calls of one machine, the longest waiting first (ties by id). A record over its size bound names fewer programs over every call, the farthest first, never fewer calls; `rows` is the process table, `undefined` when it could not be read. Pure.
 * @see ./🐍️.py the independent reading
 * @see ./🔣️.json */
export function publishedWaitersV1(input:Readonly<{origin:string;waiters:readonly HostWaiterV1[];grants:readonly Pick<HostGrantV1,"pid"|"reservedMegabytes">[];evaluation:Pick<HostEvaluationV1,"headroomMegabytes">&Readonly<{decisions:readonly Pick<HostEvaluationV1["decisions"][number],"id"|"reason">[]}>;rows:readonly ProcessV1[]|undefined;measure:"footprint"|"resident";nowMs:number}>):PublishedWaitersV1{
 const table=input.rows===undefined||input.rows.length===0?undefined:new Map(input.rows.map(row=>[row.pid,row.kilobytes])),by=new Map((input.rows??[]).map(row=>[row.pid,row])),all=new Set<number>(),megabytes=(pids:ReadonlySet<number>):number=>Math.ceil([...pids].reduce((sum,pid)=>sum+(table?.get(pid)??0),0)/1024),reasons=new Map(input.evaluation.decisions.map(row=>[row.id,row.reason]));
 const calls=[...input.waiters].sort((left,right)=>left.arrivedAtMs-right.arrivedAtMs||(left.request.id<right.request.id?-1:left.request.id>right.request.id?1:0)).map(waiter=>{
  const {request}=waiter,label=publishedGrantLabelV1(request.label),held=table===undefined?undefined:waitingCallProgramsV1(input.rows!,waiter.pid);
  for(const pid of held?.pids??[])all.add(pid);
  return{operation:request.operation.slice(0,64),...label===undefined?{}:{label},priority:(request.priority??schema.unknown).slice(0,32),wantedMegabytes:Math.ceil(request.fixedMegabytes+request.perJobMegabytes*request.preferredJobs),leastMegabytes:Math.ceil(request.minimumMegabytes??request.fixedMegabytes+request.perJobMegabytes*request.minimumJobs),waitingSeconds:Math.max(0,Math.round((input.nowMs-waiter.arrivedAtMs)/1000)),reason:reasons.get(request.id)??schema.unknown,programs:held===undefined?null:held.pids.size,heldMegabytes:held===undefined?null:megabytes(held.pids),grantMegabytes:held===undefined?null:Math.round(input.grants.reduce((sum,grant)=>sum+(held.pids.has(grant.pid)||held.above.has(grant.pid)?grant.reservedMegabytes:0),0)),callerAlive:held===undefined?null:held.callerAlive,...held===undefined||programWords===undefined?{}:{chain:programChainV1(by,waiter.pid,programWords)!}} satisfies PublishedWaiterRowV1;
 });
 const record=(chain:number):PublishedWaitersV1=>({version:1,origin:input.origin,atMs:input.nowMs,count:calls.length,wantedMegabytes:calls.reduce((sum,row)=>sum+row.wantedMegabytes,0),grantableMegabytes:Math.max(0,Math.floor(input.evaluation.headroomMegabytes)),measure:table===undefined?null:input.measure,programs:table===undefined?null:all.size,heldMegabytes:table===undefined?null:megabytes(all),callerGone:table===undefined?null:calls.filter(row=>row.callerAlive===false).length,longest:calls.slice(0,schema.maximumRows).map(({chain:programs,...call})=>programs===undefined||chain===0?call:{...call,chain:programs.slice(0,chain)})});
 for(let chain=maximumChain;chain>0;chain--){const shorter=record(chain);if(recordBytesV1(shorter)<=schema.maximumBytes)return Object.freeze(shorter);}
 return Object.freeze(record(0));
}

const recordBytesV1=(record:unknown):number=>Buffer.byteLength(JSON.stringify(record));

/** ✅️ The problems of a record against its schema and size bound; empty when it may be written. */
export function publishedWaitersProblemsV1(record:unknown):readonly string[]{
 return[...validateJsonSchemaSubset(schema.Record as never,record),...recordBytesV1(record)>schema.maximumBytes?["record too large"]:[]];
}

/** 🤝️ A read whose overlapping calls share one run, so two records of one moment read the ledger once. */
export function joinedReadV1<T>(read:()=>Promise<T>):()=>Promise<T>{
 let running:Promise<T>|undefined;
 return()=>running??(running=read().finally(()=>{running=undefined;}));
}

/** 🍏️ The process table with what the kernel charges the programs of the waiting calls, compressed and swapped pages included, where the machine can say it; a program it cannot read keeps its resident memory. */
export function chargedCallRowsV1(rows:readonly ProcessV1[],waiters:readonly Pick<HostWaiterV1,"pid">[],port:DarwinFootprintPortV1):readonly ProcessV1[]{
 const wanted=new Set(waiters.flatMap(waiter=>[...waitingCallProgramsV1(rows,waiter.pid)?.pids??[]]));
 return rows.map(row=>{const bytes=wanted.has(row.pid)?port.footprint(row.pid):null;return bytes===null?row:{...row,kilobytes:Math.ceil(bytes/1024)};});
}

/** 🧵️ The process table with the command lines of the programs over the waiting ones, for choosing their words; lines that cannot be read leave the kind of the program. */
async function linedRowsV1(rows:readonly ProcessV1[],waiters:readonly Pick<HostWaiterV1,"pid">[],read:(pids:readonly number[])=>Promise<ReadonlyMap<number,string>>):Promise<readonly ProcessV1[]>{
 const by=new Map(rows.map(row=>[row.pid,row])),wanted=new Set<number>();
 for(const waiter of waiters)for(let row=by.get(waiter.pid),step=0;row!==undefined&&row.pid>1&&step<maximumChain;row=by.get(row.ppid),step++)wanted.add(row.pid);
 const lines=await read([...wanted]).catch(()=>new Map<number,string>());
 return rows.map(row=>{const line=lines.get(row.pid);return line===undefined?row:{...row,arguments:line};});
}

/** 🔁️ The record of this machine kept fresh without blocking the caller, as `createPublishedGrantsSourceV1` does it; the process table is read only while somebody waits, and the gate decides by its own rule over the same view. */
export function createPublishedWaitersSourceV1(input:Readonly<{origin:string;policy:HostCapacityPolicyV1;view:()=>Promise<Readonly<{host:HostSampleV1;grants:readonly HostGrantV1[];waiters:readonly HostWaiterV1[]}>>;rows?:()=>Promise<readonly ProcessV1[]>;footprint?:DarwinFootprintPortV1|null;lines?:(pids:readonly number[])=>Promise<ReadonlyMap<number,string>>;now?:()=>number}>):Readonly<{latest():PublishedWaitersV1|undefined;refresh():Promise<void>}>{
 const now=input.now??Date.now,table=input.rows??(()=>readHostProcessRowsV1()),port=input.footprint===undefined?systemDarwinFootprintPortV1():input.footprint;
 let record:PublishedWaitersV1|undefined;
 const refresh=joinedReadV1(async():Promise<void>=>{
  const {host,grants,waiters}=await input.view(),read=waiters.length===0?[]:await table().catch(()=>undefined),at=now(),charged=read===undefined||port===null?read:chargedCallRowsV1(read,waiters,port),rows=charged===undefined||programWords===undefined||waiters.length===0?charged:await linedRowsV1(charged,waiters,input.lines??(pids=>readProgramLinesV1(pids)));
  const next=publishedWaitersV1({origin:input.origin,waiters,grants,evaluation:evaluateHostCapacityV1(input.policy,withUnmanagedHostV1(host,grants),grants,waiters,at),rows,measure:port===null?"resident":"footprint",nowMs:at});
  if(publishedWaitersProblemsV1(next).length===0)record=next;
 });
 return Object.freeze({latest:()=>record,refresh});
}
