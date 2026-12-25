import {constants} from "node:fs";
import {open} from "node:fs/promises";
import {join,resolve} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import type {GenerationHeadCandidateV1} from "../../../../🕸️graph/🕰️generations/🌐️remote-exchange/🟦️.ts";
import {publishWholeGenerationAdoptionReceiptV1,mirrorWholeGenerationAdoptionReceiptV1,stageWholeGenerationAdoptionIntentV1,recoverWholeGenerationAdoptionReceiptV1} from "../../../../🕸️graph/🕰️generations/🪪️adoption/🟦️.ts";
import type {RestoreExpectedWholeGenerationOutcomeV1} from "../../../../🕸️graph/🕰️generations/🔌️load/🟨️.mjs";
import type {RemoteExecutionSidecarContextV1} from "../../🧰️shared/🟦️.ts";
import {readyPlatformV1,READY_POLICY_V1,READY_STATUS_SCHEMA_V1,type ReadyStatusV1} from "../../🚦️ready/🟦️.ts";
import readySchema from "../../🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import {READY_TREE_POLICY_V1} from "../../🚦️ready/🌲️process-tree/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readLocalFleetCacheFactsV1,resolveRemoteCacheV1} from "../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {createFleetRegistryV1,loadFleetSignerV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {readRemoteExecutionHostViewV1} from "../../../🌡️load/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {hostFloorMegabytesV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createRepositoryGraphReaderV1} from "../../../../🕸️graph/🕰️generations/🤲️leased-files/📖️reader.ts";
import {NATIVE_DIRECTORY_SHARED_READ_POLICY_V1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import {graphRefreshDeferredV1} from "../🔬️stall/🟦️.ts";
import {liveGraphReadV1} from "../🔭️read/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {followAbort} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

export const headAdoptionPolicyV1=Object.freeze(schema.definitions.Policy.const);
type Scope=Readonly<{candidate():Promise<GenerationHeadCandidateV1|undefined>;restore(head:GenerationHeadCandidateV1):Promise<RestoreExpectedWholeGenerationOutcomeV1>}>;
type Ports=Readonly<{
 eligible(signal:AbortSignal,active:boolean):Promise<boolean>;
 withScope(signal:AbortSignal,run:(scope:Scope)=>Promise<void>):Promise<void>;
 result?(outcome:RestoreExpectedWholeGenerationOutcomeV1,candidate:GenerationHeadCandidateV1,signal:AbortSignal):void|Promise<void>;
 fault?(error:unknown):void;
 now?:()=>number;
 wait?:(milliseconds:number,signal:AbortSignal)=>Promise<unknown>;
}>;

const policy=headAdoptionPolicyV1;
const wait=(milliseconds:number,signal:AbortSignal)=>sleep(milliseconds,undefined,{signal,ref:false}).catch(()=>undefined);
const keyOf=(head:GenerationHeadCandidateV1)=>JSON.stringify([head.identity,head.platform,head.implementation,head.origin,head.scope,head.generation,head.manifest]);

/** 🎯️ Dispatches one complete whole head while readiness and foreground admission continue to hold. */
export function createHeadAdoptionTurnV1(ports:Ports):(signal:AbortSignal)=>Promise<boolean>{
 const now=ports.now??Date.now,pause=ports.wait??wait;
 let running=false,last:Readonly<{key:string;at:number}>|undefined;
 const cooling=():boolean=>last!==undefined&&now()-last.at<policy.cooldownMilliseconds;
 return async signal=>{
  if(running||signal.aborted)return cooling();
  running=true;
  const stop=new AbortController(),active=stop.signal,release=followAbort(stop,signal),turn=setTimeout(()=>stop.abort(new DOMException("The operation timed out.","TimeoutError")),policy.turnMilliseconds);
  let monitor:Promise<void>|undefined;
  try{
   if(!await ports.eligible(active,false)||active.aborted)return cooling();
   monitor=(async()=>{while(!active.aborted){await pause(policy.watchMilliseconds,active);if(!active.aborted&&!await ports.eligible(active,true).catch(()=>false))stop.abort();}})();
   await ports.withScope(active,async scope=>{
    if(active.aborted||!await ports.eligible(active,true))return;
    const candidate=await scope.candidate();
    if(!candidate||candidate.scope!=="all"||active.aborted)return;
    const key=keyOf(candidate);
    if(last?.key===key&&now()-last.at<policy.cooldownMilliseconds)return;
    if(!await ports.eligible(active,true)||active.aborted)return;
    last={key,at:now()};
    const outcome=await scope.restore(candidate);
    if(outcome.status==="restored"||!active.aborted)await ports.result?.(outcome,candidate,active);
   });
  }catch(error){if(!active.aborted)ports.fault?.(error);}
  finally{stop.abort();clearTimeout(turn);release();try{await monitor;}finally{running=false;}}
  return cooling();
 };
}

type ReadyRead=(path:string,maximumBytes:number,signal:AbortSignal)=>Promise<Uint8Array|undefined>;
type ReadyObservation=Readonly<{signal:AbortSignal;bytes:Promise<Uint8Array|undefined>}>;

async function readReadyBytes(path:string,maximumBytes:number,signal:AbortSignal):Promise<Uint8Array|undefined>{
 signal.throwIfAborted();
 const file=await open(path,constants.O_RDONLY|(constants.O_NONBLOCK??0));
 try{
  signal.throwIfAborted();
  const status=await file.stat();
  signal.throwIfAborted();
  if(!status.isFile()||status.size>maximumBytes)return;
  const bytes=Buffer.alloc(status.size+1);
  let size=0;
  while(size<bytes.length){
   const {bytesRead}=await file.read(bytes,size,bytes.length-size,size);
   signal.throwIfAborted();
   if(!bytesRead)break;
   size+=bytesRead;
  }
  if(size===status.size)return bytes.subarray(0,size);
 }finally{await file.close();}
}

/** 🚦️ Admits a machine whose own daemon record is valid, of this origin and platform and fresh, whatever stage it runs: a machine that is not Ready yet needs the graph to become Ready, so Ready can never be the price of adopting it. Retains one read slot even if the filesystem outlasts its deadline. */
export function createHeadAdoptionLiveProbeV1(input:Readonly<{read?:ReadyRead;maximumWaitMilliseconds?:number}>={}){
 const read=input.read??readReadyBytes,maximumWait=input.maximumWaitMilliseconds??policy.readyProbeMilliseconds;
 const pending=new Map<string,ReadyObservation>();
 return async (store:string,origin:string,signal:AbortSignal,now:()=>number=Date.now):Promise<boolean>=>{
  if(signal.aborted)return false;
  const path=resolve(store,"v1","origins",origin,READY_POLICY_V1.statusName);
  let observation=pending.get(path);
  if(!observation){
    const reading=new AbortController(),release=followAbort(reading,signal),deadline=setTimeout(()=>reading.abort(new DOMException("The operation timed out.","TimeoutError")),maximumWait);
    const bytes=Promise.resolve().then(()=>read(path,policy.maximumReadyBytes,reading.signal)).catch(()=>undefined).finally(()=>{clearTimeout(deadline);release();pending.delete(path);});
    observation={signal:reading.signal,bytes};
   pending.set(path,observation);
  }
   const observing=new AbortController(),releases=[followAbort(observing,signal),followAbort(observing,observation.signal)],observed=observing.signal;
   let cancel:(()=>void)|undefined;
   try{
    if(observed.aborted)return false;
    const aborted=new Promise<undefined>(done=>{cancel=()=>done(undefined);observed.addEventListener("abort",cancel,{once:true});});
   const bytes=await Promise.race([observation.bytes,aborted]);
   if(observed.aborted||!bytes||bytes.length>policy.maximumReadyBytes)return false;
   const status=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)) as ReadyStatusV1,elapsed=now()-status.updatedMs;
   return validateJsonSchemaSubset(READY_STATUS_SCHEMA_V1,status,readySchema).length===0&&status.origin===origin&&status.platform===readyPlatformV1()&&elapsed>=0&&elapsed<=READY_TREE_POLICY_V1.foregroundFreshMilliseconds;
  }catch{return false;}
   finally{if(cancel)observed.removeEventListener("abort",cancel);for(const release of releases)release();}
 };
}

