import {resolve} from "node:path";
import {withExistingCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../📋️native-orchestration/📥️invocation/🟦️.ts";

declare const brand:unique symbol;
export type OrdinaryDescriptorLaneV1=Readonly<{readonly [brand]:true}>;
type Scope={invocation:ScriptInvocation;control:ResourceLeaseControl;workspace:string;sourceRoot:string;sourceDigest:string};
const scopes=new WeakMap<object,Scope>();

/** 🪪️ Requires the exact live held checkout and descendant invocation for lane identity only. */
export function requireOrdinaryDescriptorLaneV1(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):Readonly<{sourceRoot:string;sourceDigest:string}>{
 const scope=value&&typeof value==="object"?scopes.get(value):undefined;
 if(!scope||scope.invocation!==invocation)throw Error("Live ordinary descriptor lane custody required");
 requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlDescendantV1(scope.control,control);checkResourceLeaseControl(scope.control);checkResourceLeaseControl(control);
 if(!sameCallerCheckoutV1(readNativeCallerAuthorityV1(invocation.capabilities).original,scope.workspace))throw Error("Exact descriptor lane workspace required");
 return {sourceRoot:scope.sourceRoot,sourceDigest:scope.sourceDigest};
}

/** 📸️ Borrows a verified checkout only while selecting its descriptor prerequisite. */
export async function withOrdinaryDescriptorLaneV1<T>(workspace:string,sourceRoot:string,digest:string,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(value:OrdinaryDescriptorLaneV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 if(workspace!==resolve(workspace)||sourceRoot!==resolve(sourceRoot)||workspace===sourceRoot||!sameCallerCheckoutV1(readNativeCallerAuthorityV1(invocation.capabilities).original,workspace)||typeof body!=="function")throw Error("Exact ordinary descriptor source and caller required");
 return withExistingCheckoutSnapshotV1(workspace,sourceRoot,control.signal,async snapshot=>{
  if(snapshot.root!==sourceRoot||snapshot.origin!==workspace||snapshot.digest!==digest)throw Error("Exact descriptor checkout receipt required");
  const token=Object.freeze({}) as OrdinaryDescriptorLaneV1;scopes.set(token,{invocation,control,workspace,sourceRoot,sourceDigest:snapshot.digest});
  try{const result=await body(token);requireOrdinaryDescriptorLaneV1(invocation,token,control);return result;}finally{scopes.delete(token);}
 });
}
