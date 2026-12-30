import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { browserCoreName, gzipCoreSuffix, isCompressedBrowserCore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts";
import { admitTranspileReceiptV1, selectedTranspileCoresV1, verifyPublishedCoresV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";

/** 🧬️ Verifies the production cohort's unpacked Wasm against the exact release optimization receipt. */
export async function requireOptimizedArchitectCoresV1(
  directory: string, paths: readonly string[], evidence: unknown, componentReceipt: Uint8Array, rawComponentSha256: string, signal?: AbortSignal,
): Promise<void> {
  const receipt = admitTranspileReceiptV1(evidence);
  if (receipt.profile !== "release" || receipt.optimization !== "applied") throw new Error("Architect production requires applied release optimization.");
  if (receipt.componentReceiptSha256 !== createHash("sha256").update(componentReceipt).digest("hex") ||
      receipt.rawComponentSha256 !== rawComponentSha256) throw new Error("Architect optimization evidence differs from the packed component receipt.");
  const cores = selectedTranspileCoresV1(receipt);
  const packed = paths.filter(path => browserCoreName.test(path) || isCompressedBrowserCore(path));
  if (packed.length !== cores.length || new Set(packed).size !== packed.length ||
      cores.some(core => /[/\\]/u.test(core.path) || !packed.includes(core.path + gzipCoreSuffix))) {
    throw new Error("Architect optimized core coverage differs from the packed cohort.");
  }
  const observed = [];
  for (const core of cores) {
    const hash = createHash("sha256");
    let bytes = 0;
    await pipeline(createReadStream(join(directory, core.path + gzipCoreSuffix)), createGunzip(), async input => {
      for await (const chunk of input) {
        bytes += chunk.length;
        if (bytes > core.bytes) throw new Error("Packed Architect core exceeds its optimized byte count.");
        hash.update(chunk);
      }
    }, { signal });
    observed.push({ path: core.path, bytes, sha256: hash.digest("hex") });
  }
  verifyPublishedCoresV1(receipt, observed);
}
