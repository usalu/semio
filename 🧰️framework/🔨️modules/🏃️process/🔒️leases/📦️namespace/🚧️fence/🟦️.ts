import {createHash} from "node:crypto";
import {closeSync,constants,fstatSync,fsyncSync,lstatSync,openSync,readSync} from "node:fs";
import {dirname,join} from "node:path";
import {publishFileDurablySyncV1,renameOverBusyFileSyncV1,syncDirectorySyncV1} from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireMaterializedPathV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const;
export type ResourceLeaseNamespaceFenceBindingV1=Readonly<{directory:string;partition:string}>;
export type ResourceLeaseNamespaceFenceRequestV1=Readonly<{version:1;kind:"begin"|"reopen";expectedRevision:number;transition:string}>;
export type ResourceLeaseNamespaceFenceRecordV1=Readonly<{version:1;partition:string;generation:string;revision:number;phase:"open"|"pending";transition:string}>;

const sha256=(value:string)=>createHash("sha256").update(value).digest("hex");
const physicalEntry=(path:string)=>lstatSync(path,{bigint:true,throwIfNoEntry:false});
const directoryIdentity=(path:string)=>{
 const row=physicalEntry(path);
 if(!row?.isDirectory()||row.isSymbolicLink())throw Error(protocol.refusals.physical);
 return [String(row.dev),String(row.ino)] as const;
};
const canonical=(path:string)=>{
 if(requireMaterializedPathV1(path)!==path||path.length>256)throw Error(protocol.refusals.physical);
 return path;
};

/** 🗃️ Resolves the canonical data directory of the named lease partition without opening storage. */
export function resourceLeaseNamespaceDataPathV1(partition:string):string{return canonical(join(canonical(partition),...protocol.namespaceSegments));}

function layout(binding:ResourceLeaseNamespaceFenceBindingV1){
 const directory=canonical(binding.directory),partition=canonical(binding.partition),namespace=resourceLeaseNamespaceDataPathV1(partition);
 const record=canonical(join(directory,protocol.recordPrefix+sha256(partition)+protocol.recordSuffix));
 return {directory,partition,namespace,record,temporary:canonical(record+protocol.pendingSuffix)};
}

function generation(paths:ReturnType<typeof layout>):string{
 const partition=directoryIdentity(paths.partition),volume=directoryIdentity(dirname(paths.namespace)),namespace=directoryIdentity(paths.namespace);
 if(volume[0]!==namespace[0])throw Error(protocol.refusals.physical);
 return sha256(JSON.stringify([partition,volume,namespace]));
}

const encoded=(record:ResourceLeaseNamespaceFenceRecordV1)=>Buffer.from(JSON.stringify({
 version:record.version,partition:record.partition,generation:record.generation,revision:record.revision,phase:record.phase,transition:record.transition,
})+"\n");
const sameRecord=(left:ResourceLeaseNamespaceFenceRecordV1,right:ResourceLeaseNamespaceFenceRecordV1)=>encoded(left).equals(encoded(right));

function readRecord(path:string,partition:string,sync=false):ResourceLeaseNamespaceFenceRecordV1|undefined{
 const before=physicalEntry(path);
 if(before===undefined)return undefined;
 if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(protocol.maximumRecordBytes))throw Error(protocol.refusals.record);
 const same=(row:typeof before)=>row.dev===before.dev&&row.ino===before.ino&&row.size===before.size&&row.mtimeNs===before.mtimeNs&&row.ctimeNs===before.ctimeNs&&row.nlink===1n;
 const descriptor=openSync(path,(sync?constants.O_RDWR:constants.O_RDONLY)|(constants.O_NOFOLLOW??0));
 try{
  if(!same(fstatSync(descriptor,{bigint:true})))throw Error(protocol.refusals.record);
  const bytes=Buffer.alloc(Number(before.size));
  for(let offset=0;offset<bytes.length;){
   const count=readSync(descriptor,bytes,offset,bytes.length-offset,offset);
   if(count===0)throw Error(protocol.refusals.record);
   offset+=count;
  }
  const after=physicalEntry(path);
  if(!after||!same(after)||!same(fstatSync(descriptor,{bigint:true})))throw Error(protocol.refusals.record);
  let value:unknown;
  try{value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));}catch(error){throw Error(protocol.refusals.record,{cause:error});}
  if(validateJsonSchemaSubset(schema.definitions.Record,value,schema).length)throw Error(protocol.refusals.record);
  const record=value as ResourceLeaseNamespaceFenceRecordV1;
  if(record.partition!==partition||!encoded(record).equals(bytes))throw Error(protocol.refusals.record);
  if(sync)fsyncSync(descriptor);
  return Object.freeze(record);
 }finally{closeSync(descriptor);}
}

