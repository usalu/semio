import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import Parser from "web-tree-sitter";
const require = createRequire(import.meta.url);
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
for (const path of process.argv.slice(2)) {
  const tree = parser.parse(await readFile(path, "utf8"));
  try {
    assert.equal(tree.rootNode.hasError(), false, path);
    console.log("Parsed", path);
  } finally { tree.delete(); }
}
parser.delete();
