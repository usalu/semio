import {launcherFleetReaderV1} from "../../../../🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {setTimeout,clearTimeout} from "node:timers";
import {randomBytes} from "node:crypto";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetHeadersV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import type {RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import {RemoteExecutionContentErrorV1} from "../../../🗄️content/🟦️.ts";
import {remoteExecutionOriginV1} from "../../../🌡️load/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../📐️policy/🟦️.ts";
import {shipOffloadActionV1} from "../../📜️action/🟦️.ts";
import {executeOffloadV1,offloadExecuteBudgetMillisecondsV1,readOffloadOutputsV1,runBoundedOffloadPhaseV1} from "../../🔌️client/🟦️.ts";
import {cacheHealthTextV1,openOffloadSessionV1,type OffloadSessionV1} from "../../🟦️.ts";
import {FLEET_STORE_FULL_REASON_V1} from "../../🈵️store-refusal/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutExecutionHostV1,type CheckoutExecutionPlatformV1,checkoutTestChunkKeyV1,checkoutTestLogNoticeV1,checkoutTestOverlayInputV1,checkoutTestPlatformV1,checkoutTestProgramV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {checkoutContentRecoveryV1,followCheckoutTestChunksV1,type CheckoutTestPortsV1} from "../../🔬️checkout-test/🔌️client/🟦️.ts";
import {CheckoutReplicaObservationErrorV1,checkoutPollReadV1,fleetCheckoutReplicaV1} from "../../🔬️checkout-test/🧭️replica/🟦️.ts";
import {adoptRemoteGenerationV1,type RemoteAdoptPortV1} from "../🧲️adopt/🟦️.ts";
import {createRemoteProgressV1,REMOTE_OPERATION_POLICY_V1 as policy,REMOTE_OPERATION_PROPERTY_V1,remoteFaultOfLineV1,remoteFaultV1,remoteOperationTextV1,remoteOperationProblemV1,remoteOperationTableV1,remoteBudgetV1,resolveRemoteOperationV1,type RemoteAdoptionV1,type RemoteArgumentValueV1,type RemoteFaultV1,type RemoteOperationRequestV1,type RemoteOperationResultV1,type RemoteProgressV1,type RemoteTargetV1} from "../📐️policy/🟦️.ts";
import {nativePlacementV1,placementRegistrationsV1,resolveWorkerNameV1,retainedPlacementV1,workerNamesTextV1,type PlacementRequestV1} from "../🎯️placement/🟦️.ts";
import {readFleetFreeDiskV1,withFreeDiskV1} from "../🎯️placement/💽️free-disk/🟦️.ts";
import {nativeRemoteRankingV1} from "../🎯️placement/🏅️ranking/🟦️.ts";
import rankingSchema from "../🎯️placement/🏅️ranking/🔣️.json" with {type:"json"};
import {withDeadline} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import type {OffloadFailurePhaseV1} from "../../🩺️failure/🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

/** 🧮️ One worker the selection may consider: unknown capabilities or headroom are not held against it (the worker decides authoritatively and refuses when it cannot). */
export type RemoteCandidateV1=Readonly<{origin:string;capabilities?:readonly string[];headroomMegabytes?:number;loadPreferred?:boolean;freeDiskMegabytes?:number}>;

/** 💽️ Whether a candidate has the free disk a disk-heavy job wants first (`diskHeavyMinimumMegabytes` of the ranking protocol); an unknown disk does not. */
const roomyV1=(row:RemoteCandidateV1):boolean=>row.freeDiskMegabytes!==undefined&&row.freeDiskMegabytes>=rankingSchema.definitions.Protocol.const.diskHeavyMinimumMegabytes;

/** 🎯️ Picks the workers to ask, in order. A named worker is asked alone (and only when it is among the Ready ones); `any` takes the Ready workers that are not known to lack the capability or the headroom, the most headroom first (for a disk-heavy job the candidates with a large free disk before all), never one that is claimed by another request of this run. Pure. */
export function selectRemoteWorkersV1(target:RemoteTargetV1,ready:readonly RemoteCandidateV1[],claimed:ReadonlySet<string>=new Set(),diskHeavy:boolean=false):readonly string[]{
 if(target.kind==="worker")return ready.some(row=>row.origin===target.name)&&!claimed.has(target.name)?[target.name]:[];
 return ready.filter(row=>!claimed.has(row.origin)&&(row.capabilities===undefined||row.capabilities.includes(target.capability))&&(row.headroomMegabytes===undefined||row.headroomMegabytes>=target.headroomMegabytes)).sort((left,right)=>(diskHeavy?Number(roomyV1(right))-Number(roomyV1(left)):0)||Number(right.loadPreferred===true)-Number(left.loadPreferred===true)||(right.headroomMegabytes??0)-(left.headroomMegabytes??0)||(left.origin<right.origin?-1:1)).map(row=>row.origin).slice(0,CHECKOUT_TEST_POLICY_V1.limits.maximumCandidates);
}

type FleetLoadPreferenceV1=Readonly<{expireSeconds:number;machines:readonly Readonly<{origin:string;headroom:boolean;ageSeconds:number;worker:Readonly<{state:string}>}>[]}>;

/** 🚦️ Prefers fresh idle workers with scheduler headroom without excluding any candidate. */
export async function rankRemoteWorkersByLoadV1(ready:readonly RemoteCandidateV1[],read:()=>Promise<FleetLoadPreferenceV1|undefined>):Promise<readonly RemoteCandidateV1[]>{
 if(ready.length<2)return ready;
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{
  const table=await Promise.race([read(),new Promise<undefined>(resolve=>{timer=setTimeout(()=>resolve(undefined),1000);})]);
  if(table===undefined||!Number.isFinite(table.expireSeconds)||table.expireSeconds<=0)return ready;
  const preferred=new Set(table.machines.filter(row=>row.headroom===true&&row.worker.state==="idle"&&row.ageSeconds>=0&&row.ageSeconds<=table.expireSeconds).map(row=>row.origin));
  return ready.map(row=>preferred.has(row.origin)?{...row,loadPreferred:true}:row);
 }catch{return ready;}finally{if(timer!==undefined)clearTimeout(timer);}
}

const RETRY_V1=new Set(["no-capability","no-headroom","not-ready","behind","base"]);

/** 🏁️ How a remote operation ended: done on a worker (with the structured result, bounded output tails and, for a sealed generation, the adopted digest), or a typed bilingual fault. */
export type RemoteOperationOutcomeV1=Readonly<{kind:"done";worker:string;result:RemoteOperationResultV1;seconds:number;adopted?:Readonly<{generation:number;digest:string}>}>|Readonly<{kind:"fault";fault:RemoteFaultV1;worker?:string}>;

/** 🔌️ The seams of one run: those of the checkout test (fake scheduler, store, clock, replica) plus the adoption of a sealed generation. */
export type RemoteOperationPortsV1=CheckoutTestPortsV1&Readonly<{freeDisk?:()=>Promise<ReadonlyMap<string,number>|undefined>|ReadonlyMap<string,number>|undefined;nativeVerify?:(origin:string,text:string,signature:string)=>Promise<boolean>;adopt?:RemoteAdoptPortV1;candidates?:(platform?:CheckoutExecutionPlatformV1)=>Promise<readonly RemoteCandidateV1[]>;load?:()=>Promise<FleetLoadPreferenceV1|undefined>;table?:ReturnType<typeof remoteOperationTableV1>;fleetWorkers?:typeof import("../../🚦️admission/🟦️.ts").fleetWorkersV1}>;

/** 🚀️ Runs one catalogue operation on a fleet worker: resolves it against the catalogue first (a refused operation or argument never leaves this machine), ships the request as the one input file of the checkout test action pinned to one worker at a time (with the capability as platform property), follows the live output (progress with rate and eta to `onProgress`), cancels the worker's process tree when the signal aborts (the scheduler cancels the action, the worker stops its recorded pids), and answers the structured result or a typed fault; a result that names a sealed generation is adopted by its digest through `ports.adopt`. */
export async function runRemoteOperationV1(input:Readonly<{root:string;memoRoot:string;environment:Readonly<Record<string,string|undefined>>;id:string;arguments:Readonly<Record<string,RemoteArgumentValueV1>>;target:RemoteTargetV1;platform?:CheckoutExecutionPlatformV1;nativeSource?:import("../📐️policy/🟦️.ts").RemoteNativeSourceRequestV1;budget:Readonly<{seconds:number;memoryMegabytes:number}>;language:"en"|"de";overlay?:Readonly<{entries:RemoteOperationRequestV1["overlay"];bytes:ReadonlyMap<string,Uint8Array>}>;signal?:AbortSignal;claim?:Set<string>;onOutput?:(text:string,worker:string)=>void;onLogUploadRefused?:(notice:string,worker:string)=>void;onProgress?:(progress:RemoteProgressV1,worker:string)=>void;onAccepted?:(worker:string)=>void;onInfrastructureFailure?:(phase?:OffloadFailurePhaseV1)=>void;onDeclined?:(worker:string,category:string,detail?:Readonly<{phase:"upload"|"execution";reason:string;faultCode?:string;text?:string}>)=>void;ports?:RemoteOperationPortsV1}>):Promise<RemoteOperationOutcomeV1>{
 const ports=input.ports??{},cancelled=input.signal??new AbortController().signal,fault=(code:string,variables:Record<string,string|number>={},spoken?:Parameters<typeof remoteFaultV1>[2]):RemoteOperationOutcomeV1=>({kind:"fault",fault:remoteFaultV1(code,variables,spoken)});
 const resolved=resolveRemoteOperationV1(ports.table??remoteOperationTableV1(),input.id,input.arguments);
 if(!resolved.ok)return{kind:"fault",fault:resolved.fault};
 const nativePaths=input.arguments.paths,nativeFile=Array.isArray(nativePaths)&&nativePaths.length===1?nativePaths[0]:typeof nativePaths==="string"?nativePaths:undefined;
 if(input.nativeSource&&(remoteOperationProblemV1("NativeSourceRequest",input.nativeSource)||input.id!=="test-file"||input.arguments.json!==true||nativeFile===undefined||input.overlay!==undefined||input.platform!==`${input.nativeSource.platform}-${input.nativeSource.arch}`))return fault("refused-argument",{operation:input.id,detail:"one matching local native source test required"});
 if(cancelled.aborted)return fault("cancelled",{operation:input.id});
 try{
  let target=input.target;
  const reader=launcherFleetReaderV1(input.environment);
  if(ports.replica===undefined&&target.kind==="worker"&&reader===undefined)return fault("unavailable",{detail:"launcher-bound fleet reader unavailable"});
  const replica=ports.replica??fleetCheckoutReplicaV1(input.root,undefined,reader,checkoutPollReadV1(input.root,input.environment));
  if(replica===undefined)return fault("unavailable",{detail:"no fleet"});
  const cut=await replica.cut(cancelled);
  if(cut===undefined)return fault("unavailable",{detail:"no cut"});
  const decide=(request:PlacementRequestV1)=>reader===undefined?retainedPlacementV1(request):nativePlacementV1(reader,request,cancelled);
  let platform=input.platform;
  if(platform===undefined&&target.kind==="worker"){
   const selected=target.name,observation=await runBoundedOffloadPhaseV1(async signal=>{
    const read=ports.fleetWorkers??(await import("../../🚦️admission/🟦️.ts")).fleetWorkersV1;
    return read({...input.environment,SEMIO_WORKSPACE_ROOT:input.root},input.memoRoot,{signal});
   },{cancelled,milliseconds:OFFLOAD_POLICY_V1.limits.fleetStatusMilliseconds});
   if(observation.kind==="cancelled")return fault("cancelled",{operation:input.id});
   const roster=observation.kind==="done"&&observation.value?observation.value.workers.map(row=>row.origin):[],resolved=resolveWorkerNameV1(selected,roster);
   if(resolved===null&&roster.length>0)return fault("worker-unknown",{worker:selected},{en:{names:"; "+workerNamesTextV1(roster,"en")},de:{names:"; "+workerNamesTextV1(roster,"de")}});
   if(resolved!==null&&resolved!==selected)target={kind:"worker",name:resolved};
   const observed=observation.kind==="timeout"?{state:"timeout" as const}:!observation.value?{state:"missing" as const}:placementRegistrationsV1(resolved??selected,observation.value.workers);
   const resolution=await decide({kind:"platform",observation:observed});
   if("fault" in resolution)return fault(resolution.fault,{worker:selected});
   if(!("platform" in resolution))throw refuseBuildV1("invalid","remote-execution.named-placement-platform-required");
   platform=resolution.platform;
  }
  const refusedWhy=async(where:CheckoutExecutionPlatformV1|undefined,selected?:string):Promise<Readonly<{en:{why:string};de:{why:string}}>>=>{try{const why=await replica.refused?.(where,cancelled,selected);return{en:{why:why?.en??""},de:{why:why?.de??""}};}catch{return{en:{why:""},de:{why:""}};}};
 const host=checkoutExecutionHostV1(platform),ready=ports.candidates===undefined?(await replica.peers?.(platform,cancelled,target.kind==="worker"?target.name:undefined)??[]).map(origin=>({origin})):await ports.candidates(platform);
  const readLoad=ports.load??(ports.candidates===undefined?async()=>{const {readRemoteExecutionFleetLoadV1}=await import("../../../🚢️status/🟦️.ts");return (await readRemoteExecutionFleetLoadV1({root:input.root,environment:input.environment,signal:cancelled,timeoutMilliseconds:1000}))?.table;}:undefined);
  let workers:readonly string[];
  if(target.kind==="worker"){
   const worker=target.name,placement=await decide({kind:"placement",ready:ready.some(row=>row.origin===worker),claimed:input.claim?.has(worker)??false});
   if("fault" in placement)return fault(placement.fault,{worker},placement.fault==="worker-checkout-unavailable"?await refusedWhy(platform,worker):undefined);
   if(!("selected" in placement))throw refuseBuildV1("invalid","remote-execution.named-placement-decision-required");
   workers=[worker];
  }else{
   if(cancelled.aborted)return fault("cancelled",{operation:input.id});
   if(ready.length===0)return fault("worker-checkout-unavailable",{worker:platform??process.platform+"-"+process.arch},await refusedWhy(platform));
   const diskHeavy=(policy.diskHeavy.operations as readonly string[]).includes(input.id),ranked=await withFreeDiskV1(readLoad===undefined?ready:await rankRemoteWorkersByLoadV1(ready,readLoad),diskHeavy?ports.freeDisk??(async()=>{const {readFleetMachineV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),store=readFleetMachineV1(input.root)?.storeRoot;return store===undefined?undefined:readFleetFreeDiskV1(store,Date.now());}):()=>undefined);
   const native=reader===undefined?undefined:await nativeRemoteRankingV1(reader,target,ranked,input.claim,cancelled,diskHeavy);
   if(cancelled.aborted)return fault("cancelled",{operation:input.id});
   workers=native??selectRemoteWorkersV1(target,ranked,input.claim,diskHeavy);
   if(workers.length===0)return fault("unavailable",{detail:target.capability});
  }
  if(cancelled.aborted)return fault("cancelled",{operation:input.id});
  const session=await (ports.openSession??openOffloadSessionV1)({root:input.memoRoot,workspace:input.root,environment:input.environment,signal:cancelled});
  if("decline" in session){
   if(session.decline==="cancelled")return fault("cancelled",{operation:input.id});
   if(session.storeFull)return fault(FLEET_STORE_FULL_REASON_V1,{detail:session.detail});
   const {health}=session;
   if(!health)return fault("unavailable",{detail:session.detail});
   const text=(language:"en"|"de")=>remoteOperationTextV1(language,"fault.unavailable",{detail:cacheHealthTextV1(language,health)});
   return {kind:"fault",fault:{code:"unavailable",en:text("en"),de:text("de")}};
  }
  const {endpoint,content,instance,executionToken,workspace}=session as OffloadSessionV1,origin=workspace===undefined?replica.origin:remoteExecutionOriginV1(workspace,input.environment),seconds=input.budget.seconds+CHECKOUT_TEST_POLICY_V1.timeouts.marginSeconds;
  let last:RemoteOperationOutcomeV1=fault("unavailable",{detail:"no worker"});
  for(const pin of workers){
   if(cancelled.aborted)return fault("cancelled",{operation:input.id});
   if(input.claim?.has(pin)){
    if(target.kind!=="worker")continue;
    const placement=await decide({kind:"placement",ready:true,claimed:true});
    if("fault" in placement)return fault(placement.fault,{worker:pin});
    throw refuseBuildV1("invalid","remote-execution.claimed-worker-must-be-refused");
   }
   input.claim?.add(pin);
   try{
    const request:RemoteOperationRequestV1={version:1,kind:"operation",nonce:randomBytes(16).toString("hex"),operation:{id:input.id,arguments:input.arguments},target:target,cut,language:input.language,budget:input.budget,...input.nativeSource===undefined?{}:{nativeSource:input.nativeSource},...input.overlay?.entries===undefined?{}:{overlay:input.overlay.entries}},problem=remoteOperationProblemV1("Request",request);
    if(problem!==undefined)return fault("refused-argument",{operation:input.id,detail:problem.slice(0,120)});
    const text=JSON.stringify(request);
    if(Buffer.byteLength(text)>policy.limits.maximumRequestBytes)return fault("refused-argument",{operation:input.id,detail:"size"});
    const staging=mkdtempSync(join(tmpdir(),"semio-remote-operation-"));
    try{
     const files=new Map<string,string>([[CHECKOUT_TEST_POLICY_V1.request.path,join(staging,"request.json")]]);
     writeFileSync(join(staging,"request.json"),text);
     for(const [after,bytes] of input.overlay?.bytes??[]){const path=join(staging,after);writeFileSync(path,bytes);files.set(checkoutTestOverlayInputV1(after),path);}
     const capability:RemoteExecutionPropertyV1={name:REMOTE_OPERATION_PROPERTY_V1,value:resolved.row.spec.capability},platform=[...checkoutTestPlatformV1(host,origin,pin),capability,{name:OFFLOAD_POLICY_V1.property.peak,value:String(remoteBudgetV1(resolved.row,input.budget).memoryMegabytes)}].sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
     let uploadStage:string|undefined;
     const phase=await runBoundedOffloadPhaseV1(signal=>(ports.ship??shipOffloadActionV1)({onStage:stage=>{uploadStage=stage;},spec:{files,arguments:[checkoutTestProgramV1()],environment:[],outputPaths:[],seconds},content:checkoutContentRecoveryV1(content,ports.now,ports.sleep,{retryStoreFull:input.id==="test-file"}),instance,platform,signal}),{cancelled,milliseconds:CHECKOUT_TEST_POLICY_V1.timeouts.uploadMilliseconds,discard:value=>{if(!("declined" in value))void value.release().catch(()=>{});}});
     if(phase.kind==="cancelled")return fault("cancelled",{operation:input.id});
     if(phase.kind==="timeout"){
      input.onDeclined?.(pin,"upload-timeout",uploadStage===undefined?undefined:{phase:"upload",reason:uploadStage});
      return fault("upload-timeout",{seconds:CHECKOUT_TEST_POLICY_V1.timeouts.uploadMilliseconds/1000});
     }
     if("declined" in phase.value){input.onDeclined?.(pin,"refused",{phase:"upload",reason:phase.value.declined,text:phase.value.detail});last=fault("unavailable",{detail:phase.value.detail});continue;}
     const built=phase.value,progress=createRemoteProgressV1(ports.now??Date.now);
     let execution,following:ReturnType<typeof followCheckoutTestChunksV1>|undefined;
     const begin=():void=>{
      if(following||cancelled.aborted)return;
      following=followCheckoutTestChunksV1({nonce:request.nonce,read:(hash,signal)=>(ports.readChunk??((key,abort)=>content.readActionResult(instance,key,abort)))(hash,signal),onText:(piece,worker)=>{input.onOutput?.(piece,worker);const latest=progress.push(piece);if(latest!==undefined)input.onProgress?.(latest,worker);},signal:cancelled,pollMilliseconds:CHECKOUT_TEST_POLICY_V1.stream.pollMilliseconds},target.kind==="worker"?reader:undefined);
      input.onAccepted?.(pin);
     };
     try{
      execution=await (ports.execute??executeOffloadV1)({deadlineMilliseconds:seconds*1000,executeMilliseconds:offloadExecuteBudgetMillisecondsV1(seconds),endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method:string,body:string)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,body)}),instance,action:built.digest,signal:cancelled,onStage:stage=>{if(stage==="EXECUTING")begin();},repair:(missing,signal)=>built.repair(missing,signal)});
     }finally{void built.release();await following?.stop();}
     if(execution.kind==="declined"){
      if(cancelled.aborted||execution.reason==="cancelled")return fault("cancelled",{operation:input.id});
      if(execution.phase==="scheduler-preparation"){input.onInfrastructureFailure?.(execution.phase);last=fault(execution.phase,{detail:execution.detail.slice(0,200)});continue;}
      const typed=remoteFaultOfLineV1(execution.detail);
      if(typed!==undefined){input.onDeclined?.(pin,RETRY_V1.has(typed.code)?typed.code:"refused",{phase:"execution",reason:execution.reason,faultCode:typed.code});last={kind:"fault",fault:typed,worker:pin};if(RETRY_V1.has(typed.code))continue;return last;}
      if(execution.reason==="infrastructure"){input.onInfrastructureFailure?.();last=fault("infrastructure",{detail:execution.detail.slice(0,200)});continue;}
      input.onDeclined?.(pin,"refused",{phase:"execution",reason:execution.reason,text:execution.detail});last=fault("unavailable",{detail:execution.detail.slice(0,200)});continue;
     }
     const outputs=await withDeadline(CHECKOUT_TEST_POLICY_V1.timeouts.downloadMilliseconds,cancelled,downloading=>(ports.read??readOffloadOutputsV1)(content,instance,execution.actionResult,"",[],downloading));
     if(outputs.stdout.length>policy.limits.maximumResultBytes)return{kind:"fault",fault:remoteFaultV1("too-large",{maximum:policy.limits.maximumResultBytes}),worker:pin};
     let parsed:unknown;
     try{parsed=JSON.parse(outputs.stdout.toString("utf8"));}catch{return fault("failed",{operation:input.id,code:outputs.exitCode,tail:outputs.stderr.toString("utf8").slice(-300)});}
     const invalid=remoteOperationProblemV1("Result",parsed);
     if(invalid!==undefined)return fault("failed",{operation:input.id,code:outputs.exitCode,tail:invalid.slice(0,200)});
     const result=parsed as RemoteOperationResultV1;
     if(result.origin!==pin||result.operation!==input.id)return fault("result-identity",{operation:input.id});
     if(result.fault!==undefined)return{kind:"fault",fault:result.fault,worker:result.origin};
     if(input.nativeSource){try{
      if(outputs.exitCode!==0||!result.nativeSignature)throw refuseBuildV1("invalid","remote-execution.signed-successful-action-required");
      const {verifyNativeSourceOutcomeV1}=await import("../🧾️native-source/🟦️.ts"),evidence=verifyNativeSourceOutcomeV1(input.nativeSource,request.nonce,nativeFile!,result),{nativeSourceSignatureTextV1,NATIVE_SOURCE_SIGNATURE_LABEL_V1}=await import("../🧾️native-source/🔏️signature/🟦️.ts"),text=nativeSourceSignatureTextV1(result.origin,result.operation,evidence);
      let verified:boolean;
      if(ports.nativeVerify)verified=await ports.nativeVerify(result.origin,text,result.nativeSignature);
      else{const {readFleetMachineV1,createFleetRegistryV1,fleetIdentityDirectoryV1,verifyFleetDocumentV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),{fleetStoreRootV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🟦️.ts"),machine=readFleetMachineV1(input.root),store=input.environment.SEMIO_FLEET_STORE_ROOT??fleetStoreRootV1(input.root);if(!machine||!store)throw refuseBuildV1("invalid","remote-execution.registered-fleet-verifier-required");const registry=createFleetRegistryV1({storeRoot:store,group:machine.group,pinsPath:join(fleetIdentityDirectoryV1(input.root),"pins-native-source.json")});verified=await verifyFleetDocumentV1(registry,result.origin,"worker",NATIVE_SOURCE_SIGNATURE_LABEL_V1,text,result.nativeSignature);}
      if(!verified)throw refuseBuildV1("invalid","remote-execution.worker-signature-differs");
     }catch{return fault("result-identity",{operation:input.id});}}
     const notice=checkoutTestLogNoticeV1(execution.actionResult.execution_metadata,input.language);
     if(notice!=="")input.onLogUploadRefused?.(notice,result.origin);
     const adopted=await adoptIfNamedV1(result.adoption,ports.adopt,cancelled);
     if(adopted!==undefined&&"fault" in adopted)return{kind:"fault",fault:adopted.fault,worker:result.origin};
     return{kind:"done",worker:result.origin,result,seconds:result.seconds,...adopted===undefined?{}:{adopted}};
    }finally{rmSync(staging,{recursive:true,force:true});}
   }finally{input.claim?.delete(pin);}
  }
  return last;
 }catch(error){
  if(cancelled.aborted)return fault("cancelled",{operation:input.id});
  if(error instanceof CheckoutReplicaObservationErrorV1){
   const code="unavailable";
   return {kind:"fault",fault:{code,en:remoteOperationTextV1("en","fault."+code,{detail:error.en}),de:remoteOperationTextV1("de","fault."+code,{detail:error.de})}};
  }
  const full=error instanceof RemoteExecutionContentErrorV1&&error.status===507;
  const code=full?FLEET_STORE_FULL_REASON_V1:"unavailable",limit=full?policy.limits.maximumTailCharacters:200;
  if(error instanceof RemoteExecutionContentErrorV1&&error.refusal&&error.status!==undefined){
   const {address,reason}=error.refusal,status=error.status;
   const text=(language:"en"|"de")=>{
    const summary=remoteOperationTextV1(language,"detail.content-http",{status,address});
    return remoteOperationTextV1(language,"fault."+code,{detail:(reason?summary+": "+reason:summary).slice(0,limit)});
   };
   return {kind:"fault",fault:{code,en:text("en"),de:text("de")}};
  }
  return fault(code,{detail:String((error as Error)?.message??error).slice(0,limit)});
 }
}

async function adoptIfNamedV1(adoption:RemoteAdoptionV1|undefined,port:RemoteAdoptPortV1|undefined,signal:AbortSignal):Promise<Readonly<{generation:number;digest:string}>|Readonly<{fault:RemoteFaultV1}>|undefined>{
 if(adoption===undefined||port===undefined)return undefined;
 const outcome=await adoptRemoteGenerationV1({adoption,port,signal});
 return outcome.ok?{generation:outcome.generation,digest:outcome.digest}:{fault:outcome.fault};
}
