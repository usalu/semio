/** 🧰 Checks parsed staged sources with independent TypeScript and Rust grammars. */
import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import Parser from "web-tree-sitter";

await Parser.init({
  locateFile: () => join(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm"),
});
const parser = new Parser();
const grammarFolder = dirname(Bun.resolveSync("tree-sitter-wasms/package.json", import.meta.dir));
parser.setLanguage(await Parser.Language.load(join(grammarFolder, "out", "tree-sitter-rust.wasm")));
const candidate = await Bun.file(new URL("./🗑️generated/draw-release-independent-syntax.json", import.meta.url)).json();
assert.equal(Object.keys(candidate).length, 4);
for (const [path, source] of Object.entries(candidate) as [string, string][]) {
  if (path.endsWith(".rs")) {
    const tree = parser.parse(source);
    try {
      assert.equal(tree.rootNode.hasError(), false, path);
    } finally {
      tree.delete();
    }
  } else {
    assert.equal(path.endsWith(".ts"), true);
    const result = ts.transpileModule(source, { fileName: path, reportDiagnostics: true });
    assert.deepEqual(result.diagnostics, [], path);
  }
  console.log(path);
}
parser.delete();