/** 🕰️ Shares one process-local liveness probe across adoption, foreground monitoring and receipt mirroring. */
export const liveForHeadAdoptionV1=createHeadAdoptionLiveProbeV1();

async function withHeadCapacity<T>(megabytes:number,environment:NodeJS.ProcessEnv,signal:AbortSignal,report:(megabytes:number)=>void,body:()=>Promise<T>):Promise<T>{
 const {reserveGraphPlanCapacityV1}=await import("../../../../🌡️host-capacity/🟦️.ts"),pending=new AbortController(),cancel=()=>pending.abort(signal.reason);
 signal.addEventListener("abort",cancel,{once:true});
 let grant:Awaited<ReturnType<typeof reserveGraphPlanCapacityV1>>;
 try{signal.throwIfAborted();grant=await reserveGraphPlanCapacityV1({megabytes,minimumMegabytes:megabytes,environment,signal:pending.signal});}
 finally{signal.removeEventListener("abort",cancel);}
 try{signal.throwIfAborted();if(grant.megabytes!==megabytes)throw refuseBuildV1("invalid","remote-execution.exact-graph-adoption-capacity-grant-required");grant.attach(process.pid);report(grant.megabytes);return await body();}
 finally{report(0);grant.release();}
}

async function openAdoptionScope(root:string,origin:string,storeRoot:string,localDirectory:string,environment:NodeJS.ProcessEnv,signal:AbortSignal,report:(megabytes:number)=>void,run:(scope:Scope)=>Promise<void>,origins:"others"|"self"="others"):Promise<void>{
 const routing=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{acquireResourceLease}=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),{scriptCompilerAdmissionControlV1}=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
 const owner="graph:head-adoption",resource=owner+":"+root,receiptLocation={root,store:storeRoot,origin,localDirectory,signal};
 const envelope=routing.createScriptProcessEnvelope(routing.readScriptPolicy({version:1,owner,maximumElapsedMilliseconds:policy.turnMilliseconds}),{workspaceRoot:root},Date.now());
 await routing.withScriptProcessEnvelope(envelope,original=>routing.withScriptInvocationSignalV1(original,signal,async invocation=>{
  const control=scriptCompilerAdmissionControlV1(invocation,owner,0),directory=machinePathV1(root,".cache/b/l/m/data");
  const lease=await acquireResourceLease({directory,resource,mode:"exclusive",control,signal,timeoutMs:0}).catch(error=>{if(error instanceof Error&&error.message==="Resource lease timed out: "+resource)return undefined;throw error;});
     if(!lease)return;
   const adopting=new AbortController(),releases=[followAbort(adopting,signal),followAbort(adopting,control.signal)],adoptionSignal=adopting.signal;
   try{
const {withImplementationPinV1}=await import("../../../../📥️inputs/🔏️revision/🟨️.mjs");
   await withImplementationPinV1(async()=>{
    const prepared=await withHeadCapacity(policy.probeMegabytes,environment,signal,report,async()=>{
     const [{readBuildOwnerRegistryV1},{readBuildOwnerRegistrySourceV1},{generationHostV1},{createGenerationStoreV1},{implementationDigestV1,restoreExpectedWholeGenerationV1},{fleetOriginsV1,remoteGenerationExchangeV1}]=await Promise.all([
      import("../../../../🕸️graph/🚪️admission/🟦️.ts"),import("../../../../🕸️graph/📥️inference/🟨️.mjs"),import("../../../../🕸️graph/🕰️host/🟦️.ts"),import("../../../../🕸️graph/🕰️generations/🟨️.mjs"),import("../../../../🕸️graph/🕰️generations/🔌️load/🟨️.mjs"),import("../../../../🕸️graph/🕰️generations/🌐️remote-exchange/🟦️.ts"),
     ]);
     const registry=readBuildOwnerRegistryV1(JSON.parse(readBuildOwnerRegistrySourceV1(root))),host=generationHostV1(root,invocation,control,registry);
     try{
      const enrolled=fleetOriginsV1(root),listed=enrolled.all.filter(peer=>origins==="self"?peer===origin:peer!==origin),group=readLocalFleetCacheFactsV1(root)?.facts.group;
      if(enrolled.self!==origin||!group||listed.length===0||listed.length>policy.maximumProbeOrigins)return undefined;
      const authority=createFleetRegistryV1({storeRoot,group,pinsPath:join(localDirectory,"head-adoption-pins.json")});
      await authority.refresh();
      if(!authority.key(origin,"cache-read"))return undefined;
      const peers=listed.filter(peer=>authority.key(peer,"cache-write")!==undefined);
      if(!peers.length)return undefined;
      const identity=await host.identity(),implementation=implementationDigestV1(await host.implementationRows()),exchange=remoteGenerationExchangeV1({environment,workspace:root,identity:async()=>identity,origins:{self:origin,all:peers},serving:false});
      if(!exchange)return undefined;
      host.scope(true);
      const candidate=await host.withShared(async(store,phase)=>{
       const options=host.storeOptions(store,phase),local=await createGenerationStoreV1(options).read(signal);
       if(local?.manifest?.identity===identity&&local.manifest.implementation===implementation){
        if(local.pointer.manifest!==null)await recoverWholeGenerationAdoptionReceiptV1({...receiptLocation,local:{generation:local.pointer.generation,localManifest:local.pointer.manifest}});
        return undefined;
       }
       return (await exchange.look({root:options.root,fs:options.fs,signal,implementation,requireComplete:true})).candidate;
      });
      return candidate&&(origins==="self"||candidate.origin!==origin)?{candidate,host:{...host,exchange},restoreExpectedWholeGenerationV1}:undefined;
     }finally{await host.release();}
    });
    if(!prepared)return;
    await run({
     candidate:async()=>prepared.candidate,
     restore:head=>withHeadCapacity(policy.grantMegabytes,environment,signal,report,async()=>{
      try{
       if(!await liveForHeadAdoptionV1(storeRoot,origin,adoptionSignal))return{status:"busy"} as const;
       return await prepared.restoreExpectedWholeGenerationV1(prepared.host,head,{beforePublication:async local=>{
        if(!await liveForHeadAdoptionV1(storeRoot,origin,adoptionSignal))throw refuseBuildV1("failed","remote-execution.foreground-work-resumed-during-graph-adoption");
        await stageWholeGenerationAdoptionIntentV1({...receiptLocation,candidate:head,local});
       }});
      }finally{await prepared.host.release();}
     }),
    });
   });
  }finally{for(const release of releases)release();lease.release();}
 }));
}

