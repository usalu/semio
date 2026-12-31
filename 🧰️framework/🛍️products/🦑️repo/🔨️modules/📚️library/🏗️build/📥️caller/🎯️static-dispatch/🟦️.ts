import {checkScriptInvocation,readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ArtifactPublicationOptions} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";

/** 🧷️ Runs an ordinary producer under its issued control; a scoped graph producer requires its own custody receiver. */
export async function withStaticProducerDispatchV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,onPublished:ArtifactPublicationOptions["onPublished"]|undefined,body:(control:ResourceLeaseControl,onPublished:ArtifactPublicationOptions["onPublished"]|undefined)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkScriptInvocation(invocation);checkResourceLeaseControl(control);
 const capabilities=readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {producerTask?:unknown;producerSourceGrant?:unknown};
 if(capabilities.producerTask!==undefined||capabilities.producerSourceGrant!==undefined){
  if(capabilities.producerTask===undefined||capabilities.producerSourceGrant===undefined)throw Error("Complete static producer graph custody required");
  const {withBuildStaticTaskSourceV1,recordStaticTaskGenerationV1}=await import("../🎯️static-task/🟦️.ts");
  return withBuildStaticTaskSourceV1(invocation,control,(token,actual)=>body(actual,async(generation,proof)=>{
   await recordStaticTaskGenerationV1(invocation,actual,token,proof);
   await onPublished?.(generation,proof);
  }));
 }
 const result=await body(control,onPublished);checkScriptInvocation(invocation);checkResourceLeaseControl(control);return result;
}
