import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/";
for (const part of ["✏️editor/📦️packages/🦀️rust/🦀️.rs", "🧬️schema/📦️packages/🦀️rust/🦀️.rs", "🧬️schema/📸️snapshot/📦️packages/🦀️rust/🦀️.rs", "🚪️io/🐉️draco/📦️packages/🦀️rust/🦀️.rs"]) {
 const entry=base+part;
 try { const inputs = await readRustSourceClosureV1([entry], process.cwd(), ["target_arch=wasm32", "target_os=wasi", "target_env=p2", "test"], async path => { try { return new Uint8Array(await readFile(path)); } catch (e) { if ((e as NodeJS.ErrnoException).code === "ENOENT") return null; throw e; } }, {manifestDirectory: dirname(resolve(entry)), generated: () => undefined});
 console.log(JSON.stringify({entry,files:inputs.length}));
 } catch (e) { console.error(entry, e); process.exitCode = 1; }
}
