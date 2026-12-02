import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readdir } from "node:fs/promises";
import { join } from "node:path";

export type CoreReceipt = { url: string; status?: number; hash?: string; fulfilled?: boolean; browserStatus?: number; error?: string };

/** 🧾️ Requires each expected core and every successful browser delivery to match its verified digest. */
export function verifiedCoreReceipts(expected: Record<string, string>, expectedCores: readonly string[], served: Record<string, CoreReceipt[]>): boolean {
  return expectedCores.length > 0 && Object.keys(served).length === expectedCores.length && expectedCores.every(name => {
    const delivered = served[name]?.filter(receipt => receipt.status === 200 && receipt.browserStatus === 200 && receipt.fulfilled) ?? [];
    return delivered.length > 0 && delivered.every(receipt => receipt.hash === expected[name]);
  });
}

/** 🔎️ Hashes the component factories, binary modules and descriptors used by the PDF browser host. */
export async function productFingerprint(directory: string) {
  const artifacts = (await readdir(directory)).filter(name => name.endsWith(".wasm") || name.endsWith(".js") || name === "🔣️.json" || name === "🛂️.descriptor.semio").sort();
  return Object.fromEntries(await Promise.all(artifacts.map(async name => {
    const hash = createHash("sha256");
    for await (const chunk of createReadStream(join(directory, name))) hash.update(chunk);
    return [name, hash.digest("hex")];
  })));
}
