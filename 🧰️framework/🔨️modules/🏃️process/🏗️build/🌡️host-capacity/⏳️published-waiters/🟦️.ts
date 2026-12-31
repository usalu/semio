import schema from "./🔣️.json" with {type:"json"};
import {evaluateHostCapacityV1,withUnmanagedHostV1,type HostCapacityPolicyV1,type HostEvaluationV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../📏️decision/🟦️.ts";
import {systemDarwinFootprintPortV1,type DarwinFootprintPortV1} from "../🍏️native-footprint/🟦️.ts";
import {publishedGrantLabelV1} from "../🏆️published-grants/🟦️.ts";
import {readHostProcessRowsV1,type HostProcessRowV1} from "../🧺️unmanaged/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** ⏳️ One waiting call: what it runs, what it wants, how long it waits, what it holds itself meanwhile and whether its caller still runs. */
export type PublishedWaiterRowV1=Readonly<{operation:string;label?:string;priority:string;wantedMegabytes:number;leastMegabytes:number;waitingSeconds:number;reason:string;programs:number|null;heldMegabytes:number|null;grantMegabytes:number|null;callerAlive:boolean|null}>;
export type PublishedWaitersV1=Readonly<{version:1;origin:string;atMs:number;count:number;wantedMegabytes:number;grantableMegabytes:number;measure:"footprint"|"resident"|null;programs:number|null;heldMegabytes:number|null;callerGone:number|null;longest:readonly PublishedWaiterRowV1[]}>;
type ProcessV1=Pick<HostProcessRowV1,"pid"|"ppid"|"kilobytes"|"name">;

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

/** 🧮️ The record of the waiting calls of one machine, the longest waiting first (ties by id); `rows` is the process table, `undefined` when it could not be read. Pure.
 * @see ./🐍️.py the independent reading
 * @see ./🔣️.json */
export function publishedWaitersV1(input:Readonly<{origin:string;waiters:readonly HostWaiterV1[];grants:readonly Pick<HostGrantV1,"pid"|"reservedMegabytes">[];evaluation:Pick<HostEvaluationV1,"headroomMegabytes">&Readonly<{decisions:readonly Pick<HostEvaluationV1["decisions"][number],"id"|"reason">[]}>;rows:readonly ProcessV1[]|undefined;measure:"footprint"|"resident";nowMs:number}>):PublishedWaitersV1{
 const table=input.rows===undefined||input.rows.length===0?undefined:new Map(input.rows.map(row=>[row.pid,row.kilobytes])),all=new Set<number>(),megabytes=(pids:ReadonlySet<number>):number=>Math.ceil([...pids].reduce((sum,pid)=>sum+(table?.get(pid)??0),0)/1024),reasons=new Map(input.evaluation.decisions.map(row=>[row.id,row.reason]));
 const calls=[...input.waiters].sort((left,right)=>left.arrivedAtMs-right.arrivedAtMs||(left.request.id<right.request.id?-1:left.request.id>right.request.id?1:0)).map(waiter=>{
  const {request}=waiter,label=publishedGrantLabelV1(request.label),held=table===undefined?undefined:waitingCallProgramsV1(input.rows!,waiter.pid);
  for(const pid of held?.pids??[])all.add(pid);
  return{operation:request.operation.slice(0,64),...label===undefined?{}:{label},priority:(request.priority??schema.unknown).slice(0,32),wantedMegabytes:Math.ceil(request.fixedMegabytes+request.perJobMegabytes*request.preferredJobs),leastMegabytes:Math.ceil(request.minimumMegabytes??request.fixedMegabytes+request.perJobMegabytes*request.minimumJobs),waitingSeconds:Math.max(0,Math.round((input.nowMs-waiter.arrivedAtMs)/1000)),reason:reasons.get(request.id)??schema.unknown,programs:held===undefined?null:held.pids.size,heldMegabytes:held===undefined?null:megabytes(held.pids),grantMegabytes:held===undefined?null:Math.round(input.grants.reduce((sum,grant)=>sum+(held.pids.has(grant.pid)||held.above.has(grant.pid)?grant.reservedMegabytes:0),0)),callerAlive:held===undefined?null:held.callerAlive} satisfies PublishedWaiterRowV1;
 });
 return Object.freeze({version:1,origin:input.origin,atMs:input.nowMs,count:calls.length,wantedMegabytes:calls.reduce((sum,row)=>sum+row.wantedMegabytes,0),grantableMegabytes:Math.max(0,Math.floor(input.evaluation.headroomMegabytes)),measure:table===undefined?null:input.measure,programs:table===undefined?null:all.size,heldMegabytes:table===undefined?null:megabytes(all),callerGone:table===undefined?null:calls.filter(row=>row.callerAlive===false).length,longest:calls.slice(0,schema.maximumRows)});
}

/** ✅️ The problems of a record against its schema and size bound; empty when it may be written. */
export function publishedWaitersProblemsV1(record:unknown):readonly string[]{
 return[...validateJsonSchemaSubset(schema.Record as never,record),...Buffer.byteLength(JSON.stringify(record))>schema.maximumBytes?["record too large"]:[]];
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

/** 🔁️ The record of this machine kept fresh without blocking the caller, as `createPublishedGrantsSourceV1` does it; the process table is read only while somebody waits, and the gate decides by its own rule over the same view. */
export function createPublishedWaitersSourceV1(input:Readonly<{origin:string;policy:HostCapacityPolicyV1;view:()=>Promise<Readonly<{host:HostSampleV1;grants:readonly HostGrantV1[];waiters:readonly HostWaiterV1[]}>>;rows?:()=>Promise<readonly ProcessV1[]>;footprint?:DarwinFootprintPortV1|null;now?:()=>number}>):Readonly<{latest():PublishedWaitersV1|undefined;refresh():Promise<void>}>{
 const now=input.now??Date.now,table=input.rows??(()=>readHostProcessRowsV1()),port=input.footprint===undefined?systemDarwinFootprintPortV1():input.footprint;
 let record:PublishedWaitersV1|undefined;
 const refresh=joinedReadV1(async():Promise<void>=>{
  const {host,grants,waiters}=await input.view(),read=waiters.length===0?[]:await table().catch(()=>undefined),at=now(),rows=read===undefined||port===null?read:chargedCallRowsV1(read,waiters,port);
  const next=publishedWaitersV1({origin:input.origin,waiters,grants,evaluation:evaluateHostCapacityV1(input.policy,withUnmanagedHostV1(host,grants),grants,waiters,at),rows,measure:port===null?"resident":"footprint",nowMs:at});
  if(publishedWaitersProblemsV1(next).length===0)record=next;
 });
 return Object.freeze({latest:()=>record,refresh});
}
