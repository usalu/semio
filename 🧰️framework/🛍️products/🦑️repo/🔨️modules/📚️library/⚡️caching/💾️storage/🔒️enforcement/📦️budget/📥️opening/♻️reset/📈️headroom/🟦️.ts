import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {repositoryCacheBudgetV1,repositoryPartitionHeadroomPlanV1} from "../../../🟦️.ts";
import {ELASTIC_HEADROOM_PROTOCOL_V1,ElasticHeadroomRefusedErrorV1,type ElasticHeadroomReasonV1} from "../../../📐️elastic/🚦️headroom/🟦️.ts";
import {growElasticImageToV1} from "../🧰️maintenance/🟦️.ts";

/** 🪂️ Grows the elastic image of a partition once, for a gate that found fewer free bytes than it requires: the caller has closed the image, so this waits (bounded, cancellable) for running commands to release it, grows it in place to the planned size and returns; it refuses only when the host disk cannot provide the space, the image maximum is reached, the platform cannot grow in place or the bounded wait elapsed, and every refusal names the free bytes of the host and the image maximum in English and German. @see ../../../📐️elastic/🚦️headroom/🟦️.ts */
export async function growElasticImageForHeadroomV1(workspace:string,control:ResourceLeaseControl,partition:"graph"|"products",shortfall:Readonly<{requiredBytes:number;availableBytes:number}>):Promise<void>{
 checkResourceLeaseControl(control);
 const plan=repositoryPartitionHeadroomPlanV1(workspace,partition,shortfall.availableBytes,shortfall.requiredBytes),refuse=(reason:ElasticHeadroomReasonV1,hostFreeBytes:number|undefined,imageMaximumBytes:number)=>new ElasticHeadroomRefusedErrorV1(reason,{partition,availableBytes:shortfall.availableBytes,requiredBytes:shortfall.requiredBytes,hostFreeBytes,imageMaximumBytes});
 if(plan.kind==="admit")return;
 if(plan.kind==="refuse")throw refuse(plan.reason,plan.hostFreeBytes,plan.imageMaximumBytes);
 const directory=repositoryCacheBudgetV1(workspace).partitions[partition].directory,outcome=await growElasticImageToV1(workspace,control,directory,plan.targetBytes,ELASTIC_HEADROOM_PROTOCOL_V1.growWaitMilliseconds);
 if(outcome===true)return;
 throw refuse(outcome==="held"?"held":"grow-unsupported",plan.hostFreeBytes,plan.imageMaximumBytes);
}
