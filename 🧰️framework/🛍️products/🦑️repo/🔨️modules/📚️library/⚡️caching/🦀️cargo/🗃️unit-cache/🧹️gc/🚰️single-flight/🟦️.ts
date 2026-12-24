import {join} from "node:path";
import {collectNativeCargoV1,collectNativeOnceV1,NativeCargoUnsupportedV1,type NativeCargoRunV1,type NativeCollectedV1,type NativeReclaimRunV1} from "../🦀️native/🟦️.ts";
import {collectUnitStagesV1,measureVolumeV1} from "../🟦️.ts";

/** 🚰️ Collects the cache root `root` once, natively and single-flight: the unit hashes, incremental sessions, idle lanes and spill objects that no compile holds go, `running` when another collector holds the claim (one spawn bridge, with progress and cancellation, shared by the launch retry, the lane growth, the recovery, the sidecar and the operator command; the native owner holds every stage).
 * @see ../🦀️native/🟦️.ts
 * @see ../../../../../../🏃️process/🦀️cargo/🛤️native/🚰️gc-once/🦀️.rs */
export function collectGarbageNativeV1(root:string,capacityBytes:number,options:Parameters<typeof collectNativeOnceV1>[2]={}):Promise<Readonly<{running:true}|{running:false;applied:NativeCollectedV1}>>{
 return collectNativeOnceV1(root,capacityBytes,options);
}

/** 🛟️ Frees at least `needBytes` of the volume of `store` before a build's storage reservation would refuse, through the native single flight; answers the bytes the volume gained (`0` when another collector is at work, whose result the caller measures anyway). */
export async function reclaimUnitStorageNativeV1(store:string,needBytes:number,options:Parameters<typeof collectNativeOnceV1>[2]={}):Promise<number>{
 const before=measureVolumeV1(store,1),result=await collectNativeOnceV1(join(store,"u"),before.volumeBytes,{...options,demandBytes:needBytes});
 return result.running?0:Math.max(0,measureVolumeV1(store,1).freeBytes-before.freeBytes);
}

/** 🧺️ The unit storage collection of a fleet worker: the native single flight (a dry run: its estimate), and where the installed `repo` program does not support it, only the stages this side owns, told by `unsupported`. */
export async function fleetUnitStorageV1(store:string,needBytes:number,options:Readonly<{dryRun:boolean;signal?:AbortSignal;workspace?:string;estimate?:NativeCargoRunV1;reclaim?:NativeReclaimRunV1;stages?:(taken:number)=>Promise<number>}>):Promise<Readonly<{bytes:number;unsupported:boolean}>>{
 const{dryRun,signal}=options,workspace=options.workspace===undefined?{}:{workspace:options.workspace},stages=options.stages??(taken=>collectUnitStagesV1(store,needBytes,taken,dryRun,signal));
 try{
  if(!dryRun)return{bytes:await reclaimUnitStorageNativeV1(store,needBytes,{signal,run:options.reclaim,...workspace}),unsupported:false};
  const native=await collectNativeCargoV1(store,{dryRun,needBytes,signal,run:options.estimate,...workspace});
  return{bytes:await stages(native),unsupported:false};
 }catch(error){
  if(!(error instanceof NativeCargoUnsupportedV1))throw error;
  return{bytes:await stages(0),unsupported:true};
 }
}
