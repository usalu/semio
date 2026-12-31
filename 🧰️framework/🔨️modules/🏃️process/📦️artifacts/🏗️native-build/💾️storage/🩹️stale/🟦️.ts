import{mountsBelowV1,mountStateV1,readMountTableSyncV1,type MountTableV1}from"../../../../🗻️mount-table/🟦️.ts";
import{existsSync,lstatSync,rmSync,unlinkSync}from"node:fs";
import{isAbsolute,join,relative,resolve,sep}from"node:path";
import{nativeStorageForceDetachV1,nativeStorageMountPointsV1}from"../🔌️backends/📋️contract/🟦️.ts";
import"../🔌️backends/🧩️builtin/🟦️.ts";

/** 🔌️ What retiring a stale generation asks of the host: the mounted images and the detach of one. */
export type NativeStorageStalePortV1=Readonly<{mountTable():MountTableV1;mountPoints():readonly string[];detach(mountPoint:string):void}>;
/** 📋️ The top-level entries below the storage root that the stale journal describes (nested namespaces and the images below them). */
export type NativeStorageStalePlanV1=Readonly<{targets:readonly string[]}>;

/** 🔎️ True only for the journal projection refusal: every line was read, one event violates the current schema. Incomplete, oversized or changed journals stay refusals. */
export function isUnreadableNativeStorageJournalErrorV1(error:unknown):boolean{
 return error instanceof Error&&/ unreadable: /u.test(error.message)&&error.cause instanceof Error&&/^Native storage journal line [0-9]+ refused/u.test(error.cause.message);
}
const directoriesOf=(event:unknown):readonly string[]=>{
 const row=event as{allocation?:{child?:{directory?:unknown}};namespace?:{directory?:unknown};child?:{directory?:unknown}};
 return[row.allocation?.child?.directory,row.namespace?.directory,row.child?.directory].filter((value):value is string=>typeof value==="string");
};
/** 🧭️ Reads the stale journal leniently, line by line, without converting anything: it is recognised only when every line is a JSON object with a string `type`; it plans the first path segment below `root` of every recorded directory, never the root and never anything outside it. */
export function planStaleNativeStorageRetirementV1(root:string,text:string):NativeStorageStalePlanV1|undefined{
 const base=resolve(root),targets=new Set<string>();
 if(!text.endsWith("\n"))return undefined;
 for(const line of text.slice(0,-1).split("\n")){
  let event:unknown;try{event=JSON.parse(line);}catch{return undefined;}
  if(!event||typeof event!=="object"||Array.isArray(event)||typeof(event as{type?:unknown}).type!=="string")return undefined;
  for(const directory of directoriesOf(event)){const rel=relative(base,resolve(directory));if(!rel||rel===".."||rel.startsWith(".."+sep)||isAbsolute(rel))continue;targets.add(join(base,rel.split(sep)[0]!));}
 }
 return Object.freeze({targets:Object.freeze([...targets].sort())});
}
/** 🗑️ Retires the stale generation: detaches every image mounted at or below a planned entry (deepest first), refuses while one stays attached, removes the entries and finally the journal, so a fresh journal starts. Nothing is converted. */
export async function retireStaleNativeStorageV1(root:string,journal:string,plan:NativeStorageStalePlanV1,port:NativeStorageStalePortV1):Promise<void>{
 for(const target of plan.targets){
  if(!existsSync(target)&&!lstatSafe(target))continue;
  const below=()=>port.mountPoints().filter(point=>point===target||point.startsWith(target+sep)).sort((a,b)=>b.length-a.length);
  for(const point of below())port.detach(point);
  if(below().length)throw Error("Stale Native storage image still attached: "+target);
  const table=port.mountTable(),own=mountStateV1(table,target),inside=mountsBelowV1(table,target);
  if(own.kind!=="not-mounted"||inside.kind!=="listed"||inside.paths.length>0)throw Error("Stale Native storage namespace kept, a volume may be mounted below it: "+target+(table.kind==="unknown"?" ("+table.reason+")":""));
  rmSync(target,{recursive:true,force:true});
 }
 try{unlinkSync(journal);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
}
const lstatSafe=(path:string)=>{try{return lstatSync(path);}catch{return undefined;}};
/** 💻️ The host adapter: the mount table and the forced detach of whichever backend keeps the volume mounted. */
export const systemNativeStorageStalePortV1:NativeStorageStalePortV1=Object.freeze({mountPoints:nativeStorageMountPointsV1,detach:nativeStorageForceDetachV1,mountTable:()=>readMountTableSyncV1()});
