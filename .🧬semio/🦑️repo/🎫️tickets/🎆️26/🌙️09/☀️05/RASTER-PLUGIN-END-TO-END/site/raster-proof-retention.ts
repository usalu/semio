import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdtemp, readFile, readdir, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { StaticSiteReceipt } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";

/** 📦️ Atomically retains a tested candidate in a fresh ticket-owned folder. */
export async function retainRasterProof(candidate: string, generated: string, smoke: "passed" | "failed"): Promise<string> {
  const proof = await mkdtemp(join(generated, "poc-"));
  let retained = false;
  try {
    const status = smoke === "passed"
      ? "Raster proof passed: startup, PNG import, drawing, exact undo and redo. Full release acceptance is separate.\n"
      : "Raster startup smoke failed. Candidate retained for diagnosis.\n";
    await writeFile(join(proof, "RASTER-PROOF.txt"), status, { flag: "wx" });
    await rename(candidate, join(proof, "site"));
    retained = true;
    return join(proof, "site");
  } finally {
    if (!retained) await rm(proof, { recursive: true, force: true });
  }
}

/** 🔍️ Confirms the same managed files will be tested and published. */
export async function verifyRasterProofFiles(folder: string, receipt: StaticSiteReceipt, signal?: AbortSignal): Promise<void> {
  const pending = new Map(receipt.files.map(file => [file.path, file]));
  const verifyFolder = async (relative: string): Promise<void> => {
    signal?.throwIfAborted();
    for (const entry of await readdir(join(folder, relative), { withFileTypes: true })) {
      signal?.throwIfAborted();
      const path = relative ? `${relative}/${entry.name}` : entry.name;
      if (path === ".git" && entry.isDirectory()) continue;
      if (entry.isDirectory()) {
        await verifyFolder(path);
        continue;
      }
      if (!entry.isFile()) throw new Error(`Unexpected file type in Raster proof: ${path}`);
      if (path === "CNAME" || path === "README.md" || path === ".static-site.json") continue;
      const expected = pending.get(path);
      if (!expected) throw new Error(`Unexpected file in Raster proof: ${path}`);
      const hash = createHash("sha256");
      let bytes = 0;
      for await (const chunk of createReadStream(join(folder, path), { signal })) {
        bytes += chunk.length;
        if (bytes > expected.bytes) break;
        hash.update(chunk);
      }
      if (bytes !== expected.bytes || hash.digest("hex") !== expected.sha256) throw new Error(`Raster proof file changed: ${path}`);
      pending.delete(path);
    }
  };
  await verifyFolder("");
  if (pending.size) throw new Error(`Missing file in Raster proof: ${pending.keys().next().value}`);
  const embedded = JSON.parse(await readFile(join(folder, ".static-site.json"), { encoding: "utf8", signal }));
  assert.deepEqual(embedded, receipt, "Raster proof publication receipt changed");
}
