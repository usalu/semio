import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const root = process.cwd();
const { createRustSourceAnalysisV1, readRustSourceClosureV1 } = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const units: { name: string; owner: string; paths: string[] }[] = await Bun.file(process.argv[2]).json();
const darwin = ["target_arch=\"aarch64\"", "target_os=\"macos\"", "target_family=\"unix\"", "target_pointer_width=\"64\"", "target_endian=\"little\"", "unix"];
const wasi = ["target_arch=\"wasm32\"", "target_os=\"wasi\"", "target_family=\"wasm\"", "target_pointer_width=\"32\"", "target_endian=\"little\"", "target_env=\"p2\""];
const cfg = process.argv[3] === "wasip2" ? wasi : darwin;
const analysis = createRustSourceAnalysisV1();
const content = new Map<string, Promise<Uint8Array | null>>();
const read = (path: string) => {
  let pending = content.get(path);
  if (!pending) {
    pending = readFile(path).catch((error: NodeJS.ErrnoException) => {
      if (error.code === "ENOENT") return null;
      throw error;
    });
    content.set(path, pending);
  }
  return pending;
};
let missing = 0;
for (const unit of units) {
  try {
    await readRustSourceClosureV1(unit.paths, root, cfg, read, {
      manifestDirectory: resolve(root, unit.owner), generated: () => {}, compilerGenerated: () => {},
    }, analysis, false);
  } catch (error) {
    missing++;
    console.log(unit.name, error instanceof Error ? error.message : String(error));
  }
}
console.log(`${units.length} local production package units, ${content.size} paths read, ${missing} refusals`);
process.exitCode = missing ? 1 : 0;
