import { mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

/** 📦️ Atomically retains a passed candidate in a fresh ticket-owned folder. */
export async function retainRasterProof(candidate: string, generated: string): Promise<string> {
  const proof = await mkdtemp(join(generated, "poc-"));
  let retained = false;
  try {
    await writeFile(join(proof, "RASTER-PROOF.txt"), "Raster proof passed: startup, PNG import, drawing, exact undo and redo. Full release acceptance is separate.\n", { flag: "wx" });
    await rename(candidate, join(proof, "site"));
    retained = true;
    return join(proof, "site");
  } finally {
    if (!retained) await rm(proof, { recursive: true, force: true });
  }
}
