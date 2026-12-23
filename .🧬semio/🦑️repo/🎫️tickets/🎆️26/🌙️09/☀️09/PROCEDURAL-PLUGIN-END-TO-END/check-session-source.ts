import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = process.cwd();
const manifestDirectory = resolve("✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust");
for (const cfg of [[], ["test"]]) {
  const rows = await readRustSourceClosureV1([resolve(manifestDirectory, "🦀️.rs")], root, cfg, async path => {
    try { return await readFile(path); }
    catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
  }, {manifestDirectory});
  console.log(cfg, rows.length, rows.reduce((total, row) => total + row.bytes, 0));
  for (const row of rows) console.log(row.bytes, row.path);
}
