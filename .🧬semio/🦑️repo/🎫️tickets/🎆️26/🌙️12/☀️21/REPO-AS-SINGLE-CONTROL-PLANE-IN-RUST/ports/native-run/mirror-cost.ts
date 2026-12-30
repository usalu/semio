/** ⏱️ Times the mirror backend against the plain command on a synthetic tree of N declared files of 4 KiB: `bun mirror-cost.ts` from the repository root. */
import {mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join, resolve} from "node:path";

const {runReadOracleV1} = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️read-oracle/🟦️.ts"));
for (const count of [100, 1000, 10000]) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "ro-cost-"))), files = Array.from({length: count}, (_, index) => `src/${index % 100}/f${index}`);
  try {
    for (const file of files) { mkdirSync(join(root, file, ".."), {recursive: true}); writeFileSync(join(root, file), "x".repeat(4096)); }
    const command = ["/bin/sh", "-c", "cat src/0/f0 >/dev/null"];
    const times: number[] = [];
    for (let run = 0; run < 3; run++) {
      const before = performance.now();
      const report = await runReadOracleV1({version: 1, language: "en", root, cwd: "", allowed: files, ambient: [], names: [], command, environment: {}, rounds: 1, timeoutMs: 60000, backend: "auto", compare: "output"});
      if (report.verdict !== "clean") throw new Error(report.verdict);
      times.push((performance.now() - before) / 1000);
    }
    console.log(`${count} declared files: ${times.map((time) => time.toFixed(2)).join(" / ")} s`);
  } finally {
    rmSync(root, {recursive: true, force: true});
  }
}
