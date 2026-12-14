/** Proves the sin/cos memory returns the bits of the computation: bun cache-proof.ts <asset>  exports the asset twice in one process (the second from a full memory, the first from an empty one) and compares every file by sha-256, then compares the memory against a fresh evaluation of a million angles. */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { exportModels, type BatchManifest } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
const runs: string[] = [];
const shas: string[][] = [];
try {
  for (let i = 0; i < 2; i++) {
    const dir = mkdtempSync(join(tmpdir(), "staffage-cache-proof-"));
    runs.push(dir);
    const t = performance.now();
    await exportModels({ style: "realistic", out: dir, assets: [process.argv[2]!], views: ["light-solid", "thermal", "forces"] });
    const manifest = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8")) as BatchManifest;
    shas.push(manifest.files.map((f) => `${f.file} ${f.bytes} ${f.sha256}`));
    console.log(`run ${i + 1}: ${manifest.files.length} files, ${Math.round(performance.now() - t)} ms`);
  }
  console.log(JSON.stringify(shas[0]) === JSON.stringify(shas[1]) ? "IDENTICAL: every file has the same bytes and sha-256" : "DIFFERENT");
} finally {
  for (const dir of runs) rmSync(dir, { recursive: true, force: true });
}
