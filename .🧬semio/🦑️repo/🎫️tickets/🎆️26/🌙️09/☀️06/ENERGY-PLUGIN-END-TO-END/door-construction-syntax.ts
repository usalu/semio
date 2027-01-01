import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/";
for (const path of ["✨️derive/🌱️create/🧭️rules/🦀️.rs", "🧳️native-lifecycle/🌱️construction/🧱️create/✅️validation/🧭️rules/🦀️.rs", "🚪️door/🛎️create/🔺️diff/🦀️.rs", "🧳️native-lifecycle/✂️deletion/🦀️.rs", "🧳️native-lifecycle/✂️deletion/🛂️guard/🦀️.rs", "🧳️native-lifecycle/✂️deletion/🛂️guard/🚪️bay/🦀️.rs", "🧳️native-lifecycle/✂️deletion/🛂️guard/🚪️scalar/🦀️.rs", "🧳️native-lifecycle/✂️deletion/🛂️guard/🚪️construction/🦀️.rs", "✨️derive/✂️delete/🦀️.rs", "🚪️door/🗝️delete/🔺️diff/🦀️.rs", "🚪️door/🗝️delete/🛂️restore/🦀️.rs", "🚪️door/🦀️.rs", "🚪️door/🗝️delete/🧪️native/🦀️.rs", "🧳️native-lifecycle/🌱️construction/🧪️tests/🦀️.rs"]) {
 const tree = parser.parse(readFileSync(root + path, "utf8"));
 if (tree.rootNode.hasError()) {
  const errors: string[] = [];
  const walk = (node: any) => { if (node.type === "ERROR" || node.isMissing()) errors.push(`${node.startPosition.row+1}:${node.startPosition.column+1} ${node.type} ${node.text.slice(0,100)}`); for (const child of node.namedChildren) if (child.hasError() || child.isMissing()) walk(child); };
  walk(tree.rootNode); throw new Error("Rust syntax: " + path + ": " + errors.join("; "));
 }
}
for (const path of ["✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/🚪️door-check/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🔺️geometry-and-enclosure-factors/🦀️.rs"]) {
 const tree = parser.parse(readFileSync(path, "utf8"));
 if (tree.rootNode.hasError()) {
  const errors: string[] = [];
  const walk = (node: any) => { if (node.type === "ERROR" || node.isMissing()) errors.push(`${node.startPosition.row+1}:${node.startPosition.column+1} ${node.type} ${node.text.slice(0,100)}`); for (const child of node.namedChildren) if (child.hasError() || child.isMissing()) walk(child); };
  walk(tree.rootNode); throw new Error("Rust syntax: " + path + ": " + errors.join("; "));
 }
}
console.log("Parsed seventeen door construction, deletion, geometry and bay sources");
