import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const entries = [root + "🧬️schema/🧬️mutations/🧭️selection/🦀️.rs", root + "✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🧵️gestures/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🦀️.rs"];
for (const entry of entries) {
 const inputs = await readRustSourceClosureV1([entry], process.cwd(), ["target_arch=wasm32", "target_os=wasi", "target_env=p2"], async path => { try { return new Uint8Array(await readFile(path)); } catch (e) { if ((e as NodeJS.ErrnoException).code === "ENOENT") return null; throw e; } }, {manifestDirectory: dirname(resolve(entry)), generated: () => undefined});
 console.log(entry, inputs.length);
}
