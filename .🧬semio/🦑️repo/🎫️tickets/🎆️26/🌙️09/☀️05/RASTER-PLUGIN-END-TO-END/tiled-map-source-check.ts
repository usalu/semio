import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd();
for (const entry of process.argv.slice(2)) {
  const inputs = await readRustSourceClosureV1([resolve(entry)], root, ["target_arch=wasm32", "target_os=unknown", "target_family=wasm"], async path => { try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; } });
  console.log(entry, JSON.stringify(rustSourceCountsV1(inputs)));
}
