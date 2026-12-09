import {createHash} from "node:crypto";
import { refuseCachingV1 } from "../../📖️texts/🟦️.ts";

type Adopted=Readonly<{command:string;arguments:readonly string[];environment:Readonly<Record<string,string>>;implementation:string;text:()=>string}>;
export const retainedActorWorkerRoleV1="--semio-retained-actor-worker";
export const retainedActorBuildRoleV1="--semio-retained-actor-build";
export const retainedActorVerifyRoleV1="--semio-retained-actor-verify";

/** 🧵️ Projects one already-adopted captured command into the Bun worker's owned source channel. */
export function capturedBunWorkerEnvelopeV1(adopted:Adopted|undefined):Readonly<{command:string;arguments:readonly string[];environment:Readonly<Record<string,string>>;auxiliaryInput:Readonly<{version:1;text:string}>}>{
 if(!adopted||adopted.command!==process.execPath||!Array.isArray(adopted.arguments)||typeof adopted.text!=="function"||!/^[a-f0-9]{64}$/.test(adopted.implementation))throw refuseCachingV1("invalid","bundle.actual-adopted-captured-bun-worker-required");
 const text=adopted.text();if(typeof text!=="string"||Buffer.byteLength(text)>100663296||createHash("sha256").update(text).digest("hex")!==adopted.implementation)throw refuseCachingV1("invalid","bundle.exact-bounded-captured-bun-worker-source-required");
 return Object.freeze({command:adopted.command,arguments:Object.freeze([...adopted.arguments,retainedActorWorkerRoleV1]),environment:adopted.environment,auxiliaryInput:Object.freeze({version:1 as const,text})});
}
