/** 🧭️ Tests local crate module closure with the same evaluator used by the native planner. */
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2]!);
const entries = JSON.parse(await readFile(process.argv[3]!, "utf8")) as { name: string; directory: string; entry: string; features: string[] }[];
const analyses = createRustSourceAnalysisV1(12 * 1024 * 1024);
const targets = {
  "wasm32-wasip2": ['target_arch=wasm32', 'target_os=wasi', 'target_env=p2', 'target_vendor=unknown', 'target_family=wasm', 'target_pointer_width=32', 'target_endian=little'],
  "aarch64-apple-darwin": ["unix", 'target_arch=aarch64', 'target_os=macos', 'target_env=', 'target_vendor=apple', 'target_family=unix', 'target_pointer_width=64', 'target_endian=little'],
};
const failures: { target: string; name: string; entry: string; error: string; values?: unknown }[] = [];
const read = async (path: string) => {
  try { return await readFile(path); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
};
let records = 0;
for (const [target, flags] of Object.entries(targets)) {
  for (const [index, item] of entries.entries()) {
    const cfg = [...flags, ...item.features.map(feature => "feature=" + feature)];
    try {
      const owned = { manifestDirectory: resolve(root, item.directory), generated() {} };
      records += (await readRustSourceClosureV1([resolve(root, item.entry)], root, cfg, read, owned, analyses)).length;
    } catch (error) {
      const itemError = error as Error & { key?: string; values?: unknown };
      failures.push({ target, name: item.name, entry: item.entry, error: itemError.key ?? itemError.message, values: itemError.values });
    }
    if ((index + 1) % 500 === 0) console.log(target, index + 1, "of", entries.length, "library roots");
  }
}
await writeFile(process.argv[4]!, JSON.stringify({ crates: entries.length, records, failures }, null, 2));
console.log(JSON.stringify({ crates: entries.length, records, failures: failures.length }));

if (failures.some(row => row.error !== "process.source.generated-needs-compiler")) process.exitCode = 1;
