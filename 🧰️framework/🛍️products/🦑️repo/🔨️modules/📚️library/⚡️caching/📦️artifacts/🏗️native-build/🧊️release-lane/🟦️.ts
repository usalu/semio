import {resolve} from "node:path";
import {withExistingCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../📋️native-orchestration/📥️invocation/🟦️.ts";

declare const brand:unique symbol;
export type FrozenReleaseSourceLaneV1=Readonly<{readonly [brand]:true}>;
type Scope={invocation:ScriptInvocation;control:ResourceLeaseControl;workspace:string;sourceRoot:string;sourceDigest:string};
const scopes=new WeakMap<object,Scope>();

/** 🪪️ Requires the live frozen release cut held for exactly this invocation, bound to a descendant of the control that holds it. @see ../📸️ordinary-lane/🟦️.ts */
export function requireFrozenReleaseSourceLaneV1(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):Readonly<{sourceRoot:string;sourceDigest:string}>{
 const scope=value&&typeof value==="object"?scopes.get(value):undefined;
 if(!scope||scope.invocation!==invocation)throw Error("Live frozen release source custody required");
 requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlDescendantV1(scope.control,control);checkResourceLeaseControl(scope.control);checkResourceLeaseControl(control);
 if(!sameCallerCheckoutV1(readNativeCallerAuthorityV1(invocation.capabilities).original,scope.workspace))throw Error("Exact frozen release workspace required");
 return {sourceRoot:scope.sourceRoot,sourceDigest:scope.sourceDigest};
}

/** 🧊️ Holds the frozen release cut (root and digest) as a source-cut authority only while the release compiles from it. */
export async function withFrozenReleaseSourceLaneV1<T>(workspace:string,cut:Readonly<{root:string;digest:string}>,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(value:FrozenReleaseSourceLaneV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 if(workspace!==resolve(workspace)||cut.root!==resolve(cut.root)||workspace===cut.root||!sameCallerCheckoutV1(readNativeCallerAuthorityV1(invocation.capabilities).original,workspace)||typeof body!=="function")throw Error("Exact frozen release source and caller required");
 return withExistingCheckoutSnapshotV1(workspace,cut.root,control.signal,async snapshot=>{
  if(snapshot.root!==cut.root||snapshot.origin!==workspace||snapshot.digest!==cut.digest)throw Error("Exact frozen release checkout receipt required");
  const token=Object.freeze({}) as FrozenReleaseSourceLaneV1;scopes.set(token,{invocation,control,workspace,sourceRoot:snapshot.root,sourceDigest:snapshot.digest});
  try{const result=await body(token);requireFrozenReleaseSourceLaneV1(invocation,token,control);return result;}finally{scopes.delete(token);}
 });
}
