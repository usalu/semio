/** 🧭 Map the sealed XLSX mutation metadata closure without invoking Cargo or rustc. */
import { readdir, readFile, stat, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";
const lane = ".cache/b/r/m/u/l/p027da7/prototype/build";
const root = join(lane, "semio-s-artifact-stdio-xlsx-base-mutations/e3dedc8f8c9cd1b9/out");
const base = join(lane, "semio-s-artifact-stdio-xlsx-base/3940f1b04ea24c41/out");
const mutationName = "semio_s_artifact_stdio_xlsx_base_mutations-096be6315be3add7";
const baseName = "semio_s_artifact_stdio_xlsx_base-438a1618a720233c";
const parse = async p => JSON.parse(await readFile(p, "utf8"));
const index = new Map();
for (const packageName of await readdir(lane)) {
  const packageDir = join(lane, packageName);
  if (!(await stat(packageDir)).isDirectory()) continue;
  for (const hash of await readdir(packageDir)) {
    const out = join(packageDir, hash, "out");
    let files;
    try { files = await readdir(out); } catch { continue; }
    for (const file of files) {
      if (!file.startsWith("lib") || !file.endsWith(".rmeta.semio-deps")) continue;
      const id = file.slice(3, -".rmeta.semio-deps".length);
      const metadata = await parse(join(out, file));
      const entries = index.get(id) ?? [];
      entries.push({ out, svh: metadata.svh, rlib: files.includes("lib" + id + ".rlib") });
      index.set(id, entries);
    }
  }
}
const mutations = await parse(join(root, "lib" + mutationName + ".rmeta.semio-deps"));
const baseDeps = await parse(join(base, "lib" + baseName + ".rmeta.semio-deps"));
const shared = baseDeps.dependencies.filter(([id]) => id === mutationName || id.startsWith("semio_os_kernel-") || id.startsWith("semio_s_artifact_stdio_xlsx_base_model-"));
const mapped = mutations.dependencies.map(([id, svh]) => ({ id, svh, matches: (index.get(id) ?? []).filter(entry => entry.svh === svh) }));
const artifact = join(root, "lib" + mutationName + ".rlib");
const expected = await parse(artifact + ".semio-key");
const actual = createHash("sha256").update(await readFile(artifact)).digest("hex");
const report = { lane, mutation: { id: mutationName, svh: mutations.svh, sha256: actual, keySha256: expected.sha256, shaMatches: actual === expected.sha256 }, base: { id: baseName, svh: baseDeps.svh, selectedDependencies: shared }, closureCount: mapped.length, matchedCount: mapped.filter(entry => entry.matches.length).length, unmatched: mapped.filter(entry => !entry.matches.length), mapped };
const output = process.argv[2];
if (!output) throw new Error("provide an output path inside the ticket generated folder");
await writeFile(output, JSON.stringify(report, null, 2) + "\n");
console.log(JSON.stringify({ shaMatches: report.mutation.shaMatches, closureCount: report.closureCount, matchedCount: report.matchedCount, unmatchedCount: report.unmatched.length, selectedDependencies: shared }));
