import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import Parser from "web-tree-sitter";
const require = createRequire(import.meta.url);
await Parser.init();
const grammar = await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const parser = new Parser(); parser.setLanguage(grammar);
const root = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const files = ["✏️editor/🧩️entities/🦀️.rs", "✏️editor/👆️gestures/🧲️proximity-connect/🦀️.rs", "✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️3d/🪛️utilities/🔄️transform/🦀️.rs", "✏️editor/🧪️tests/🧪️transform-tool/🦀️.rs"];
let failures = 0;
for (const file of files) {
  const tree = parser.parse(readFileSync(root + file, "utf8"));
  const errors = [];
  const walk = node => { if (node.type === "ERROR" || node.isMissing()) errors.push(`${node.type}:${node.startPosition.row + 1}`); for (const child of node.namedChildren) walk(child); };
  walk(tree.rootNode); tree.delete();
  console.log(file, errors.length ? errors.join(", ") : "ok"); failures += errors.length;
}
if (failures) process.exitCode = 1;