/** 🎯️ What a directed adoption did: the outcome of the pinned restore, or why none was tried (`absent`: the fleet store holds no complete head, `changed`: its head is not the expected one). */
export type HeadAdoptionOutcomeV1=RestoreExpectedWholeGenerationOutcomeV1|Readonly<{status:"absent"|"changed"|"unavailable"}>;

/** 🧬️ Whether two heads are the same generation: the same registry, platform, implementation, origin, scope, producer generation and manifest digest. */
export const sameHeadV1=(left:GenerationHeadCandidateV1,right:GenerationHeadCandidateV1):boolean=>keyOf(left)===keyOf(right);

/** 🎯️ Adopts exactly the head a remote operation reported, by its manifest digest, with the same scope, capacity grant, receipt and pinned restore as the head adoption lane but without its idle gates and for any machine size: the complete head the fleet store holds must be the expected one, otherwise nothing is restored. */
export async function adoptHeadByDigestV1(input:Readonly<{root:string;origin:string;store:string;steerDirectory:string;environment:NodeJS.ProcessEnv;signal:AbortSignal;expected:GenerationHeadCandidateV1}>):Promise<HeadAdoptionOutcomeV1>{
 const receiptLocation={root:input.root,store:input.store,origin:input.origin,localDirectory:input.steerDirectory};
 let outcome:HeadAdoptionOutcomeV1={status:"unavailable"};
 await openAdoptionScope(input.root,input.origin,input.store,input.steerDirectory,input.environment,input.signal,()=>{},async scope=>{
  const candidate=await scope.candidate();
  if(!candidate){outcome={status:"absent"};return;}
  if(!sameHeadV1(candidate,input.expected)){outcome={status:"changed"};return;}
  outcome=await scope.restore(candidate);
  if(outcome.status==="restored"){const receipt=await publishWholeGenerationAdoptionReceiptV1({...receiptLocation,candidate,outcome,signal:input.signal});void receipt;}
 });
 return outcome;
}

