/** 🧪️ Inspect the scoped WASI source closures with tests enabled, without compiling. */
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd();
const entries = JSON.parse(await readFile(process.argv[2]!, "utf8")) as { name: string; directory: string; entry: string; features: string[] }[];
const analyses = createRustSourceAnalysisV1(12 * 1024 * 1024);
const failures: unknown[] = [];
for (const item of entries) {
  const cfg = ["test", 'target_arch=wasm32', 'target_os=wasi', 'target_env=p2', 'target_vendor=unknown', 'target_family=wasm', 'target_pointer_width=32', 'target_endian=little', ...item.features.map(f => "feature=" + f)];
  try {
    const read = async (path: string) => { try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; } };
    const files = await readRustSourceClosureV1([resolve(root, item.entry)], root, cfg, read, { manifestDirectory: resolve(root, item.directory), generated() {} }, analyses);
    console.log(JSON.stringify({name:item.name,files:files.length}));
  } catch (error) {
    const e = error as Error & {key?: string; values?: unknown};
    failures.push({name:item.name,error:e.key ?? e.message,values:e.values});
  }
}
console.log(JSON.stringify({failures}));
if (failures.length) process.exitCode = 1;
