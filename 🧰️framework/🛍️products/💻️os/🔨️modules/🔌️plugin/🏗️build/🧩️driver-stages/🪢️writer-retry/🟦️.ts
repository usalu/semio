import {rejectUnsettledArtifactCompilerTempfailV1,retryArtifactCompilerTempfailV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import {readSettledAdmissionWaitV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🔁️settled-wait/🟦️.ts";

/** 🪢️ Holds one authenticated writer across only settled admission waits; each attempt owns its own compute scope. */
export async function withRetainedComponentWriterV1<W,T>(ports:Readonly<{withWriter:(body:(writer:W)=>Promise<T>)=>Promise<T>;attempt:(writer:W)=>Promise<T>;check:()=>void;signal:AbortSignal;report?:(text:string)=>void;wait?:(milliseconds:number)=>Promise<void>}>):Promise<T>{
 return ports.withWriter(writer=>retryArtifactCompilerTempfailV1(async()=>{let value:T;try{value=await ports.attempt(writer);}catch(error){return rejectUnsettledArtifactCompilerTempfailV1(error);}const error=readSettledAdmissionWaitV1(value);if(error!==undefined)throw error;return value;},{check:ports.check,signal:ports.signal,...ports.report?{report:ports.report}:{},...ports.wait?{wait:ports.wait}:{}}));
}
