/** 🔍️ Parses the changed gradient Rust source with the repository's Rust grammar. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

await Parser.init({ locateFile: () => join(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm") });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json", import.meta.dir)), "out", "tree-sitter-rust.wasm")));
for (const path of Bun.argv.slice(2)) {
  const tree = parser.parse(await readFile(path, "utf8"));
  try {
    assert(!tree.rootNode.hasError(), path);
    console.log("Parsed", path);
  } finally {
    tree.delete();
  }
}
parser.delete();
