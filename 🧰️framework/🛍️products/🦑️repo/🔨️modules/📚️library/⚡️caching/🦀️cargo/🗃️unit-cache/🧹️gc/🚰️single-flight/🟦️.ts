import {join} from "node:path";
import {collectNativeOnceV1,type NativeCollectedV1} from "../🦀️native/🟦️.ts";
import {gcCapacityBytesV1,measureVolumeV1} from "../🟦️.ts";

/** 🚰️ Collects the cache root `root` once, natively and single-flight: the unit hashes, incremental sessions, idle lanes, spill objects and lane images that no compile holds go, `running` when another collector holds the claim (one spawn bridge, with progress and cancellation, shared by the launch retry, the lane growth, the recovery, the sidecar and the operator command; the native owner holds every stage).
 * @see ../🦀️native/🟦️.ts
 * @see ../../../../../../🏃️process/🦀️cargo/🛤️native/🚰️gc-once/🦀️.rs */
export function collectGarbageNativeV1(root:string,capacityBytes:number,options:Parameters<typeof collectNativeOnceV1>[2]={}):Promise<Readonly<{running:true}|{running:false;applied:NativeCollectedV1}>>{
 return collectNativeOnceV1(root,gcCapacityBytesV1(root,capacityBytes),options);
}

/** 🛟️ Frees at least `needBytes` of the image of `store` before a build's storage reservation would refuse, through the native single flight; answers the bytes the volume gained (`0` when another collector is at work, whose result the caller measures anyway). */
export async function reclaimUnitStorageNativeV1(store:string,needBytes:number,options:Parameters<typeof collectNativeOnceV1>[2]={}):Promise<number>{
 const before=measureVolumeV1(store,1),result=await collectNativeOnceV1(join(store,"u"),before.volumeBytes,{...options,demandBytes:needBytes});
 return result.running?0:Math.max(0,measureVolumeV1(store,1).freeBytes-before.freeBytes);
}
