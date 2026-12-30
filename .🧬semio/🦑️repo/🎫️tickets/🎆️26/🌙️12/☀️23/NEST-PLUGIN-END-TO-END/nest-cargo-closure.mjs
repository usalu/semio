import { resolve } from "node:path";
import { manifestClosureV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";

const root = process.argv[2] ? resolve(process.argv[2]) : resolve(import.meta.dirname, "../../../../../../..");
const selections = {
  nest: "🌎️hub/🧩️compositions/🪺️nest/🧩️component/📦️packages/🦀️rust",
  emitter: "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust",
};
for (const [label, selected] of Object.entries(selections)) {
  try {
    const closure = manifestClosureV1(root, [selected], { scope: "package", tests: "all" });
    const matches = closure.crates.filter(row => /draco|gltf-model-snapshot/i.test(`${row.name} ${row.directory}`));
    console.log(JSON.stringify({ label, selected, crates: closure.crates.length, unsupported: closure.unsupported, matches }));
  } catch (error) {
    console.log(JSON.stringify({ label, selected, error: String(error) }));
  }
}
