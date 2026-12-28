import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2] ?? process.cwd());
const entry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🦀️.rs";
const configurations = {
  wasi: ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"', 'target_pointer_width="32"', 'target_endian="little"'],
  native: ["unix", 'target_arch="aarch64"', 'target_os="macos"', 'target_family="unix"', 'target_pointer_width="64"', 'target_endian="little"'],
};
for (const [name, cfg] of Object.entries(configurations)) {
  const files = await readRustSourceClosureV1([entry], root, cfg, async path => {
    try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
  }, undefined, undefined, false);
  console.log(JSON.stringify({ root, name, counts: rustSourceCountsV1(files), files: files.filter(file => file.kind === "source").sort((a,b) => b.bytes - a.bytes).map(({ path, bytes, activeBytes, activeLines }) => ({ path, bytes, activeBytes, activeLines })) }));
}
