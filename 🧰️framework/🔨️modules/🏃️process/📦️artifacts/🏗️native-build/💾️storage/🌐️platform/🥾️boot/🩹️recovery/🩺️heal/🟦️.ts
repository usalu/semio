import{existsSync}from"node:fs";
import{dirname,join}from"node:path";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../🔒️leases/🟦️.ts";
import{healNativeBootV1,nativeBootLedgerPathV1,recoverNativeBootV1,type NativeBootProgressV1,type NativeBootResultV1}from"../🟦️.ts";
import{createNativeBootFsPortV1,createNativeBootLeaseEffectsV1}from"../🧯️act/🟦️.ts";
import{readNativeBootClockV1}from"../🕰️clock/🟦️.ts";
import type{NativeBootClockV1,NativeBootTargetV1}from"../📡️observe/🟦️.ts";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
const protocol=schema.definitions.Protocol.const;

/** 🔌️ Supplies the host boot clock recovery needs. */
export type NativeBootHostV1=Readonly<{clock():Promise<NativeBootClockV1>}>;

/** 🔗️ Binds the boot clock to one issued resource control. */
export function nativeBootHostV1(control:ResourceLeaseControl,leaseDirectory:string):NativeBootHostV1{return Object.freeze({clock:()=>readNativeBootClockV1(control,leaseDirectory)});}

/** 🏷️ Places every recovery ledger beside, never inside, the partition tree: `<cache>/b/c` leases give `<cache>/boot-recovery`. */
export function nativeBootLedgerDirectoryV1(leaseDirectory:string):string{return join(dirname(dirname(leaseDirectory)),"boot-recovery");}

const publisher=(control:ResourceLeaseControl,onProgress?:(event:NativeBootProgressV1)=>void)=>{
 const started=Date.now();
 return(event:NativeBootProgressV1):void=>{onProgress?.(event);void Promise.resolve(control.publish({resource:`boot-recovery:${event.stage}:${event.done}/${event.total}${event.target?":"+event.target.slice(-48):""}`,mode:"exclusive",elapsedMs:Date.now()-started})).catch(()=>{});};
};

/** 🚧️ Tells whether a partition directory still holds publication metadata of a publisher that ended; a live publisher holds the exclusive image lease, so a reader holding the shared lease sees only abandoned metadata. */
export function nativePartitionPublicationPendingV1(directory:string):boolean{return existsSync(join(directory,protocol.publication.directory));}

/** 🩺️ Settles abandoned publication residue of one partition under the exclusive image lease the caller already holds; residue that is not provably abandoned is refused with its reason. */
export async function settleNativePartitionPublicationV1(input:Readonly<{directory:string;leaseDirectory:string;control:ResourceLeaseControl;host?:NativeBootHostV1;onProgress?:(event:NativeBootProgressV1)=>void}>):Promise<void>{
 const{directory,leaseDirectory,control}=input,clock=await(input.host??nativeBootHostV1(control,leaseDirectory)).clock(),ledgerPath=nativeBootLedgerPathV1(nativeBootLedgerDirectoryV1(leaseDirectory),directory);
 const targets:readonly NativeBootTargetV1[]=[{kind:"publication",scope:"partition",root:directory,writerFree:()=>true}];
 const port=createNativeBootFsPortV1({clock,targets,effects:createNativeBootLeaseEffectsV1({directories:new Map(),control})});
 const result=await recoverNativeBootV1({port,ledgerPath,now:Date.now,signal:control.signal,onProgress:publisher(control,input.onProgress)});
 if(result.refused.length)throw Error(`Boot recovery retained publication residue of ${directory}: ${result.refused.map(row=>row.reason).join(", ")}`);
}

/** 🧹️ Retires dead-boot queue tickets, their claims and stale build-server files once per boot; it needs no partition authority because every effect carries its own kernel proof. */
export async function healNativeToolStateBootV1(input:Readonly<{leaseDirectory:string;control:ResourceLeaseControl;host?:NativeBootHostV1;servers:readonly Readonly<{scope:string;root:string;paths:readonly string[]}>[];onProgress?:(event:NativeBootProgressV1)=>void}>):Promise<"healthy"|NativeBootResultV1>{
 const{leaseDirectory,control}=input,clock=await(input.host??nativeBootHostV1(control,leaseDirectory)).clock(),ledgerPath=nativeBootLedgerPathV1(nativeBootLedgerDirectoryV1(leaseDirectory),leaseDirectory);
 const targets:NativeBootTargetV1[]=[{kind:"lease-catalog",scope:"leases",directory:leaseDirectory},...input.servers.map(row=>({kind:"server" as const,...row}))];
 const port=createNativeBootFsPortV1({clock,targets,effects:createNativeBootLeaseEffectsV1({directories:new Map([["leases",leaseDirectory]]),control})});
 return healNativeBootV1({ledgerPath,bootSession:clock.bootSession,residue:()=>false,recover:()=>recoverNativeBootV1({port,ledgerPath,now:Date.now,signal:control.signal,onProgress:publisher(control,input.onProgress)})});
}

const processed=new Map<string,Promise<void>>();

/** 🛡️ Recovers once per process what a reboot, crash or killed run left in the lease catalog; failures are reported through progress and never block the caller, cancellation always propagates. */
export function healNativeProcessBootV1(input:Readonly<{leaseDirectory:string;control:ResourceLeaseControl;host?:NativeBootHostV1;servers?:readonly Readonly<{scope:string;root:string;paths:readonly string[]}>[];onProgress?:(event:NativeBootProgressV1)=>void}>):Promise<void>{
 const{leaseDirectory,control}=input,existing=processed.get(leaseDirectory);if(existing)return existing;
 const work=(async()=>{
  try{
   checkResourceLeaseControl(control);
   const host=input.host??nativeBootHostV1(control,leaseDirectory);
   await healNativeToolStateBootV1({leaseDirectory,control,host,servers:input.servers??[],...(input.onProgress?{onProgress:input.onProgress}:{})});
  }catch(error){
   if(control.signal.aborted)throw error;
   void Promise.resolve(control.publish({resource:"boot-recovery:failed:"+String((error as Error)?.message??error).slice(0,64),mode:"exclusive",elapsedMs:0})).catch(()=>{});
  }
 })();
 processed.set(leaseDirectory,work);work.catch(()=>processed.delete(leaseDirectory));return work;
}
