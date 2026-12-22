import{existsSync,readFileSync}from"node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{dirname,join}from"node:path";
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

/** 🧱️ Why a cache root has no lane image to grow: a root inside a fixed funded compiler image (`<image>/m/u` beside the `image.json` of its funding) lives in a child image the storage journal cannot regrow (it regrows only artifact-publication allocations), so the detail names its fixed size and the way out instead of a bare "no lane image". Pure apart from reading that file; never raises.
 * @see ../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts (`regrowNativeStorageAllocationV1`) */
export function noLaneImageDetailV1(root:string,exists:(path:string)=>boolean=existsSync,read:(path:string)=>string=path=>readFileSync(path,"utf8")):string{
 try{
  const file=join(dirname(dirname(root)),"image.json");
  if(exists(file)){const bytes=(JSON.parse(read(file)) as {filesystemBytes?:unknown}).filesystemBytes;if(typeof bytes==="number"&&Number.isFinite(bytes)&&bytes>0){const size=Math.round(bytes/1048576);return`the compiler image is a fixed funded child of ${size} MiB that cannot be regrown in place (the storage journal regrows only artifact-publication allocations); a larger compiler image has to be funded anew while it is idle / das Compiler-Image ist ein festes finanziertes Kind-Image mit ${size} MiB, das nicht an Ort und Stelle vergrößert werden kann (das Speicherjournal vergrößert nur Artefakt-Veröffentlichungen); ein größeres Compiler-Image muss im Leerlauf neu finanziert werden`;}}
 }catch{}
 return"no lane image / kein Lane-Image";
}

/** 📈️ Stretches the shard image of lane `lane` of the unit cache `root` that holds it so the lane has `minimumFreeBytes` free (see `ensureLaneImageV1`, which grows an existing image the plan admits against the host keep and the commitment budget while no other process holds it): whether the image grew and, when it did not, the reason the lifecycle gave (`busy`, `at-cap`, `host-short`, ...). Never raises except for a cancellation.
 * @see ../../🧩️image/🟦️.ts */
export async function growLaneImageV1(root:string,lane:string,minimumFreeBytes:number|undefined,signal?:AbortSignal):Promise<Readonly<{grown:boolean;detail:string}>>{
 try{
  const ports=await laneImagePortsV1(root,signal);
  if(ports===undefined)return{grown:false,detail:noLaneImageDetailV1(root)};
  const made=await ensureLaneImageV1(root,lane,ports,undefined,minimumFreeBytes);
  return{grown:made.kind==="grown",detail:made.detail??made.kind};
 }catch(error){signal?.throwIfAborted();return{grown:false,detail:String((error as Error)?.message??error).slice(0,300)};}
}

/** 📏️ Grows the idle shard image of lane `lane` to a right size for `projectedBytes` of new growth before its command waits for room that cannot appear in a shard too small for it: the image is stretched (a fresh larger copy, see `ensureLaneImageV1`) while nothing holds it, so the command starts at once. Returns whether the image grew; false for a held, off or unchanged image. Never raises except for a cancellation. */
export async function growIdleShardForProjectionV1(workspace:string,lane:string,projectedBytes:number,signal?:AbortSignal):Promise<boolean>{
 return(await growLaneImageV1(join(homeDirectoryV1(workspace),"m","u"),lane,laneProjectedMinimumBytesV1({projectedBytes}),signal)).grown;
}
