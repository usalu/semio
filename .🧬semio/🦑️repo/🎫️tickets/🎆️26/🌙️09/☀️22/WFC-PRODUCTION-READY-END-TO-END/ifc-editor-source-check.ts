import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/";
for (const part of ["name-cas.rs", "🦀️.rs"]) for (const test of [false, true]) {
 const entry = base + part;
 try {
  const inputs = await readRustSourceClosureV1([entry], process.cwd(), ["target_arch=wasm32", "target_os=wasi", "target_env=p2", ...(test ? ["test"] : [])], async path => { try { return new Uint8Array(await readFile(path)); } catch (e) { if ((e as NodeJS.ErrnoException).code === "ENOENT") return null; throw e; } }, {manifestDirectory: dirname(resolve(entry)), generated: () => undefined});
  console.log(JSON.stringify({part, test, files: inputs.length}));
 } catch (e) { console.error(part, test, e); process.exitCode = 1; }
}
