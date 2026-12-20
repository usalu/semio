import type {FleetRegistryV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {verifyRetainedRustWorkerReceiptV1} from "../🧾️receipt/🟦️.ts";
import {retainedRustSelectorMaterialV1,type RetainedRustWorkerRequestV1} from "./📥️request.ts";
import {withRetainedRustWorkerOriginalV1} from "./🪪️original.ts";
import {runRetainedRustWorkerTestV1} from "./🎛️run.ts";

export type RetainedRustWorkerReceiptV1=Awaited<ReturnType<typeof runRetainedRustWorkerTestV1>>;

/** 🧾️ Closes the worker result against the signed request before releasing the result to its carrier. */
export async function verifyRetainedRustWorkerCompletionV1(request:RetainedRustWorkerRequestV1,receipt:RetainedRustWorkerReceiptV1,registry:FleetRegistryV1):Promise<void>{
 const {invocation}=receipt,{authority}=invocation;
 if(invocation.worker!==request.worker||invocation.nonce!==request.nonce||
  retainedRustSelectorMaterialV1(invocation.selector)!==retainedRustSelectorMaterialV1(request.selector)||
  authority.platform+"-"+authority.arch!==request.platform||authority.compiler.generation!==request.compilerGeneration||invocation.implementationDigest!==request.implementationDigest)throw Error("Retained Rust worker result differs from the signed request");
 await verifyRetainedRustWorkerReceiptV1(receipt,invocation,registry);
}

/** 🚪️ Runs one authenticated retained Rust job in the dedicated worker process. */
export function runRetainedRustWorkerSubmissionV1(workspace:string,bytes:Uint8Array,implementationDigest:string,signal:AbortSignal):Promise<RetainedRustWorkerReceiptV1>{
 return withRetainedRustWorkerOriginalV1(workspace,bytes,implementationDigest,signal,async(binding,invocation,control,registry)=>{
  const receipt=await runRetainedRustWorkerTestV1({workspace:binding.workspace,invocation,control});
  await verifyRetainedRustWorkerCompletionV1(binding.request,receipt,registry);
  control.signal.throwIfAborted();
  return receipt;
 });
}
