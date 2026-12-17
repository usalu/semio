/** 🧰 Parses the 12 coordinator-based activation source bodies. */
import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

await Parser.init({
  locateFile: () => join(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm"),
});
const parser = new Parser();
const folder = dirname(Bun.resolveSync("tree-sitter-wasms/package.json", import.meta.dir));
parser.setLanguage(await Parser.Language.load(join(folder, "out", "tree-sitter-rust.wasm")));
const rows = await Bun.file(new URL("./🗑️generated/draw-mounted-activation-parse-dec12.json", import.meta.url)).json();
assert.equal(Object.keys(rows).length, 12);
for (const [path, body] of Object.entries(rows) as [string, string][]) {
  const tree = parser.parse(body);
  try {
    assert.equal(tree.rootNode.hasError(), false, path);
  } finally {
    tree.delete();
  }
}
parser.delete();
console.log("Parsed 12 staged Rust activation sources");
