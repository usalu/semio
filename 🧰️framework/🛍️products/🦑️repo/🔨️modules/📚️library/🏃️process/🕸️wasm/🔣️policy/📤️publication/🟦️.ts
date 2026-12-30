import {recordStoreContentV1} from "../../../../🏗️build/🧾️store-receipt/🟨️.mjs";
import {artifactReceiptLocationV1} from "../../../../⚡️caching/📦️artifacts/🧾️receipt-path/🟦️.ts";

/** 📦️ Validates the produced WASM package and carries its physical recheck to the publication commit. */
export async function validateAndPublishWasmV1<T>(
  consume: () => Promise<T>,
  recheck: () => Promise<void>,
  publish: (beforeCommit: () => Promise<void>) => Promise<void>,
): Promise<T> {
  const value = await consume();
  await recheck();
  await publish(recheck);
  await recheck();
  return value;
}

/** 🧾️ Whether the discovery of a WASM build is recorded in its package manifest: only when the build read the live workspace itself, because a settled snapshot root holds a lock the live workspace may no longer hold, so its receipt would vouch for bytes the workspace does not have.
 * @see ./🧪️tests/🟦️.test.ts */
export function ordinaryWasmDiscoveryRecordV1(workspace: string, root: string): boolean {
  return workspace === root;
}

/** 🧾️ Records the complete staged package, including its artifact manifest, into the declared task receipt. */
export async function recordPublishedWasmV1(caller:unknown,workspace:string,directory:string,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<void>{
 const receipt=artifactReceiptLocationV1(caller,workspace,directory,"products");
 await recordStoreContentV1({workspaceRoot:receipt.workspace,environment,paths:[receipt.path]});
}
