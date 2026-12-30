import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/";
for (const entry of [base + "📦️packages/🦀️rust/🦀️.rs"]) for (const test of [false, true]) {
 const cfg = ["target_arch=wasm32", "target_os=wasi", "target_env=p2", ...(test ? ["test"] : [])];
 try { const inputs = await readRustSourceClosureV1([entry], process.cwd(), cfg, async path => { try { return new Uint8Array(await readFile(path)); } catch (e) { if ((e as NodeJS.ErrnoException).code === "ENOENT") return null; throw e; } }, {manifestDirectory: dirname(resolve(entry)), generated: () => undefined});
 console.log(JSON.stringify({entry,test,files:inputs.length}));
 } catch (e) { console.error(entry, test, e); process.exitCode = 1; }
}
