import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const example = new URL("../../../../../../../✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🗼️tower-stack/🖼️assets/🗼️tower-stack/🗣️.dsl.semio", import.meta.url);
const output = new URL("./🗑️generated/wfc3d-control-256.wfc3d", import.meta.url);
const source = readFileSync(example, "utf8");
const rows = Array.from({ length: 256 }, (_, i) => "  scenario-slot-" + String(i).padStart(3, "0") + " " + (i % 16 * 2) + " " + (Math.floor(i / 16) * 2) + " 0 1 1 1 _");
const pattern = /slots \[id:TEXT x:NUM y:NUM z:NUM width:NUM height:NUM depth:NUM pinned:TEXT\] \{[\s\S]*?\}\nedges \[id:TEXT from-slot-id:TEXT to-slot-id:TEXT relation:TEXT\] \{[\s\S]*?\}/u;
if (!pattern.test(source)) throw Error("Tower Stack DSL layout changed");
const result = source.replace(pattern, "slots [id:TEXT x:NUM y:NUM z:NUM width:NUM height:NUM depth:NUM pinned:TEXT] {\n" + rows.join("\n") + "\n}\nedges [id:TEXT from-slot-id:TEXT to-slot-id:TEXT relation:TEXT] {\n}");
mkdirSync(fileURLToPath(new URL("./🗑️generated/", import.meta.url)), { recursive: true });
writeFileSync(output, result);
console.log(fileURLToPath(output));
