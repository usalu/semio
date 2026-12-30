import { resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2] ?? ".");
const crates = process.argv.slice(3);
if (!crates.length) throw Error("Provide at least one crate directory");
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"'];
const read = async (path: string) => {
  const file = Bun.file(path);
  return await file.exists() ? new Uint8Array(await file.arrayBuffer()) : null;
};
const observed = await Promise.all(crates.map(async (crate) => {
  const manifestDirectory = resolve(root, crate);
  const items = await readRustSourceClosureV1([resolve(manifestDirectory, "🦀️.rs")], root, cfg, read, { manifestDirectory });
  return { crate, ...rustSourceCountsV1(items) };
}));
for (const row of observed) console.log(JSON.stringify(row));
if (observed.some(({ lines }) => lines > 4_000)) process.exitCode = 1;
