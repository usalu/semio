import{}from"node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{join}from"node:path";
import{nativeImageShardFoldV1,readNativeImageShardLedgerV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{repositoryCacheBudgetV1}from"../../../../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import{claimHeldV1}from"../../../../🔒️lock/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../🔏️key/🟦️.ts";
import{laneIdsV1,laneLiveV1,lanePathsV1,laneUsedMsV1,readLaneV1,workspaceKeyV1}from"../../../🟦️.ts";
import{ensureLaneImageV1,laneImagePathV1,laneImagePortsV1,relocateIdleHomeLanesV1}from"../../🧩️image/🟦️.ts";
import{laneDiskImageV1,laneOfWorkspaceV1,laneProjectedMinimumBytesV1}from"../🟦️.ts";

/** 🖼️ The disk image a command in `workspace` is about to grow, from the real lanes of the compiler cache of its partition (see `laneDiskImageV1`): `undefined` when the partition does not shard its image (the ledger then keys the command to the home image like before). Never raises. */
export function predictLaneDiskImageV1(workspace:string,nowMs:number=Date.now()):string|undefined{
 try{
  const partition=repositoryCacheBudgetV1(workspace).partitions.rust,directory=partition.directory,shards=nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory));
  if(partition.imageShards?.enabled!==true)return undefined;
  const root=join(directory,"m","u"),locks=join(root,UNIT_CACHE_POLICY_V1.layout.locks),paths=new Set([...shards.values()].map(record=>record.path)),place=workspaceKeyV1(workspace);
  return laneDiskImageV1({workspace:place,lanes:laneIdsV1(root).map(id=>({id,...readLaneV1(root,id)?.workspace===undefined?{}:{workspace:readLaneV1(root,id)!.workspace!},lastUsedMs:laneUsedMsV1(root,id),claimed:claimHeldV1(locks,"lane-"+id)||laneLiveV1(lanePathsV1(root,id),nowMs),inShard:paths.has(laneImagePathV1(id))}))});
 }catch{return undefined;}
}

const homeDirectoryV1=(workspace:string):string=>repositoryCacheBudgetV1(workspace).partitions.rust.directory;
/** 🏠️ The idle lane of `workspace` that still lives in the home image (the lane a command there is about to take), `undefined` when it has none, uses its own image or is held. Never raises. */
export function homeLaneOfWorkspaceV1(workspace:string,nowMs:number=Date.now()):string|undefined{
 try{
  const directory=homeDirectoryV1(workspace),shards=new Set([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).values()].map(record=>record.path)),root=join(directory,"m","u"),locks=join(root,UNIT_CACHE_POLICY_V1.layout.locks),place=workspaceKeyV1(workspace);
  const lane=laneOfWorkspaceV1(laneIdsV1(root).map(id=>({id,workspace:readLaneV1(root,id)?.workspace,lastUsedMs:laneUsedMsV1(root,id),claimed:claimHeldV1(locks,"lane-"+id)||laneLiveV1(lanePathsV1(root,id),nowMs)})),place);
  return lane===undefined||shards.has(laneImagePathV1(lane.id))?undefined:lane.id;
 }catch{return undefined;}
}
/** 🚚️ Relocates the home lane `lane` of `workspace` into its own image before the command that is about to take it waits on the home image for room that lane occupies (`laneHomeShortV1`): the lane is claimed, so its queued reservation never excludes it. Returns whether it moved. Never raises except for a cancellation. */
export async function relocateOwnHomeLaneV1(workspace:string,lane:string,options:Readonly<{signal?:AbortSignal;report?:(line:string)=>void}>={}):Promise<boolean>{
 try{
  const root=join(homeDirectoryV1(workspace),"m","u"),ports=await laneImagePortsV1(root,options.signal);
  const moved=await relocateIdleHomeLanesV1(root,ports,Date.now(),{own:lane,pressure:true,...options.signal===undefined?{}:{check:()=>options.signal!.throwIfAborted()},...options.report===undefined?{}:{report:options.report},language:"both"});
  return moved.includes(lane);
 }catch(error){options.signal?.throwIfAborted();return false;}
}

/** 🛟️ Relieves the home image of a cache store that fell below its low watermark before it runs out of space: collects stale units (lock-aware, never a unit a live process or a lease holds) for `needBytes`, then relocates idle home lanes into images of their own. Returns the bytes the image gained. Never raises except for a cancellation. */
export async function relieveHomeStoreV1(store:string,needBytes:number,signal?:AbortSignal):Promise<number>{
 try{
  const gc=await import("../../../../🧹️gc/🟦️.ts"),image=await import("../../🧩️image/🟦️.ts"),free=()=>{const row=nativeStatfsSyncV1(store);return Number(row.bavail)*row.bsize;},start=free();
  await gc.reclaimUnitStorageV1(store,needBytes,{...signal===undefined?{}:{signal}});
  if(free()-start<needBytes){const root=join(store,"u");await image.relocateIdleHomeLanesV1(root,await image.laneImagePortsV1(root,signal),Date.now(),{pressure:true,...signal===undefined?{}:{check:()=>signal.throwIfAborted()},report:line=>process.stderr.write(line+"\n"),language:"both"});}
  return Math.max(0,free()-start);
 }catch(error){signal?.throwIfAborted();return 0;}
}
/** 🛟️ `relieveHomeStoreV1` for the home image of a workspace's rust partition. */
export const relieveHomeImagePressureV1=(workspace:string,needBytes:number,signal?:AbortSignal):Promise<number>=>relieveHomeStoreV1(join(homeDirectoryV1(workspace),"m"),needBytes,signal);

/** 📏️ Grows the idle shard image of lane `lane` to a right size for `projectedBytes` of new growth before its command waits for room that cannot appear in a shard too small for it: the image is stretched (a fresh larger copy, see `ensureLaneImageV1`) while nothing holds it, so the command starts at once. Returns whether the image grew; false for a held, off or unchanged image. Never raises except for a cancellation. */
export async function growIdleShardForProjectionV1(workspace:string,lane:string,projectedBytes:number,signal?:AbortSignal):Promise<boolean>{
 try{
  const root=join(homeDirectoryV1(workspace),"m","u"),ports=await laneImagePortsV1(root,signal);
  if(ports===undefined)return false;
  const made=await ensureLaneImageV1(root,lane,ports,undefined,laneProjectedMinimumBytesV1({projectedBytes}),projectedBytes);
  return made.kind==="grown";
 }catch(error){signal?.throwIfAborted();return false;}
}
