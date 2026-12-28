import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd();
const entry = "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️packages/🦀️rust/🦀️.rs";
for (const cfg of [["target_arch=\"wasm32\"", "target_os=\"wasi\"", "target_pointer_width=\"32\""], ["target_arch=\"aarch64\"", "target_os=\"macos\""]]) {
 const files = await readRustSourceClosureV1([entry], root, cfg, async p => { try { return await readFile(resolve(p)); } catch (e) { if ((e as NodeJS.ErrnoException).code === "ENOENT") return null; throw e; } }, undefined, undefined, false);
 if (!files.some(f => f.path.endsWith("🔗️sealed-shared-impl/🦀️.rs"))) throw Error("shared impl absent");
 console.log(JSON.stringify({cfg,files:files.length,sharedImpl:true}));
}