/** 🔭️ The complete head this machine itself published to the fleet store (what a remote graph read leaves behind), `undefined` when it holds none. */
export async function publishedHeadV1(input:Readonly<{root:string;origin:string;store:string;steerDirectory:string;environment:NodeJS.ProcessEnv;signal:AbortSignal}>):Promise<GenerationHeadCandidateV1|undefined>{
 let found:GenerationHeadCandidateV1|undefined;
 await openAdoptionScope(input.root,input.origin,input.store,input.steerDirectory,input.environment,input.signal,()=>{},async scope=>{found=await scope.candidate();},"self");
 return found;
}

/** 🔂️ One adoption turn, then the process may end; it stays for further turns only while an attempted head cools down, so a restore that failed is not tried again by the next process. */
export async function runHeadAdoptionTurnsV1(turn:(signal:AbortSignal)=>Promise<boolean>,after:(signal:AbortSignal)=>Promise<void>,signal:AbortSignal,pause:(milliseconds:number,signal:AbortSignal)=>Promise<unknown>=wait):Promise<void>{
 while(!signal.aborted){
  const cooling=await turn(signal);
  await after(signal);
  if(!cooling)return;
  await pause(policy.roundMilliseconds,signal);
 }
}

/** 🌱️ Runs the head-only local lane beside Wanted without changing its serving or refresh policy. */
export async function runHeadAdoptionLaneV1(context:RemoteExecutionSidecarContextV1,input:Readonly<{environment:NodeJS.ProcessEnv;store:string|undefined;origin:string;serveTotalMegabytes:number;steerDirectory:string}>):Promise<void>{
 const {root,signal}=context,{environment,store,origin,serveTotalMegabytes,steerDirectory}=input;
 if(!store||!BUILD_HOST_CAPACITY_POLICY_V1.enabled||environment.SEMIO_HOST_CAPACITY==="off"||environment.SEMIO_HOST_CAPACITY_GRANT!==undefined)return;
 const {repositoryCacheBudgetV1}=await import("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),{nativeDirectoryHostAvailableBytesV1}=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts");
 const receiptLocation={root,store,origin,localDirectory:steerDirectory};
 const peek=createRepositoryGraphReaderV1(root,signal,NATIVE_DIRECTORY_SHARED_READ_POLICY_V1.sampleWaitMilliseconds),{leaseDirectory,imageDirectory}=peek;
 const generationsRoot=join(imageDirectory,"m","generations");
 let heldMegabytes=0;
 const tick=createHeadAdoptionTurnV1({
  async eligible(turn,active){
   if(turn.aborted||context.work?.restartPending||context.work?.busy||!await liveForHeadAdoptionV1(store,origin,turn))return false;
   const view=await readRemoteExecutionHostViewV1(environment),host=view.host,floor=hostFloorMegabytesV1(BUILD_HOST_CAPACITY_POLICY_V1,host);
   if(host.totalMegabytes<policy.minimumHostMegabytes||host.totalMegabytes>=serveTotalMegabytes||host.pressure!=="normal"||host.availableMegabytes<floor+(active?0:policy.grantMegabytes)||view.waiters.some(row=>!active||row.pid!==process.pid)||view.grants.some(row=>!active||row.pid!==process.pid))return false;
   if(active)return heldMegabytes===0||process.memoryUsage.rss()/1048576<heldMegabytes;
   if(liveGraphReadV1(steerDirectory)?.status===null||await graphRefreshDeferredV1(peek,{generationsRoot,leaseDirectory,environment,signal:turn}))return false;
   const copy=readLocalFleetCacheFactsV1(root),resolved=copy&&resolveRemoteCacheV1(environment,{root,copy});
   if(loadFleetSignerV1(root,"cache-read")?.originId!==origin||resolved?.tokenFrom!=="fleet-identity"||resolved.endpointFrom!=="fleet-facts"||!(copy?.facts.cache.transport==="sealed"||new URL(resolved.contract.endpoint).protocol==="https:"))return false;
   return peek.run(()=>nativeDirectoryHostAvailableBytesV1(imageDirectory)>=repositoryCacheBudgetV1(root).partitions.graph.filesystemBytes).catch(()=>false);
  },
  withScope:(turn,run)=>openAdoptionScope(root,origin,store,steerDirectory,environment,turn,megabytes=>{heldMegabytes=megabytes;},run),
  async result(outcome,candidate,turn){
   if(outcome.status!=="restored")return;
   const receipt=await publishWholeGenerationAdoptionReceiptV1({...receiptLocation,candidate,outcome,signal:turn});
   if(receipt)context.write(`graph-head adopted origin=${receipt.head.origin} producerGeneration=${receipt.head.generation} scope=${receipt.head.scope} manifest=${receipt.head.manifest} consumer=${receipt.destination} localGeneration=${receipt.localGeneration} localManifest=${receipt.localManifest}`);
  },
  fault:error=>context.write("graph-head adoption / Graphstand-Übernahme "+String(error instanceof Error?error.message:error).slice(0,200)),
 });
 try{
  await runHeadAdoptionTurnsV1(tick,async()=>{
   if(!context.work?.restartPending&&await liveForHeadAdoptionV1(store,origin,signal))await mirrorWholeGenerationAdoptionReceiptV1({...receiptLocation,signal});
  },signal);
 }finally{await peek.close();}
}
