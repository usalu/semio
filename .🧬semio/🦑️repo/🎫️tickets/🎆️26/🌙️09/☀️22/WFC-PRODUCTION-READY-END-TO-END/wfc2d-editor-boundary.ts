/** 📐️ Evaluates the actual WASI source boundary for the WFC2D editor and any declared companion crate. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2] ?? ".");
const variant = resolve(root, "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1");
const manifestDirectories = ["📦️packages/🦀️rust", ...process.argv.slice(3).filter(arg => !arg.startsWith("--"))];
const target = ["target_arch=wasm32", "target_os=wasi", "target_env=p2", "target_vendor=unknown", "target_family=wasm", "target_pointer_width=32", "target_endian=little"];
const analysis = createRustSourceAnalysisV1();
const report = [];
for (const name of manifestDirectories) {
  const directory = resolve(variant, name);
  const entry = resolve(directory, "🦀️.rs");
  const inputs = await readRustSourceClosureV1([entry], root, target, async path => {
    try { return await readFile(path); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, { manifestDirectory: dirname(entry), generated() {} }, analysis);
  const { files, bytes, lines, embedded } = rustSourceCountsV1(inputs);
  report.push({ name, files, bytes, lines, embedded });
  if (process.argv.includes("--detail")) for (const input of [...inputs].sort((a,b) => b.bytes-a.bytes)) console.log(input.bytes, input.activeLines, relative(variant, input.path));
}
console.log(JSON.stringify(report));
assert.ok(report.every(row => row.files <= 32 && row.bytes <= 262144 && row.lines <= 4000));
