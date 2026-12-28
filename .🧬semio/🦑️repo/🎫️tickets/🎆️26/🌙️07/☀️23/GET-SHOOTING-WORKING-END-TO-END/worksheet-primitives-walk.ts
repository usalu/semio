import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = process.cwd();
const entry = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧩️worksheet-primitives/📦️packages/🦀️rust/🦀️.rs";
for (const cfg of [["unix", 'target_arch="aarch64"', 'target_os="macos"'], ["test", "unix", 'target_arch="aarch64"', 'target_os="macos"'], ['target_arch="wasm32"', 'target_os="wasi"']]) {
  const files = await readRustSourceClosureV1([entry], root, cfg, async path => {
    try { return await readFile(resolve(path)); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
  }, undefined, undefined, false);
  console.log(JSON.stringify({ cfg, count: files.length, files: files.map(file => file.path) }));
}
