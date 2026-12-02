import {randomBytes} from "node:crypto";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetHeadersV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {remoteExecutionHostPropertiesV1,type RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import {remoteExecutionOriginV1} from "../../../🌡️load/🟦️.ts";
import {shipOffloadActionV1} from "../../📜️action/🟦️.ts";
import {executeOffloadV1,offloadExecuteBudgetMillisecondsV1,readOffloadOutputsV1,runBoundedOffloadPhaseV1} from "../../🔌️client/🟦️.ts";
import {openOffloadSessionV1,type OffloadSessionV1} from "../../🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutTestChunkKeyV1,checkoutTestOverlayInputV1,checkoutTestPlatformV1,checkoutTestProgramV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {followCheckoutTestChunksV1,type CheckoutTestPortsV1} from "../../🔬️checkout-test/🔌️client/🟦️.ts";
import {fleetCheckoutReplicaV1} from "../../🔬️checkout-test/🧭️replica/🟦️.ts";
import {adoptRemoteGenerationV1,type RemoteAdoptPortV1} from "../🧲️adopt/🟦️.ts";
import {createRemoteProgressV1,REMOTE_OPERATION_POLICY_V1 as policy,REMOTE_OPERATION_PROPERTY_V1,remoteFaultOfLineV1,remoteFaultV1,remoteOperationProblemV1,remoteOperationTableV1,resolveRemoteOperationV1,type RemoteAdoptionV1,type RemoteArgumentValueV1,type RemoteFaultV1,type RemoteOperationRequestV1,type RemoteOperationResultV1,type RemoteProgressV1,type RemoteTargetV1} from "../📐️policy/🟦️.ts";

/** 🧮️ One worker the selection may consider: unknown capabilities or headroom are not held against it (the worker decides authoritatively and refuses when it cannot). */
export type RemoteCandidateV1=Readonly<{origin:string;capabilities?:readonly string[];headroomMegabytes?:number}>;

/** 🎯️ Picks the workers to ask, in order. A named worker is asked alone (and only when it is among the Ready ones); `any` takes the Ready workers that are not known to lack the capability or the headroom, the most headroom first, never one that is claimed by another request of this run. Pure. */
export function selectRemoteWorkersV1(target:RemoteTargetV1,ready:readonly RemoteCandidateV1[],claimed:ReadonlySet<string>=new Set()):readonly string[]{
 if(target.kind==="worker")return ready.some(row=>row.origin===target.name)&&!claimed.has(target.name)?[target.name]:[];
 return ready.filter(row=>!claimed.has(row.origin)&&(row.capabilities===undefined||row.capabilities.includes(target.capability))&&(row.headroomMegabytes===undefined||row.headroomMegabytes>=target.headroomMegabytes)).sort((left,right)=>(right.headroomMegabytes??0)-(left.headroomMegabytes??0)||(left.origin<right.origin?-1:1)).map(row=>row.origin).slice(0,CHECKOUT_TEST_POLICY_V1.limits.maximumCandidates);
}

const RETRY_V1=new Set(["no-capability","no-headroom","not-ready","behind","base"]);

/** 🏁️ How a remote operation ended: done on a worker (with the structured result, bounded output tails and, for a sealed generation, the adopted digest), or a typed bilingual fault. */
export type RemoteOperationOutcomeV1=Readonly<{kind:"done";worker:string;result:RemoteOperationResultV1;seconds:number;adopted?:Readonly<{generation:number;digest:string}>}>|Readonly<{kind:"fault";fault:RemoteFaultV1;worker?:string}>;

/** 🔌️ The seams of one run: those of the checkout test (fake scheduler, store, clock, replica) plus the adoption of a sealed generation. */
export type RemoteOperationPortsV1=CheckoutTestPortsV1&Readonly<{adopt?:RemoteAdoptPortV1;candidates?:()=>Promise<readonly RemoteCandidateV1[]>;table?:ReturnType<typeof remoteOperationTableV1>}>;

/** 🚀️ Runs one catalogue operation on a fleet worker: resolves it against the catalogue first (a refused operation or argument never leaves this machine), ships the request as the one input file of the checkout test action pinned to one worker at a time (with the capability as platform property), follows the live output (progress with rate and eta to `onProgress`), cancels the worker's process tree when the signal aborts (the scheduler cancels the action, the worker stops its recorded pids), and answers the structured result or a typed fault; a result that names a sealed generation is adopted by its digest through `ports.adopt`. */
export async function runRemoteOperationV1(input:Readonly<{root:string;memoRoot:string;environment:Readonly<Record<string,string|undefined>>;id:string;arguments:Readonly<Record<string,RemoteArgumentValueV1>>;target:RemoteTargetV1;budget:Readonly<{seconds:number;memoryMegabytes:number}>;language:"en"|"de";overlay?:Readonly<{entries:RemoteOperationRequestV1["overlay"];bytes:ReadonlyMap<string,Uint8Array>}>;signal?:AbortSignal;claim?:Set<string>;onOutput?:(text:string,worker:string)=>void;onProgress?:(progress:RemoteProgressV1,worker:string)=>void;onAccepted?:(worker:string)=>void;ports?:RemoteOperationPortsV1}>):Promise<RemoteOperationOutcomeV1>{
 const ports=input.ports??{},cancelled=input.signal??new AbortController().signal,fault=(code:string,variables:Record<string,string|number>={}):RemoteOperationOutcomeV1=>({kind:"fault",fault:remoteFaultV1(code,variables)});
 const resolved=resolveRemoteOperationV1(ports.table??remoteOperationTableV1(),input.id,input.arguments);
 if(!resolved.ok)return{kind:"fault",fault:resolved.fault};
 try{
  const replica=ports.replica??fleetCheckoutReplicaV1(input.root);
  if(replica===undefined)return fault("unavailable",{detail:"no fleet"});
  const cut=await replica.cut();
  if(cut===undefined)return fault("unavailable",{detail:"no cut"});
  const ready=ports.candidates===undefined?(await replica.peers?.()??[]).map(origin=>({origin})):await ports.candidates(),workers=selectRemoteWorkersV1(input.target,ready,input.claim??new Set());
  if(workers.length===0)return fault("unavailable",{detail:input.target.kind==="worker"?input.target.name:input.target.capability});
  const session=await (ports.openSession??openOffloadSessionV1)({root:input.memoRoot,environment:input.environment,signal:cancelled});
  if("decline" in session)return session.decline==="cancelled"?fault("cancelled",{operation:input.id}):fault("unavailable",{detail:session.detail});
  const {endpoint,content,instance,executionToken,workspace}=session as OffloadSessionV1,origin=workspace===undefined?replica.origin:remoteExecutionOriginV1(workspace,input.environment),seconds=input.budget.seconds+CHECKOUT_TEST_POLICY_V1.timeouts.marginSeconds;
  let last:RemoteOperationOutcomeV1=fault("unavailable",{detail:"no worker"});
  for(const pin of workers){
   if(cancelled.aborted)return fault("cancelled",{operation:input.id});
   input.claim?.add(pin);
   try{
    const request:RemoteOperationRequestV1={version:1,kind:"operation",nonce:randomBytes(16).toString("hex"),operation:{id:input.id,arguments:input.arguments},target:input.target,cut,language:input.language,budget:input.budget,...input.overlay?.entries===undefined?{}:{overlay:input.overlay.entries}},problem=remoteOperationProblemV1("Request",request);
    if(problem!==undefined)return fault("refused-argument",{operation:input.id,detail:problem.slice(0,120)});
    const text=JSON.stringify(request);
    if(Buffer.byteLength(text)>policy.limits.maximumRequestBytes)return fault("refused-argument",{operation:input.id,detail:"size"});
    const staging=mkdtempSync(join(tmpdir(),"semio-remote-operation-"));
    try{
     const files=new Map<string,string>([[CHECKOUT_TEST_POLICY_V1.request.path,join(staging,"request.json")]]);
     writeFileSync(join(staging,"request.json"),text);
     for(const [after,bytes] of input.overlay?.bytes??[]){const path=join(staging,after);writeFileSync(path,bytes);files.set(checkoutTestOverlayInputV1(after),path);}
     const capability:RemoteExecutionPropertyV1={name:REMOTE_OPERATION_PROPERTY_V1,value:resolved.row.spec.capability},platform=[...checkoutTestPlatformV1(remoteExecutionHostPropertiesV1(),origin,pin),capability].sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
     const phase=await runBoundedOffloadPhaseV1(signal=>(ports.ship??shipOffloadActionV1)({spec:{files,arguments:[checkoutTestProgramV1()],environment:[],outputPaths:[],seconds},content,instance,platform,signal}),{cancelled,milliseconds:CHECKOUT_TEST_POLICY_V1.timeouts.uploadMilliseconds});
     if(phase.kind==="cancelled")return fault("cancelled",{operation:input.id});
     if(phase.kind==="timeout"||"declined" in phase.value){last=fault("unavailable",{detail:phase.kind==="timeout"?"upload":(phase.value as {detail:string}).detail});continue;}
     const built=phase.value,progress=createRemoteProgressV1(ports.now??Date.now);
     let execution,following:ReturnType<typeof followCheckoutTestChunksV1>|undefined;
     const begin=():void=>{input.onAccepted?.(pin);following??=followCheckoutTestChunksV1({nonce:request.nonce,read:(hash,signal)=>(ports.readChunk??((key,abort)=>content.readActionResult(instance,key,abort)))(hash,signal),onText:(piece,worker)=>{input.onOutput?.(piece,worker);const latest=progress.push(piece);if(latest!==undefined)input.onProgress?.(latest,worker);},signal:cancelled,pollMilliseconds:CHECKOUT_TEST_POLICY_V1.stream.pollMilliseconds});};
     try{
      execution=await (ports.execute??executeOffloadV1)({deadlineMilliseconds:seconds*1000,executeMilliseconds:offloadExecuteBudgetMillisecondsV1(seconds),endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method:string,body:string)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,body)}),instance,action:built.digest,signal:cancelled,onStage:stage=>{if(stage==="EXECUTING")begin();},repair:(missing,signal)=>built.repair(missing,signal)});
     }finally{void built.release();await following?.stop();}
     if(execution.kind==="declined"){
      if(cancelled.aborted||execution.reason==="cancelled")return fault("cancelled",{operation:input.id});
      const typed=remoteFaultOfLineV1(execution.detail);
      if(typed!==undefined){last={kind:"fault",fault:typed,worker:pin};if(RETRY_V1.has(typed.code))continue;return last;}
      last=fault("unavailable",{detail:execution.detail.slice(0,200)});continue;
     }
     const outputs=await (ports.read??readOffloadOutputsV1)(content,instance,execution.actionResult,"",[],AbortSignal.any([cancelled,AbortSignal.timeout(CHECKOUT_TEST_POLICY_V1.timeouts.downloadMilliseconds)]));
     if(outputs.stdout.length>policy.limits.maximumResultBytes)return{kind:"fault",fault:remoteFaultV1("too-large",{maximum:policy.limits.maximumResultBytes}),worker:pin};
     let parsed:unknown;
     try{parsed=JSON.parse(outputs.stdout.toString("utf8"));}catch{return fault("failed",{operation:input.id,code:outputs.exitCode,tail:outputs.stderr.toString("utf8").slice(-300)});}
     const invalid=remoteOperationProblemV1("Result",parsed);
     if(invalid!==undefined)return fault("failed",{operation:input.id,code:outputs.exitCode,tail:invalid.slice(0,200)});
     const result=parsed as RemoteOperationResultV1;
     if(result.fault!==undefined)return{kind:"fault",fault:result.fault,worker:result.origin};
     const adopted=await adoptIfNamedV1(result.adoption,ports.adopt,cancelled);
     if(adopted!==undefined&&"fault" in adopted)return{kind:"fault",fault:adopted.fault,worker:result.origin};
     return{kind:"done",worker:result.origin,result,seconds:result.seconds,...adopted===undefined?{}:{adopted}};
    }finally{rmSync(staging,{recursive:true,force:true});}
   }finally{input.claim?.delete(pin);}
  }
  return last;
 }catch(error){
  if(cancelled.aborted)return fault("cancelled",{operation:input.id});
  return fault("unavailable",{detail:String((error as Error)?.message??error).slice(0,200)});
 }
}

async function adoptIfNamedV1(adoption:RemoteAdoptionV1|undefined,port:RemoteAdoptPortV1|undefined,signal:AbortSignal):Promise<Readonly<{generation:number;digest:string}>|Readonly<{fault:RemoteFaultV1}>|undefined>{
 if(adoption===undefined||port===undefined)return undefined;
 const outcome=await adoptRemoteGenerationV1({adoption,port,signal});
 return outcome.ok?{generation:outcome.generation,digest:outcome.digest}:{fault:outcome.fault};
}
