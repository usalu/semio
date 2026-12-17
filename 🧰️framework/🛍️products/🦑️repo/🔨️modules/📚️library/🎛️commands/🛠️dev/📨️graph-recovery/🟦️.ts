//! 🔐️ Binds graph recovery to the original managed child request.
import {resolve} from "node:path";
export function graphRecoveryAdmissionV1(segments:readonly string[],marker:string|undefined,workspace:string,caller:string):boolean{return segments.length===1&&segments[0]==="graph-recovery"&&marker==="1"&&resolve(workspace)===resolve(caller)}

import {callerOriginalRootV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {requireIssuedScriptInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
export function graphRecoveryInvocationAdmissionV1(invocation:ScriptInvocation,segments:readonly string[],marker:string|undefined,workspace:string):boolean{
 requireIssuedScriptInvocationV1(invocation);
 return graphRecoveryAdmissionV1(segments,marker,workspace,callerOriginalRootV1(invocation.capabilities));
}
