import { readFile, writeFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = process.cwd();
const curation = resolve(root, "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation");
const domain = resolve(curation, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/📦️packages/🦀️rust/Cargo.toml");
const manifest = async (path: string) => Bun.TOML.parse(await readFile(path, "utf8")) as { package?: { name?: string }; lib?: { path?: string }; workspace?: { dependencies?: Record<string, { path: string }> } };
const workspace = await manifest(resolve(curation, "Cargo.toml"));
const dependencies = ["semio-s-artifact-stdio-xlsx-base-io", "semio-s-artifact-stdio-xlsx-base-model"];
const manifests = [domain, ...dependencies.map(name => resolve(curation, workspace.workspace!.dependencies![name]!.path, "Cargo.toml"))];
const configurations = [
  ["target_arch=\"wasm32\"", "target_os=\"wasi\"", "target_family=\"wasm\"", "target_pointer_width=\"32\"", "target_endian=\"little\""],
  ["target_arch=\"aarch64\"", "target_os=\"macos\"", "target_family=\"unix\"", "target_pointer_width=\"64\"", "target_endian=\"little\"", "unix"],
];
const analysis = createRustSourceAnalysisV1(8388608);
const read = async (path: string) => {
  try { return await readFile(resolve(root, path)); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
};
const totals = [];
for (const path of manifests) {
  const declaration = await manifest(path);
  const entry = relative(root, resolve(dirname(path), declaration.lib?.path ?? "src/lib.rs"));
  for (const cfg of configurations) {
    const row = { crate: declaration.package?.name, target: cfg[0] + ":" + cfg[1] };
    try {
      const inputs = await readRustSourceClosureV1([entry], root, cfg, read, undefined, analysis, false);
      totals.push({ ...row, counts: rustSourceCountsV1(inputs) });
    } catch (error) {
      totals.push({ ...row, error: error instanceof Error ? error.message : String(error) });
    }
  }
}
await writeFile(process.argv[2]!, JSON.stringify(totals, null, 2) + "\n");
console.log(totals);
if (totals.some(row => "error" in row)) process.exitCode = 1;
