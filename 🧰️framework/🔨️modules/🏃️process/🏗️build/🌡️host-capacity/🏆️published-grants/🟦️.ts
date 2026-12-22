import schema from "./🔣️.json" with {type:"json"};
import {hostChargeViewV1,type HostCapacityPolicyV1,type HostGrantV1,type HostSampleV1} from "../📏️decision/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 🏆️ One listed grant: what it runs for, its class, what the gate charges now, what it reserved at admission, what its tree holds (`null` while unobserved), its age and whether its holder lives. */
export type PublishedGrantRowV1=Readonly<{operation:string;label?:string;priority:string;bookedMegabytes:number;reservedMegabytes:number;observedMegabytes:number|null;ageSeconds:number;ownerAlive:boolean}>;
export type PublishedGrantsV1=Readonly<{version:1;origin:string;atMs:number;count:number;bookedMegabytes:number;reservedMegabytes:number;top:readonly PublishedGrantRowV1[]}>;

/** 📁️ The name of the file beside `memory.json`. */
export const PUBLISHED_GRANTS_FILE_V1=schema.file;

const labelPattern=new RegExp(schema.labelPattern,"u");

/** 🏷️ The label of a grant when it is safe to show (one token without arguments), else nothing: a label that carries a command line is never published. Pure. */
export const publishedGrantLabelV1=(label:string|undefined):string|undefined=>label!==undefined&&label.length<=schema.labelMaximumCharacters&&labelPattern.test(label)?label:undefined;

/** 🧮️ The record of the grants of one machine: each grant is booked what the gate charges it (`hostChargeViewV1`, the figure the decision subtracts), the largest `maximumRows` by that figure are listed (ties by id). Pure apart from `alive`.
 * @see ./🐍️.py the independent reading of the row rules
 * @see ./🔣️.json */
export function publishedGrantsV1(input:Readonly<{origin:string;policy:HostCapacityPolicyV1;host:HostSampleV1;grants:readonly HostGrantV1[];nowMs:number;alive:(pid:number)=>boolean}>):PublishedGrantsV1{
 const view=hostChargeViewV1(input.policy,input.host,input.grants,input.nowMs),rows=input.grants.map(grant=>({grant,booked:Math.round(view.committedOf(grant))}));
 rows.sort((left,right)=>right.booked-left.booked||(left.grant.id<right.grant.id?-1:left.grant.id>right.grant.id?1:0));
 return Object.freeze({version:1,origin:input.origin,atMs:input.nowMs,count:rows.length,bookedMegabytes:rows.reduce((sum,row)=>sum+row.booked,0),reservedMegabytes:input.grants.reduce((sum,grant)=>sum+Math.round(grant.reservedMegabytes),0),top:rows.slice(0,schema.maximumRows).map(({grant,booked}):PublishedGrantRowV1=>{
  const label=publishedGrantLabelV1(grant.label);
  return {operation:grant.operation.slice(0,64),...label===undefined?{}:{label},priority:(grant.priority??schema.unknown).slice(0,32),bookedMegabytes:booked,reservedMegabytes:Math.round(grant.reservedMegabytes),observedMegabytes:grant.observedMegabytes===null?null:Math.round(grant.observedMegabytes),ageSeconds:Math.max(0,Math.round((input.nowMs-grant.admittedAtMs)/1000)),ownerAlive:input.alive(grant.pid)};
 })});
}

/** ✅️ The problems of a record against its schema and size bound; empty when it may be written. */
export function publishedGrantsProblemsV1(record:unknown):readonly string[]{
 const text=JSON.stringify(record);
 return[...validateJsonSchemaSubset(schema.Record as never,record),...text.length>schema.maximumBytes?["record too large"]:[]];
}

/** 🔁️ The record of this machine kept fresh without blocking the caller: `refresh` reads the view (the gate ledger and the host sample) and rebuilds the record, `latest` answers the last good one (`undefined` before the first read and after a failed read of a record that never succeeded). A synchronous tick of a sidecar asks `latest` and starts `refresh`, so a slow ledger read never delays it. Overlapping refreshes are joined.
 * @see ./🔣️.json */
export function createPublishedGrantsSourceV1(input:Readonly<{origin:string;policy:HostCapacityPolicyV1;view:()=>Promise<Readonly<{host:HostSampleV1;grants:readonly HostGrantV1[]}>>;now?:()=>number;alive?:(pid:number)=>boolean}>):Readonly<{latest():PublishedGrantsV1|undefined;refresh():Promise<void>}>{
 const now=input.now??Date.now,alive=input.alive??(pid=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}});
 let record:PublishedGrantsV1|undefined,running:Promise<void>|undefined;
 const read=async():Promise<void>=>{
  const view=await input.view(),next=publishedGrantsV1({origin:input.origin,policy:input.policy,host:view.host,grants:view.grants,nowMs:now(),alive});
  if(publishedGrantsProblemsV1(next).length===0)record=next;
 };
 return Object.freeze({latest:()=>record,refresh:()=>running??(running=read().finally(()=>{running=undefined;}))});
}
