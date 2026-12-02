import { readRustSourceClosureV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
const root = process.cwd();
const paths = ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🔗opc-layer/📦️packages/🦀️rust/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📦️packages/🦀️rust/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/🦀️.rs"];
for (const path of paths) {
  const inputs = await readRustSourceClosureV1([path], root, ["target_arch=wasm32", "target_os=wasi", "target_env=p2"], async (name) => { try { return await readFile(name); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; } }, { manifestDirectory: dirname(resolve(path)), generated: () => {} });
  console.log(JSON.stringify({ path, files: inputs.length, bytes: inputs.reduce((sum, item) => sum + item.bytes, 0), lines: inputs.reduce((sum, item) => sum + item.activeLines, 0) }));
}
