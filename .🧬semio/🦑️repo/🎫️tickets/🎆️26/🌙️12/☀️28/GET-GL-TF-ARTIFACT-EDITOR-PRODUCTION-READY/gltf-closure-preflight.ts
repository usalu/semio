import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2] ?? process.cwd());
const dir = resolve(root, process.argv[3] ?? "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/📦️packages/🦀️rust");
const cfg = ["target_arch=wasm32", "target_os=wasi"];
const rows = await readRustSourceClosureV1([resolve(dir, "🦀️.rs")], root, cfg, async path => {
  try { return await readFile(path); }
  catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
}, { manifestDirectory: dir, generated: () => undefined }, undefined, false);
const counts = rustSourceCountsV1(rows);
const limits = { files: 32, bytes: 262144, lines: 4000 };
console.log(JSON.stringify({ root, cfg, counts, limits, advisory: true }));
if (counts.files > limits.files || counts.bytes > limits.bytes || counts.lines > limits.lines) process.exitCode = 1;
