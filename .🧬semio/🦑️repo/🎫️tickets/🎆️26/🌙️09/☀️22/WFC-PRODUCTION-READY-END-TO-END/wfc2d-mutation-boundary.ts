/** 📐️ Evaluates the actual WASI source boundary for WFC2D mutation owners. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2] ?? ".");
const mutationRoot = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const target = ["target_arch=wasm32", "target_os=wasi", "target_env=p2", "target_vendor=unknown", "target_family=wasm", "target_pointer_width=32", "target_endian=little"];
const analysis = createRustSourceAnalysisV1();
const report = [];
for (const name of ["📌️pin-slot", ".", "🧰️authoring"]) {
  const directory = resolve(root, mutationRoot, name, "📦️packages/🦀️rust");
  const entry = resolve(directory, "🦀️.rs");
  if (name === "🧰️authoring" && !(await Bun.file(entry).exists()) && process.argv.includes("--baseline")) continue;
  const inputs = await readRustSourceClosureV1([entry], root, target, async path => {
    try { return await readFile(path); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, { manifestDirectory: directory, generated() {} }, analysis);
  const { files, bytes, embedded } = rustSourceCountsV1(inputs);
  report.push({ name, files, bytes, embedded });
}
console.log(JSON.stringify(report));
assert.ok(report.every(row => row.files <= 32 && row.bytes <= 262144));
