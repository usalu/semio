import unitCacheSchema from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json" with {type:"json"};
import {homedir,networkInterfaces,tmpdir} from "node:os";
import {join} from "node:path";
import {fleetGroupViewV1,fleetNetworkV1,publishFleetCacheFactsV1} from "../../../🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts";
import {fleetBindHostV1} from "../../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts";
import {serverNetworksV1} from "../../../../../🤝️shared-worktree/🗺️topology/🌐️networks/🟦️.ts";
import {createFleetPeerReadThroughV1,directPeerTransportV1,fleetPeerEndpointsV1,relayedPeerTransportV1,servePeerExchangeV1,FLEET_HOP_HEADER_V1,type FleetPeerTransportV1} from "../../../🌐️remote-cache/🧭️peers/🟦️.ts";
import {readLocalFleetCacheFactsV1} from "../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {createSealedFetchV1} from "../../../🌐️remote-cache/🔐️sealed/🟦️.ts";
import {fleetInterfaceAddressV1,fleetPeerAllowedV1,fleetSignedFetchV1,loadFleetSignerV1,readFleetMachineV1,readFleetOriginKeyV1,syncFleetIdentityV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {remoteCacheServedHomeV1} from "../../../🌐️remote-cache/⌨️command/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import {createUnitRetirementScheduleV1,runBuildCacheReclaimV1} from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🗓️schedule/🟦️.ts";
import {CAS_ADMISSION_V1} from "../../../🗄️cas/⚖️budget/🟦️.ts";
import type {CasCollectionV1,CasUsageHintV1} from "../../../🗄️cas/🧹️collector/🟦️.ts";
import {createRealFleetCollectPickupV1} from "../../../🧺️fleet-collect/🔌️real/🟦️.ts";
import {liveFleetCollectEntryV1} from "../../../🧺️fleet-collect/🔌️real/🟦️.ts";
import {cacheMaintenanceCollectSpecV1,runCacheMaintenanceV1,CACHE_MAINTENANCE_POLICY_V1,type CacheMaintenanceSpecV1} from "./🧒️maintenance/🟦️.ts";
import {takeUpCacheCollectionV1} from "./🔁️take-up/🟦️.ts";
import {remoteCacheServerHolderV1} from "../../../🌐️remote-cache/🧹️collector/🟦️.ts";
import {createCasGuardV1,type CasGuardPortsV1} from "../../../🗄️cas/🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🗄️cas/🧬️schema/🟦️.ts";
import {readRemoteCachePolicyV1} from "../../../🌐️remote-cache/🟦️.ts";
import {RemoteCacheDirectoryBusyV1,startRemoteCacheServerV1} from "../../../🌐️remote-cache/🖥️server/🟦️.ts";
import {remoteCacheSizingTextV1,startRemoteCacheSizingV1} from "../../../🌐️remote-cache/📏️sizing/🟦️.ts";
import {ensureProductsImageAttachedV1} from "./🧷️products-image/🟦️.ts";
import {sidecarRestartPolicyForV1,sidecarRestartTextV1} from "../🟦️.ts";
import {cacheStatusMetricsSourcesV1,startFleetScopeMetricsV1} from "../📈️metrics/🟦️.ts";
import {createActivityWakeV1,sidecarHandsOverV1,settleSidecarSuccessorV1,createLoopLagWatchV1,createStallProfilerV1,type RemoteExecutionSidecarContextV1,sleep} from "../🧰️shared/🟦️.ts";
import {readdirSync,renameSync,writeFileSync} from "node:fs";
import {sidecarFileEventGateV1,sidecarWriteEventsV1} from "../📉️file-events/🟦️.ts";
import {sidecarProgressSignalV1,type SidecarProgressStateV1} from "../🩺️listener-watch/🟦️.ts";
import {REMOTE_CACHE_MEMORY_POLICY_V1,remoteCacheMemoryTextV1,remoteCacheRecycleDueV1,startRemoteCacheMemoryGovernorV1,type RemoteCacheMemoryLevelV1} from "../../../🌐️remote-cache/🧠️memory/🟦️.ts";
import {casTransientsCacheSizeV1,dropCasTransientsCacheV1} from "../../../🗄️cas/📌️pins/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🗄️ The cache server of the group (run on the group server only, supervised by the replica daemon, replaced by a hand-over when its code changes): the current code of this worktree, its index in the declared ledger area `fleet-cache-index` (blobs in the host store), its own port (`ports.cache` of the topology row), bound to the fleet interface, trusting only the origins registered in the stores of the fleet (its own group, and read-only the peer groups of the topology), by signature and never by address (the network of the group is an access condition only when the topology says `access.enforceNetwork`). On a miss it reads through to the cache servers of the peer groups (direct or relayed as each link says) and keeps what it got; it answers the relayed requests of the peers. Its port, the hosts it advertises to other networks and its peers come from the topology row of the group. A successor of a hand-over, once it serves and its predecessor is gone, asks the guard once to take up a collection that the hand-over cut short or a mark that is passed (`./🔁️take-up/🟦️.ts`). It is the only publisher of the fleet facts, and it publishes only because it holds the admin signing key of the group server origin, which exists on that machine's disk alone; a restart of the sidecar (new code) needs no owner action.  A successor of a hand-over reads its whole index before its listener takes a connection (`successorScan` of the restart schema), while the predecessor keeps serving and answers every request until then; a cold start listens at once and reads behind. */
export async function runCache(context:RemoteExecutionSidecarContextV1):Promise<void>{
 const successor=context.environment.SEMIO_SIDECAR_SUCCESSOR==="1";
 const all=readRemoteCachePolicyV1(),policy=all.server,environment:Record<string,string|undefined>={...context.environment,SEMIO_WORKSPACE_ROOT:context.root},say=context.write,machine=readFleetMachineV1(context.root);
 if(machine===undefined||machine.storeRoot===undefined||machine.originId!==`${machine.group}-server`)throw refuseBuildV1("invalid","remote-execution.the-cache-sidecar-runs-on-the-group");
 const fleetStore:string=machine.storeRoot;
 await syncFleetIdentityV1({root:context.root});
 const admin=loadFleetSignerV1(context.root,"admin");
 if(admin===undefined)throw refuseBuildV1("failed","remote-execution.the-admin-signing-key-of-the-group");
 const view=await fleetGroupViewV1(context.root,context.environment),network=await fleetNetworkV1(context.root,context.environment),previous=readLocalFleetCacheFactsV1(context.root)?.candidates.map(endpoint=>{try{return new URL(endpoint).hostname;}catch{return"";}})??[];
 const bound=network===undefined?undefined:fleetInterfaceAddressV1(network,undefined,previous),declared:readonly string[]=bound!==undefined&&network!==undefined?[network]:serverNetworksV1({platform:"macos",protocol:"nfs"}),bindHost=bound===undefined?await fleetBindHostV1():bound;
 if(bound===undefined&&network!==undefined)say("the declared fleet network matches no interface of this machine; serving on every interface");
 const additionalHosts:string[]=bound===undefined?[bindHost]:Object.values(networkInterfaces()).flatMap(rows=>rows??[]).filter(row=>row.family==="IPv4"&&!row.internal&&row.address!==bound&&fleetPeerAllowedV1(row.address,[network!])).map(row=>row.address);
 const port=Number(environment.SEMIO_REMOTE_CACHE_FLEET_PORT??view?.ports?.cache);
 if(!Number.isInteger(port)||port<1||port>65535)throw refuseBuildV1("failed","remote-execution.the-cache-port-is-a-fact-of");
 const peerBytes=Math.min(policy.maximumEntryBytes,REMOTE_CACHE_MEMORY_POLICY_V1.peerBufferBytes),peerStores=view?.peerStores??{},inGroup=view?.inGroup??"sealed",transports:FleetPeerTransportV1[]=[];
 const signedRead=fleetSignedFetchV1({root:context.root,audience:"cache",roleOf:()=>"cache-read",...(inGroup==="sealed"?{fetch:createSealedFetchV1({group:machine.group,serverKey:()=>readFleetOriginKeyV1([machine.storeRoot!],`${machine.group}-server`)})}:{})});
 const sealedPeer=(peer:string,pinned:string|undefined)=>fleetSignedFetchV1({root:context.root,audience:"cache",roleOf:()=>"cache-read",fetch:createSealedFetchV1({group:peer,serverKey:async()=>pinned??await readFleetOriginKeyV1([peerStores[peer]!,machine.storeRoot!],`${peer}-server`),maximumBytes:peerBytes})});
 for(const peer of Object.keys(peerStores)){
  const link=view?.links[peer];
  transports.push(link?.transport==="relayed"?relayedPeerTransportV1({group:peer,ownGroup:machine.group,ownStore:machine.storeRoot,peerStore:peerStores[peer]!,maximumBytes:peerBytes}):directPeerTransportV1({group:peer,endpoints:()=>fleetPeerEndpointsV1(peerStores[peer],link?.endpoints),fetch:sealedPeer(peer,link?.serverKey),maximumBytes:peerBytes}));
 }
 const pinned=Object.fromEntries(Object.entries(view?.links??{}).filter(([,link])=>link.serverKey!==undefined).map(([peer,link])=>[`${peer}-server`,link.serverKey!]));
 await ensureProductsImageAttachedV1(context.root);
 const served=await remoteCacheServedHomeV1(context.root),directory=served.directory,maximumBytes=served.maximumBytes,{createCasStoreV1,casRootV1}=await import("../../../🗄️cas/🗃️store/🟦️.ts");
 const hostCasRoot=casRootV1(environment);
 const {CAS_COMPRESSED_POLICY_V1,casTargetsTextV1,createCompressedCasTargetsV1}=await import("../../../🗄️cas/🗃️store/🗜️compressed/🟦️.ts"),targets=CAS_COMPRESSED_POLICY_V1.enabled?createCompressedCasTargetsV1({root:hostCasRoot,say}):undefined;
 if(targets!==undefined)void targets.then(all=>{const timer=setInterval(()=>say(casTargetsTextV1(all.stats())),CAS_COMPRESSED_POLICY_V1.tellMilliseconds);timer.unref();context.signal.addEventListener("abort",()=>{clearInterval(timer);void all.close();},{once:true});});
 if(environment.SEMIO_CAS_ROOT===undefined){const{ensureCasVolumeV1}=await import("../../../🗄️cas/🧊️volume/🟦️.ts");await ensureCasVolumeV1(casRootV1(environment),{say,signal:context.signal}).catch(error=>say(String(error)));}
 const chosen=environment[policy.environment.toolchains]?.split(",").map(row=>row.trim()).filter(row=>/^[0-9a-f]{64}$/u.test(row)),toolchains=chosen===undefined||chosen.length===0?undefined:new Set(chosen);
 let scanSaidMs=0,pressure:()=>RemoteCacheMemoryLevelV1=()=>0;
 let progress:SidecarProgressStateV1={ticks:0,sentMs:0,ready:false};
 const progressed=(event:Readonly<{stage:string;entries?:number}>):void=>{
  const step=sidecarProgressSignalV1(progress,event,Date.now());progress=step.state;
  if(step.message!==undefined)try{process.send?.(step.message);}catch{}
 };
 const maintenanceEntry=liveFleetCollectEntryV1(context.root,join(import.meta.dir,"🧒️maintenance","🧿️entry","🟦️.ts")),maintain=(spec:CacheMaintenanceSpecV1,signal?:AbortSignal)=>runCacheMaintenanceV1(spec,{entry:maintenanceEntry,environment,signal:signal===undefined?context.signal:AbortSignal.any([context.signal,signal]),report:say});
 const collectStore:NonNullable<CasGuardPortsV1["offload"]>=async(request,completedAutomatic)=>{const answer=await maintain(cacheMaintenanceCollectSpecV1(request,Date.now()),request.signal) as {collection:CasCollectionV1;hint?:CasUsageHintV1};if(answer.hint!==undefined)completedAutomatic(answer.hint);return answer.collection;};
 const open=()=>startRemoteCacheServerV1({outputContract:{current:Number(unitCacheSchema.definitions.Policy.const.key.outputDeterminism.version)},afterMaintenance:()=>{Bun.gc(false);},report:say,pressure:()=>pressure(),reusePort:true,successor:context.environment.SEMIO_SIDECAR_SUCCESSOR==="1",startupScan:context.environment.SEMIO_SIDECAR_SUCCESSOR==="1"?sidecarRestartPolicyForV1("cache").successorScan as "await"|"background":"background",sliceMilliseconds:policy.responsiveness.sliceMilliseconds,closeMilliseconds:policy.responsiveness.closeSeconds*1000,stopGraceMilliseconds:policy.responsiveness.stopGraceSeconds*1000,onEvent:event=>{progressed(event);if(event.stage==="scan"&&Date.now()-scanSaidMs>=30_000){scanSaidMs=Date.now();say(sidecarRestartTextV1("scanning",{role:"cache",entries:event.entries}));}else if(event.stage==="ready"&&context.environment.SEMIO_SIDECAR_SUCCESSOR==="1")say(sidecarRestartTextV1("scanned",{role:"cache",entries:event.entries}));},onActivity:createActivityWakeV1(context.work),cacheHost:true,hostStore:createCasStoreV1({...targets===undefined?{}:{targets},root:hostCasRoot,refuseOverCap:true,evicting:say,offload:collectStore}),relieveVolume:async request=>{await maintain({job:"relieve-volume",root:request.root,workspace:context.root,nowMs:Date.now(),targetFreeBytes:request.targetFreeBytes,home:homedir(),tmp:tmpdir(),uid:process.getuid?.()??0},request.signal);},directory,host:bound??"127.0.0.1",additionalHosts,port,maximumBytes,maximumEntryBytes:Math.min(policy.maximumEntryBytes,Math.floor(maximumBytes/2)),maximumAgeDays:policy.maximumAgeDays,graceMilliseconds:policy.graceSeconds*1000,defaultInstance:all.defaults.instance,tokens:{},validation:policy.actionResults as "complete",maximumActionResultBytes:policy.maximumActionResultBytes,maintenanceSeconds:policy.maintenanceSeconds,blobSharePercent:policy.blobSharePercent,blobRoom:policy.blobRoom,retention:{minimumAgeMilliseconds:policy.retention.minimumAgeSeconds*1000,targetHours:policy.retention.targetHours,consistencyBatch:policy.retention.consistencyBatch,dropLogBytes:policy.retention.dropLogBytes,versionsPerSlot:policy.retention.versionsPerSlot},graph:policy.graph,staleness:{mode:policy.staleness.mode as "off"|"dry-run"|"enforce",workspace:context.root,recheckSeconds:policy.staleness.recheckSeconds,manifestNames:policy.staleness.manifestNames,examples:policy.staleness.examples,...toolchains===undefined?{}:{toolchains:()=>toolchains}},mirror:{directory:join(directory,"mirror")},fleet:{storeRoot:fleetStore,group:machine.group,root:context.root,inGroup,...(view?.enforceNetwork===true?{networks:declared}:{}),peerStores,pinned},peers:createFleetPeerReadThroughV1({transports}),signal:context.signal});
 const waits=sidecarRestartPolicyForV1("cache"),poll=waits.busyPollMilliseconds!,maximum=waits.busyWaitMilliseconds!,began=Date.now();
 const predecessor=successor?await remoteCacheServerHolderV1(join(directory,"v1")):undefined;
 let told=false;
 const server=await(async()=>{
  for(;;){
   try{return await open();}
   catch(error){
    if(!(error instanceof RemoteCacheDirectoryBusyV1)||context.signal.aborted||Date.now()-began>=maximum)throw error;
    if(!told){told=true;say(sidecarRestartTextV1("waitingForOwner",{role:"cache",poll:poll/1000,maximum:maximum/1000}));}
    await sleep(poll,context.signal);
   }
  }
 })();
 const leaving=new AbortController(),exchange=servePeerExchangeV1({ownGroup:machine.group,ownStore:machine.storeRoot,peers:peerStores,pollMilliseconds:1000,signal:AbortSignal.any([context.signal,leaving.signal]),answer:async path=>{const response=await signedRead(server.url+path,{headers:{[FLEET_HOP_HEADER_V1]:"1"}});if(response.status===200&&Number(response.headers.get("content-length"))>peerBytes){await response.body?.cancel();return{status:413};}return response.status===200?{status:200,bytes:new Uint8Array(await response.arrayBuffer())}:(await response.body?.cancel(),{status:response.status});}});
 const profile=await createStallProfilerV1(),lag=createLoopLagWatchV1({intervalMilliseconds:1000,thresholdMilliseconds:1500,attributeMilliseconds:400,...profile===undefined?{}:{profile},openFiles:()=>{try{return readdirSync(process.platform==="win32"?".":"/dev/fd").length;}catch{return undefined;}},report:say}),lagTimer=setInterval(()=>{lag.tick();},1000);lagTimer.unref();
 startRemoteCacheSizingV1({store:server.store,directory,policy:policy.sizing,intervalMilliseconds:policy.maintenanceSeconds*1000,signal:context.signal,report:bytes=>say(remoteCacheSizingTextV1("sized",{bytes}))});
 say(`serving the cache on ${server.url}, index ${directory}`);
 try{process.send?.({type:"serving",url:server.url});}catch{}
 const stopMetrics=startFleetScopeMetricsV1(context,{source:"remote-cache",sources:cacheStatusMetricsSourcesV1({usage:()=>server.store.usage()})});
 let hardSince:number|undefined,sheds=0,recycled=false;
 const memory=await startRemoteCacheMemoryGovernorV1({shed:()=>{sheds++;server.store.shed();dropCasTransientsCacheV1(casRootV1(environment));},report:record=>{
  hardSince=record.stage==="hard"?record.atMs:undefined;
  say(`${record.text.en} / ${record.text.de}`);
  try{const file=join(directory,"v1","memory.json");writeFileSync(file+".tmp",JSON.stringify(record)+"\n");renameSync(file+".tmp",file);}catch{}
 }});
 pressure=memory.level;
 const recycleTimer=setInterval(()=>{
  if(recycled||!remoteCacheRecycleDueV1(hardSince,Date.now())||!sidecarHandsOverV1("cache",process.send!==undefined,process.env))return;
  recycled=true;const text=remoteCacheMemoryTextV1("recycle",{seconds:REMOTE_CACHE_MEMORY_POLICY_V1.recycleAfterSeconds,sheds});say(`${text.en} / ${text.de}`);
  try{process.send?.({type:"successor"});}catch{recycled=false;}
 },10000);recycleTimer.unref();
 const factsGate=sidecarFileEventGateV1("role","cache");
 const heapFacts=await import("bun:jsc").then(module=>module as {heapSize():number;heapStats():{extraMemorySize:number;objectCount:number;objectTypeCounts:Record<string,number>}},()=>undefined);if(heapFacts!==undefined)server.store.observeHeap(()=>heapFacts.heapSize());let factsTicks=0,countingMilliseconds=0,counted:{extra:number;objects:number;types:Record<string,number>;atMs:number}|undefined;const factsTimer=setInterval(()=>{
  try{
   if(heapFacts!==undefined&&(counted===undefined||countingMilliseconds<250||(countingMilliseconds<2000?factsTicks%15===0:factsTicks%60===0))){const began=performance.now(),stats=heapFacts.heapStats();countingMilliseconds=performance.now()-began;counted={extra:stats.extraMemorySize,objects:stats.objectCount,types:Object.fromEntries(Object.entries(stats.objectTypeCounts).sort((left,right)=>right[1]-left[1]).slice(0,12)),atMs:Date.now()};}
   factsTicks++;if(!factsGate.allow(sidecarWriteEventsV1))return;const file=join(directory,"v1","memory-facts.json");
   writeFileSync(file+".tmp",JSON.stringify({version:1,atMs:Date.now(),level:memory.level(),heapBytes:heapFacts?.heapSize()??null,countedAtMs:counted?.atMs??null,countingMilliseconds:Math.round(countingMilliseconds),extraBytes:counted?.extra??null,objects:counted?.objects??null,types:counted?.types??{},rss:process.memoryUsage.rss(),rows:server.store.memoryRows(),nonces:server.noncesHeld(),phases:server.store.phases(),leases:casTransientsCacheSizeV1(casRootV1(environment))})+"\n");renameSync(file+".tmp",file);}catch{}
 },60000);factsTimer.unref();
 try{process.send?.({type:"listening"});}catch{}
 settleSidecarSuccessorV1(process.env);
 const guard=createCasGuardV1({root:hostCasRoot,offload:collectStore}),takingUp=successor?takeUpCacheCollectionV1({guard,predecessor,signal:AbortSignal.any([context.signal,AbortSignal.timeout(CAS_POLICY_V1.watermarkStallMs)]),pollMilliseconds:poll,waitMilliseconds:maximum,say}).catch(error=>{say(String(error));return undefined;}):undefined;
 const publish=async():Promise<void>=>{
  try{
   const published=await publishFleetCacheFactsV1({admin,storeRoot:machine.storeRoot!,directory,group:machine.group,instance:all.defaults.instance,port:server.port,transport:inGroup});
   if(published.changed)say(`fleet facts published: generation ${published.facts.generation}`);
  }catch(error){say(`publishing the fleet facts failed: ${(error as Error).message}`);}
 };
 await publish();
 let measuring:Promise<boolean>|undefined;
 const collect=createRealFleetCollectPickupV1({root:context.root,environment:{...environment,SEMIO_FLEET_STORE_ROOT:machine.storeRoot},origin:machine.originId,say,signal:context.signal,cacheHostCasRoot:hostCasRoot,
  draining:()=>context.drain?.aborted===true});
 const retirement=createUnitRetirementScheduleV1({root:environment.SEMIO_UNIT_CACHE_ROOT||join(repositoryCachePartitionRootDataV1(context.root,"rust"),"u"),workspace:context.root,say,signal:context.signal,retire:async(root,nowMs,_signal,rest)=>Number(await maintain({job:"retire-units",root,nowMs,workspace:rest.workspace,intervalMilliseconds:rest.intervalMilliseconds,...rest.unusedMilliseconds===undefined?{}:{unusedMilliseconds:rest.unusedMilliseconds}})),relieve:()=>server.store.collect(),reclaim:bytes=>runBuildCacheReclaimV1(environment.SEMIO_REPO_BINARY||"repo",["cache","gc",`--reclaim=${bytes}`],{cwd:context.root,signal:context.signal,env:{...process.env,...environment}})});
 try{while(!context.signal.aborted){await sleep(CAS_ADMISSION_V1.retirement.tickMilliseconds,context.signal);if(!context.signal.aborted){measuring??=maintain({job:"remeasure-usage",root:casRootV1(environment),nowMs:Date.now()}).then(Boolean,()=>false).finally(()=>{measuring=undefined;});await retirement.tick().catch(()=>undefined);void collect?.tick();await publish();}}}finally{leaving.abort();memory.stop();stopMetrics();await collect?.stop();await retirement.settle().catch(()=>undefined);await measuring?.catch(()=>undefined);await server.stop().catch(()=>{});await Promise.race([Promise.all([takingUp,guard.settle()]).catch(()=>{}),new Promise<void>(done=>{setTimeout(done,CACHE_MAINTENANCE_POLICY_V1.killGraceMilliseconds).unref();})]);await exchange.catch(()=>{});}
}
