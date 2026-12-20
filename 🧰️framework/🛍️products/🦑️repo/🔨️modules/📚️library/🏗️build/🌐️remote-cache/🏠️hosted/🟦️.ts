import {join} from "node:path";
import {createCasStoreV1,casRootV1} from "../../🗄️cas/🗃️store/🟦️.ts";
import {readRemoteCachePolicyV1} from "../🟦️.ts";
import {RemoteCacheDirectoryBusyV1,startRemoteCacheServerV1} from "../🖥️server/🟦️.ts";
import {startRemoteCacheSizingV1} from "../📏️sizing/🟦️.ts";
import type {RemoteCacheValidationV1} from "../🔬️action-result/🟦️.ts";

/** 🏠️ What the per-host graph service needs to carry the remote cache endpoint: the environment (tokens, store root), the service's own cancellation and a sink for refusals. */
export type HostedRemoteCacheOptionsV1=Readonly<{environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal;port?:number;onUnavailable?(reason:"busy"|"failed",detail:string):void}>;
/** 🏠️ The running endpoint inside the service. */
export type HostedRemoteCacheV1=Readonly<{url:string;stop():Promise<void>}>;

/** 🏠️ Starts the remote cache endpoint (protocol of `repo remote-cache serve`, blobs and Nx archives in the host store) as part of the per-host graph service: it lives and dies with the service, shares its process, memory bound and cancellation, and binds the policy's loopback address and port. Another holder of the port or of the cache directory means someone already serves it, which is reported as `busy` and is no error; nothing here ever throws into the service. The directory lies in the host store root, so every workspace of the user shares one cache. The index is read in the background (like the sidecar's cache): the service listens as soon as the persisted pins of the predecessor are held again, so a promotion's cold start never waits for the walk of the store. */
export async function startHostedRemoteCacheV1(options:HostedRemoteCacheOptionsV1):Promise<HostedRemoteCacheV1|undefined>{
 try{
  const all=readRemoteCachePolicyV1(),policy=all.server,names=policy.tokenEnvironment,root=casRootV1(options.environment),value=(name:string):string|undefined=>{const text=options.environment[name];return text===undefined||text===""?undefined:text;};
  const server=await startRemoteCacheServerV1({
   hostStore:createCasStoreV1({root}),directory:join(root,"remote-cache"),startupScan:"background",host:policy.host,port:options.port??policy.port,
   maximumBytes:policy.sizing.maximumBytes,maximumEntryBytes:Math.min(policy.maximumEntryBytes,Math.floor(policy.sizing.minimumBytes/2)),maximumAgeDays:policy.maximumAgeDays,
   defaultInstance:all.defaults.instance,instances:[all.defaults.instance],tokens:{read:value(names.read),write:value(names.write)},readOnly:policy.readOnly,
   validation:policy.actionResults as RemoteCacheValidationV1,maximumActionResultBytes:policy.maximumActionResultBytes,maintenanceSeconds:policy.maintenanceSeconds,blobSharePercent:policy.blobSharePercent,blobRoom:policy.blobRoom,retention:{minimumAgeMilliseconds:policy.retention.minimumAgeSeconds*1000,targetHours:policy.retention.targetHours,consistencyBatch:policy.retention.consistencyBatch,dropLogBytes:policy.retention.dropLogBytes,versionsPerSlot:policy.retention.versionsPerSlot},graph:policy.graph,graceMilliseconds:policy.graceSeconds*1000,signal:options.signal
  });
  startRemoteCacheSizingV1({store:server.store,directory:join(root,"remote-cache"),policy:policy.sizing,intervalMilliseconds:policy.maintenanceSeconds*1000,signal:options.signal});
  return Object.freeze({url:server.url,stop:()=>server.stop()});
 }catch(error){
  options.onUnavailable?.(error instanceof RemoteCacheDirectoryBusyV1||(error as NodeJS.ErrnoException).code==="EADDRINUSE"?"busy":"failed",String((error as Error).message??error));
  return undefined;
 }
}
