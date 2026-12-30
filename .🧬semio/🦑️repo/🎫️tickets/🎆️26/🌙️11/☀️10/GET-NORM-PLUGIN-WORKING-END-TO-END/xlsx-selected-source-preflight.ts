import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const scanner = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const base = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema");
const mount = "📦️packages/🦀️rust";
const packages = ["🧮️calculation/📋️shared-formula", "🗣️vocabulary", "🔺️diff/🪡️worksheet-edit/🧱️physical-foundation", "🔺️diff/🪡️worksheet-edit", "📸️snapshot", "📘️workbook-selection"];
const cfg = ['target_arch="wasm32"', 'target_family="wasm"', 'target_os="wasi"', 'target_env="p2"', 'target_endian="little"', 'target_pointer_width="32"'];
let failures = 0;
for (const name of packages) {
  const directory = join(base, name, mount);
  const manifest = await readFile(join(directory, "Cargo.toml"), "utf8");
  const section = manifest.split("[lib]")[1]?.split(/^\[/mu)[0];
  const entry = resolve(directory, /^path = "([^"]+)"$/mu.exec(section ?? "")?.[1] ?? "src/lib.rs");
  try {
    const inputs = await scanner.readRustSourceClosureV1([entry], root, cfg, async path => {
      try { return await readFile(path); } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
        throw error;
      }
    }, { manifestDirectory: directory, generated: () => undefined }, undefined, false);
    console.log(JSON.stringify({ package: name, entry: relative(root, entry), ...scanner.rustSourceCountsV1(inputs) }));
  } catch (error) {
    failures++;
    console.error(name, error instanceof Error ? error.message : String(error));
  }
}
if (failures) process.exitCode = 1;