/** 🚧️ Advises a caller to retry a canonical lease only after the pending transition is resolved. */
export class ResourceLeaseNamespacePendingErrorV1 extends Error{
 readonly partition:string;
 constructor(partition:string){super(protocol.refusals.pending);this.name="ResourceLeaseNamespacePendingError";this.partition=partition;}
}

/** 🚧️ Refuses fresh canonical admission during durable or interrupted namespace closure. */
export function requireResourceLeaseNamespaceOpenV1(binding:ResourceLeaseNamespaceFenceBindingV1):void{
 const paths=layout(binding);
 if(physicalEntry(paths.temporary)!==undefined)throw new ResourceLeaseNamespacePendingErrorV1(paths.partition);
 const current=readRecord(paths.record,paths.partition);
 if(current?.phase==="pending"||physicalEntry(paths.temporary)!==undefined)throw new ResourceLeaseNamespacePendingErrorV1(paths.partition);
 if(current&&current.generation!==generation(paths))throw Error(protocol.refusals.physical);
}

/** 🪝️ Rechecks the fence while the caller owns its exact backing guard and withdraws a raced admission. */
export async function acquireResourceLeaseNamespaceGuardV1<T extends {release():void}>(binding:ResourceLeaseNamespaceFenceBindingV1,acquire:()=>Promise<T>):Promise<T>{
 const requested=Object.freeze({...binding});
 requireResourceLeaseNamespaceOpenV1(requested);
 const guard=await acquire();
 try{requireResourceLeaseNamespaceOpenV1(requested);}catch(error){
  try{guard.release();}catch(closing){throw new AggregateError([error,closing],protocol.refusals.pending);}
  throw error;
 }
 return guard;
}

function decide(current:ResourceLeaseNamespaceFenceRecordV1|undefined,request:ResourceLeaseNamespaceFenceRequestV1,partition:string,physical:string):ResourceLeaseNamespaceFenceRecordV1{
 if(current&&current.generation!==physical)throw Error(protocol.refusals.physical);
 const phase=request.kind==="begin"?"pending":"open",revision=request.expectedRevision+1;
 if(current?.revision===revision&&current.transition===request.transition&&current.phase===phase)return current;
 if((current?.revision??0)!==request.expectedRevision)throw Error(protocol.refusals.conflict);
 if(request.kind==="begin"?current?.phase==="pending":current?.phase!=="pending"||current.transition!==request.transition)throw Error(protocol.refusals.conflict);
 return Object.freeze({version:1,partition,generation:physical,revision,phase,transition:request.transition});
}

/** 🔐️ Persists closing or same-generation reopening under the original machine-control writer. */
export function applyResourceLeaseNamespaceFenceV1(binding:ResourceLeaseNamespaceFenceBindingV1,request:ResourceLeaseNamespaceFenceRequestV1,proof:ResourceLeaseWriterProofV1,control:ResourceLeaseControl):ResourceLeaseNamespaceFenceRecordV1{
 const paths=layout(binding),resource=protocol.resourcePrefix+paths.partition,guard={directory:paths.directory,resource,path:resourceLeasePathV1(paths.directory,resource)};
 requireResourceLeaseWriterProofV1(proof,guard,control);
 const requested=Object.freeze({...request});
 if(validateJsonSchemaSubset(schema.definitions.Request,requested,schema).length)throw Error(protocol.refusals.conflict);
 const owner=directoryIdentity(paths.directory).join(":"),physical=generation(paths);
 const check=()=>{
  requireResourceLeaseWriterProofV1(proof,guard,control);
  if(directoryIdentity(paths.directory).join(":")!==owner||generation(paths)!==physical)throw Error(protocol.refusals.physical);
 };
 const current=readRecord(paths.record,paths.partition),next=decide(current,requested,paths.partition,physical);
 const temporary=readRecord(paths.temporary,paths.partition,true);
 check();
 if(temporary){
  if(!sameRecord(temporary,next))throw Error(protocol.refusals.conflict);
  renameOverBusyFileSyncV1(paths.temporary,paths.record);
  syncDirectorySyncV1(paths.directory);
 }else if(current!==next)publishFileDurablySyncV1(paths.temporary,paths.record,encoded(next));
 else syncDirectorySyncV1(paths.directory);
 check();
 return next;
}
