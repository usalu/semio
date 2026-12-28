import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = process.cwd();
const entry = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🦀️.rs";
for (const cfg of [["target_arch=\"wasm32\"", "target_os=\"unknown\""], ["test", "target_arch=\"aarch64\"", "target_os=\"macos\""]]) {
  const files = await readRustSourceClosureV1([entry], root, cfg, async path => {
    try { return await readFile(resolve(path)); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
  }, undefined, undefined, false);
  if (!files.some(file => file.path.endsWith("🧾️mesh-preview-receipt.rs"))) throw new Error("Receipt absent from selected closure");
  console.log(JSON.stringify({ cfg, files: files.length, receipt: files.find(file => file.path.endsWith("🧾️mesh-preview-receipt.rs")) }));
}
