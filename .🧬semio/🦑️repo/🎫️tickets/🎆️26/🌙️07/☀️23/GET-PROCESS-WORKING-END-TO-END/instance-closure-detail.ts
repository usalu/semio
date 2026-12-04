/** 📏️ Measures exact source closure including active lines. */
import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = resolve(process.argv[2]!);
for (const [name, manifest] of [
  ["instance-app", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📦️packages/🦀️rust/Cargo.toml"],
  ["instance-children", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📦️packages/🦀️rust/Cargo.toml"],
]) {
  const directory = dirname(resolve(root, manifest));
  const parsed = Bun.TOML.parse(await Bun.file(resolve(root, manifest)).text()) as { lib: { path: string } };
  for (const cfg of [["target_arch=\"wasm32\"", "target_os=\"wasi\""], ["test", "target_arch=\"wasm32\"", "target_os=\"wasi\"", "feature=\"artifact-app-testing\""]]) {
    const files = await readRustSourceClosureV1([resolve(directory, parsed.lib.path)], root, cfg, async path => { try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; } }, { manifestDirectory: directory, generated: () => undefined });
    console.log(JSON.stringify({name, cfg, files: files.length, bytes: files.reduce((a, f) => a + f.bytes, 0), activeLines: files.reduce((a, f) => a + f.activeLines, 0)}));
  }
}
