import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";
import{randomBytes}from"node:crypto";
import{validateJsonSchemaSubset}from"../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{attachHostCapacityProcessV1,readLiveHostGrantV1,verifyHostCapacityAttachmentV1,type HostCapacityHandleV1,type HostCapacityPolicyV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};
type Offer=Readonly<{version:1;kind:"capacity-offer"|"capacity-verified";pid:number;grant:string;nonce:string;megabytes:number}>;
type WorkerPort=Readonly<{pid:number;send:(message:Offer)=>unknown;listen:(handler:(message:unknown)=>void)=>()=>void;stop:()=>Promise<void>}>;
/** 🎲️ Mints a per-worker attachment challenge before starting the process. */
export const newCapacityChallengeV1=():string=>randomBytes(16).toString("hex");
/** 📎️ Confirms the child itself is named by a live retained graph grant. */
export function acceptCapacityOfferV1(value:unknown,pid:number,nonce:string,environment:Readonly<Record<string,string|undefined>>,policy:HostCapacityPolicyV1):Offer|undefined{
 if(validateJsonSchemaSubset(schema,value).length)return undefined;
 const row=value as Offer;if(row.kind!=="capacity-offer"||row.pid!==pid||row.nonce!==nonce||!verifyHostCapacityAttachmentV1(environment,row.grant,pid,policy,row.megabytes))return undefined;
 return{...row,kind:"capacity-verified"};
}
/** 🤝️ Holds the Original and grant until the named worker independently verifies its attachment. */
export async function handoffCapacityV1(original:ScriptInvocation,control:ResourceLeaseControl,grant:HostCapacityHandleV1,environment:Readonly<Record<string,string|undefined>>,policy:HostCapacityPolicyV1,worker:WorkerPort,release:()=>void,timeoutMilliseconds:number,nonce:string):Promise<void>{
 try{
  requireIssuedResourceControlInvocationV1(control,original);checkResourceLeaseControl(control);checkScriptInvocation(original);
  const row=readLiveHostGrantV1(environment,grant.id,policy);
  if(!Number.isSafeInteger(worker.pid)||worker.pid<1||!Number.isSafeInteger(timeoutMilliseconds)||timeoutMilliseconds<1||!row||row.pid!==process.pid||grant.inherited||grant.adopted||grant.bypassed||grant.reservedMegabytes<=0||row.reservedMegabytes<grant.reservedMegabytes)throw refuseBuildV1("invalid","resident.independent-live-graph-grant-required");
  const offer:Offer={version:1,kind:"capacity-offer",pid:worker.pid,grant:grant.id,nonce,megabytes:grant.reservedMegabytes};
  if(validateJsonSchemaSubset(schema,offer).length||!attachHostCapacityProcessV1({...environment,SEMIO_HOST_CAPACITY_GRANT:grant.id},worker.pid)||!verifyHostCapacityAttachmentV1(environment,grant.id,worker.pid,policy,grant.reservedMegabytes))throw refuseBuildV1("invalid","resident.worker-capacity-attachment-required");
  await new Promise<void>((resolve,reject)=>{
   let done=false,sent=false,off=()=>{},timer:ReturnType<typeof setTimeout>|undefined;
   const finish=(error?:unknown)=>{if(done)return;done=true;clearTimeout(timer);control.signal.removeEventListener("abort",aborted);off();error===undefined?resolve():reject(error);};
   const aborted=()=>finish(control.signal.reason??refuseBuildV1("failed","resident.handoff-cancelled"));
   off=worker.listen(message=>{if(!sent||validateJsonSchemaSubset(schema,message).length)return;const ack=message as Offer;if(ack.kind!=="capacity-verified")return;if(ack.pid!==offer.pid||ack.grant!==offer.grant||ack.nonce!==offer.nonce||ack.megabytes!==offer.megabytes)finish(refuseBuildV1("invalid","resident.worker-capacity-acknowledgement-mismatch"));else finish();});
   if(done){off();return;}timer=setTimeout(()=>finish(refuseBuildV1("failed","resident.worker-capacity-acknowledgement-timed-out")),timeoutMilliseconds);
   control.signal.addEventListener("abort",aborted,{once:true});if(control.signal.aborted){aborted();return;}try{sent=true;if(worker.send(offer)===false)finish(refuseBuildV1("failed","resident.worker-capacity-offer-failed"));}catch(error){finish(error);}
  });
  checkResourceLeaseControl(control);checkScriptInvocation(original);if(!verifyHostCapacityAttachmentV1(environment,grant.id,worker.pid,policy,grant.reservedMegabytes))throw refuseBuildV1("failed","resident.worker-capacity-grant-ended");
 }catch(error){try{await worker.stop();}catch(failure){throw new AggregateError([error,failure],"Worker stop failed; capacity remains held");}release();throw error;}
}
