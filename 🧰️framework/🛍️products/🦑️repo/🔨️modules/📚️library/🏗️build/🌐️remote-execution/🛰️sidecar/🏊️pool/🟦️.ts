import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{statfsSync}from"node:fs";
import{cpus,hostname,loadavg}from"node:os";
import poolSchema from"./🧬️schema/🔣️.json"with{type:"json"};
import{join}from"node:path";
import{runOwnerPoolV1}from"../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs";
import{acquireOwnerPoolGuardV1}from"../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🔒️guard/🟦️.ts";
import{createOwnerPoolStatusV1}from"../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/📊️status/🟦️.ts";
import{OWNER_POOL_POLICY_V1 as P,ownerPoolIdleCoresV1,ownerPoolSizingV1,type OwnerPoolHostV1,type OwnerPoolTargetV1}from"../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts";
import{ownerPoolDemandMegabytesV1}from"../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🧮️lifecycle/🟦️.ts";
import{hostAskClaimV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🙋️asks/🟦️.ts";
import{hostFloorMegabytesV1,hostInstallTopV1,hostSpareTermsV1,orderHostWaitersV1,retainsHostReservationV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import{readRemoteExecutionHostViewV1,remoteExecutionCoordinatorV1,remoteExecutionOriginV1,type RemoteExecutionHostViewV1}from"../../🌡️load/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../🌡️host-capacity/🎛️control/🟦️.ts";
import{releaseBuildRunningV1,remoteDemandNamesV1,remoteDemandYieldsV1}from"../⏸️release-yield/🟦️.ts";
import type{RemoteExecutionSidecarContextV1}from"../🧰️shared/🟦️.ts";
import{graphRefreshesItselfV1}from"../🕸️graph/🔄️refresh/🟦️.ts";

/** 🏠️ Maps the host ledger into core and memory claims for pool sizing. Active retained grants contribute their full unspent commitment, and only that of a graph read says that the children feed it (`feedsRead`). Any other grant whose use nobody measured counts as unspent only while it is younger than `unmeasuredSpentAfterMilliseconds`. Forecasts use the authored farm share, and work funded inside a retained parent contributes no separate memory claim. While the scheduler wants this machine, `demandMegabytes` is claimed like the ask of a read, so the pool gives that room back. Waiting requests are listed one by one in the gate's service order (install requests are top, batch requests age into interactive). */
export function ownerPoolHostOfV1(view:RemoteExecutionHostViewV1,nowMs:number=Date.now(),demandMegabytes:number=0,named:boolean=false):OwnerPoolHostV1{
 const asked=hostAskClaimV1(view.asks??[]),claim=demandMegabytes>0?{megabytes:(asked?.megabytes??0)+demandMegabytes,alone:asked?.alone??false,...named?{named:true as const}:{}}:asked,host=view.host,active=view.grants.filter(grant=>grant.lentSinceMs===undefined);
 const aged=(waiter:RemoteExecutionHostViewV1["waiters"][number])=>nowMs-waiter.arrivedAtMs>=BUILD_HOST_CAPACITY_POLICY_V1.wait.agingMilliseconds;
 const queue=orderHostWaitersV1(hostInstallTopV1(view.waiters).map(waiter=>waiter.request.priority==="batch"&&aged(waiter)?{...waiter,request:{...waiter.request,priority:"interactive" as const}}:waiter),view.grants,aged);
 const waiting=queue.map(({request,arrivedAtMs})=>({megabytes:Math.ceil(request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes),waitedMilliseconds:request.label==="graph-farm"||request.priority==="lent"?0:Math.max(0,nowMs-arrivedAtMs),...request.priority==="top"?{top:true}:{}}));
 const retained=new Set(active.filter(retainsHostReservationV1).map(grant=>grant.id));
 let forecastMegabytes=0,retainedMegabytes=0,feedsRead=false;
 for(const grant of active){
  if(grant.holder!==undefined&&retained.has(grant.holder))continue;
  const unspent=grant.observedMegabytes==null&&!retained.has(grant.id)&&nowMs-grant.admittedAtMs>=poolSchema.policy.unmeasuredSpentAfterMilliseconds?0:Math.max(0,grant.reservedMegabytes-(grant.observedMegabytes??0));
  if(retained.has(grant.id)){retainedMegabytes+=unspent;feedsRead||=grant.operation==="graph-plan"&&unspent>0;}
  else forecastMegabytes+=unspent*(grant.label==="graph-farm"?P.farmUnrealizedShareBasisPoints/10000:1);
 }
 return{cores:Math.max(1,host.cores),totalMegabytes:host.totalMegabytes,availableMegabytes:host.availableMegabytes,pressure:host.pressure as OwnerPoolHostV1["pressure"],load:host.load,swapOutMegabytesPerSecond:host.swapOutMegabytesPerSecond,foreground:{cpu:active.reduce((sum,grant)=>sum+grant.cpu,0),unrealizedMegabytes:Math.floor(forecastMegabytes),...retainedMegabytes>0?{retainedUnrealizedMegabytes:retainedMegabytes}:{},...feedsRead?{feedsRead:true as const}:{},waiting,...(claim===undefined?{}:{ask:claim})}};
}

/** 💽️ Whether the volume of `root` has the free space a child of the pool needs beside the machine's own work; an unreadable volume says no more than before and allows it. */
export function ownerPoolDiskAllowsV1(root:string,free:(root:string)=>number=path=>{const disk=statfsSync(path);return disk.bavail*disk.bsize;}):boolean{try{return free(root)>=poolSchema.policy.minimumFreeDiskBytes;}catch{return true;}}

/** 🛌️ Whether this machine leaves the waves to the others because its checkout holds work the fleet does not have; a policy without a list lets nobody rest, so the program runs beside either text of the policy while files arrive in any order.
 * @see ./🧬️schema/🔣️.json `restingOrigins` */
export const ownerPoolRestsV1=(origin:string,policy:Readonly<{restingOrigins?:readonly string[]}>=poolSchema.policy):boolean=>(policy.restingOrigins??[]).includes(origin);

/** 🚋️ Whether the machine is too crowded for any child by its load of the last five minutes; a policy without the figure crowds nobody, as above.
 * @see ./🧬️schema/🔣️.json */
export const ownerPoolCrowdedV1=(load:number,cores:number,policy:Readonly<{crowdedLoadPerCore?:number}>=poolSchema.policy):boolean=>load/Math.max(1,cores)>(policy.crowdedLoadPerCore??Infinity);

/** ⏸️ The target of the owner pool: no child while a release build runs on the machine or its disk is short (the warm-up yields, `reason: "yielding"`), else the sized target. */
export function ownerPoolTargetV1(sized:()=>OwnerPoolTargetV1,yielding:boolean):OwnerPoolTargetV1{
 return yielding?Object.freeze<OwnerPoolTargetV1>({children:0,reason:"yielding"}):sized();
}

/** 🏊️ Runs the owner puller of this machine until the signal aborts: one pool process per machine (a pid file; an old process that is still alive is waited for and, when it stays, this one does not pull), at a low priority, with the cache the fleet announces (the explicit overrides of the cache are dropped, as for the graph server), as the supervisor of child processes: it runs as many children (one process, one owner at a time) as the cores and the free memory of the machine allow after its own work (`ownerPoolTargetV1` on the host view of the capacity gate: its grants book cores and untouched reservations, a waiting request keeps a share of the cores free, one child always runs unless the pressure is critical), and a child returns its memory to the system by ending itself when it passed its limit. Joins every wave of the owner pool that another machine publishes. Without a wave to work the server starts a whole read to publish one only while the declared switch lets whole reads start by themselves. */
export async function runPool(context:RemoteExecutionSidecarContextV1,ports:Readonly<{run?:typeof runOwnerPoolV1;load?:()=>number;host?:()=>string;refreshesItself?:()=>boolean}>={}):Promise<void>{
 const environment={...context.environment} as Record<string,string|undefined>;
 for(const name of["SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_ACCESS","SEMIO_REMOTE_CACHE_INSTANCE","SEMIO_REMOTE_CACHE_TOKEN","SEMIO_FLEET_CACHE_ENDPOINT"])delete environment[name];
 const origin=remoteExecutionOriginV1(context.root,context.environment),status=createOwnerPoolStatusV1({store:context.environment.SEMIO_FLEET_STORE_ROOT,origin,role:"puller"});
 const guard=await acquireOwnerPoolGuardV1({root:context.root,say:pid=>{context.write(`owner pool: another pool process of this machine (pid ${pid}) is alive, waiting for it / ein anderer Pool-Prozess dieser Maschine (pid ${pid}) lebt, warte auf ihn`);}});
 if(!guard.acquired){status.update({state:"idle",siblings:1,lastError:`another pool process (pid ${guard.sibling}) is alive / ein anderer Pool-Prozess (pid ${guard.sibling}) lebt`});status.flush();return;}
let sampled=cpus();
 const capacity=async(input:Readonly<{children:number;childMegabytes:number}>):Promise<OwnerPoolTargetV1>=>{
  if(ownerPoolRestsV1(origin))return Object.freeze<OwnerPoolTargetV1>({children:0,reason:"yielding"});
  if(ownerPoolCrowdedV1((ports.load??(()=>loadavg()[1]??0))(),cpus().length))return Object.freeze<OwnerPoolTargetV1>({children:0,reason:"yielding"});
  const now=cpus(),idleCores=ownerPoolIdleCoresV1(sampled,now);
  sampled=now;
  const named=remoteDemandNamesV1(context.root,"owner-pool"),view=await readRemoteExecutionHostViewV1(context.environment),demand=remoteDemandYieldsV1(context.root,"owner-pool")?ownerPoolDemandMegabytesV1({totalMegabytes:view.host.totalMegabytes,gateFloorMegabytes:hostFloorMegabytesV1(BUILD_HOST_CAPACITY_POLICY_V1,view.host),chargeMegabytes:hostSpareTermsV1(BUILD_HOST_CAPACITY_POLICY_V1,view.host,view.grants).chargeMegabytes,named}):0;
  const host=ownerPoolHostOfV1(view,Date.now(),demand,named);
  return ownerPoolTargetV1(()=>ownerPoolSizingV1({host:{...host,idleCores},...input}),releaseBuildRunningV1()||!ownerPoolDiskAllowsV1(context.root));
 };
 const server=remoteExecutionCoordinatorV1(origin);
 let revision:string|undefined;
 if(server){try{revision=((await import("../../../👁️observation/🟨️.mjs")) as {projectRecordKeyTextV1(key:null):string}).projectRecordKeyTextV1(null);}catch{}}
 const steerDirectory=machinePathV1(context.root,".cache","f","graph-server"),starved=server&&(ports.refreshesItself??graphRefreshesItselfV1)()?(async():Promise<void>=>{
  const graph=await import("../🕸️graph/🟦️.ts"),read=await import("../🕸️graph/🔭️read/🟦️.ts");
  if(read.liveGraphReadV1(steerDirectory)!==undefined)return;
  const readEnvironment=graph.graphExchangeEnvironmentV1({...context.environment,SEMIO_WORKSPACE_ROOT:context.root});
  context.write("owner pool: no wave of this record revision is published, the server starts a read to publish one / keine Welle dieser Record-Revision ist veröffentlicht, der Server startet einen Lesevorgang, um eine zu veröffentlichen");
  void graph.inferGraphReadV1({command:graph.graphServerCommandV1(readEnvironment),cwd:context.root,environment:readEnvironment,reason:"refresh",signal:context.signal,language:"en",directory:steerDirectory,steerDirectory,say:context.write}).catch(()=>undefined);
 }):undefined;
 try{
  await (ports.run??runOwnerPoolV1)({root:context.root,environment,signal:context.signal,say:context.write,work:context.work,capacity,siblings:guard.sibling===undefined?0:1,status,revision,starved,...server?{ownHost:(ports.host??hostname)()}:{}});
 }finally{guard.release();}
}
