/** 🔄️ Serving never trusts a published activation receipt blindly: when its artifact digests no longer match the built module bytes, the affected components are re-activated once, and what still differs afterwards is refused.
 * @see ../🪪️instance/🟦️.ts */
import { join } from "node:path";
import type { ActivationReceipt } from "../🟦️.ts";
import { activationArtifactDigestV1, activationComponentDigestV1, activationSupportDigestV1 } from "../🔖️identity/🟦️.ts";

/** 🔎️ Lists the receipt components whose current module bytes, support bytes or font no longer hash to the receipt digest. */
export async function staleActivationComponentsV1(input: Readonly<{ moduleRoot: string; fontAsset: string; receipt: ActivationReceipt; directoryName: (pluginId: string) => string; signal?: AbortSignal }>): Promise<readonly string[]> {
  const supportDigest = await activationSupportDigestV1(input.moduleRoot, input.fontAsset, input.signal), stale: string[] = [];
  for (const row of input.receipt.plugins) {
    const digest = await activationComponentDigestV1(join(input.moduleRoot, input.directoryName(row.pluginId)), input.signal);
    if (activationArtifactDigestV1(supportDigest, digest) !== row.artifactSha256) stale.push(row.pluginId);
  }
  return stale;
}

/** 🔁️ Returns a receipt that matches the built bytes: a stale one triggers exactly one re-activation, and a receipt that still differs is refused, never served. */
export async function currentActivationReceiptV1(input: Readonly<{ read: () => ActivationReceipt; stale: (receipt: ActivationReceipt) => Promise<readonly string[]>; activate: (stale: readonly string[]) => Promise<void>; report?: (stale: readonly string[]) => void }>): Promise<ActivationReceipt> {
  let receipt = input.read(), stale = await input.stale(receipt);
  if (!stale.length) return receipt;
  input.report?.(stale);
  await input.activate(stale);
  receipt = input.read(); stale = await input.stale(receipt);
  if (stale.length) throw Error(`Activation artifact differs: ${stale.join(", ")}`);
  return receipt;
}
