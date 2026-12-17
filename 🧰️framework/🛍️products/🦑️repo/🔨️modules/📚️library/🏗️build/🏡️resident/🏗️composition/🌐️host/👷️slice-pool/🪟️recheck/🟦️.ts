import {requireIssuedResourceControlInvocationV1,withIssuedResourceOperationV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🪟️ Runs the body as one issued operation of this graph load. */
export function withResidentSliceNativeRecheckV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,body:()=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 return withIssuedResourceOperationV1(control,body);
}
