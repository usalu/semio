import {setTimeout as delay} from "node:timers/promises";
import {acquireResourceLease,checkResourceLeaseControl,ResourceLeaseTimeoutErrorV1,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import bootSchema from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/🧬️schema/🔣️.json" with {type:"json"};

type Request=Readonly<{directory:string;resource:string;control:ResourceLeaseControl}>;
/** 🏷️ Names the independent producer pin checked by products retirement. */
export const productProducerResourceV1=(directory:string)=>bootSchema.definitions.Protocol.const.leakedImages.producerResourcePrefix+directory;
async function attempt(request:Request,mode:"shared"|"exclusive"){
 try{return await acquireResourceLease({directory:request.directory,resource:request.resource,mode,signal:request.control.signal,control:request.control,timeoutMs:0});}
 catch(error){checkResourceLeaseControl(request.control);if(error instanceof ResourceLeaseTimeoutErrorV1&&error.resource===request.resource)return undefined;throw error;}
}
/** 🤲️ Pins an active products producer without retaining the products image while it runs. */
export async function withProductProducerLifetimeV1<T>(request:Request,store:<U>(body:()=>Promise<U>)=>Promise<U>,body:()=>Promise<T>):Promise<T>{
 let lease:Awaited<ReturnType<typeof attempt>>;
 while(!lease){checkResourceLeaseControl(request.control);const candidate:{lease:Awaited<ReturnType<typeof attempt>>}={lease:undefined};try{await store(async()=>{candidate.lease=await attempt(request,"shared");});}catch(error){candidate.lease?.release();throw error;}lease=candidate.lease;if(!lease)await delay(100,undefined,{signal:request.control.signal});}
 try{return await body();}finally{lease.release();}
}
/** 🚧️ Tries a nonwaiting replacement claim, held until the replacement settles. */
export async function withProductRetirementExclusionV1<T>(request:Request,body:()=>Promise<T>):Promise<Readonly<{acquired:false}|{acquired:true;value:T}>>{
 const lease=await attempt(request,"exclusive");if(!lease)return Object.freeze({acquired:false});
 try{return Object.freeze({acquired:true,value:await body()});}finally{lease.release();}
}
