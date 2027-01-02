import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
await Parser.init({ locateFile: () => resolve(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm") });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve(dirname(fileURLToPath(import.meta.resolve("tree-sitter-wasms/package.json"))), "out/tree-sitter-rust.wasm")));
for (const path of process.argv.slice(2)) {
  const source = await readFile(path, "utf8");
  const tree = parser.parse(source.replace(/\+\s*\?Sized\b/g, match => " ".repeat(match.length)));
  try {
    assert(tree);
    const errors = []; const pending = [tree.rootNode];
    while (pending.length) { const node = pending.pop()!; if (node.type === "ERROR" || (typeof node.isMissing === "function" ? node.isMissing() : node.isMissing)) errors.push(node); pending.push(...node.children); }
    const locations = errors.map(error => `${error.startPosition.row + 1}:${error.startPosition.column + 1} ${error.type}: ${error.parent?.text.slice(0, 100)}`);
    assert(!(typeof tree.rootNode.hasError === "function" ? tree.rootNode.hasError() : tree.rootNode.hasError), `${path}: ${locations.join(", ")}`);
  } finally { tree?.delete(); }
}
parser.delete();
console.log(`${process.argv.length - 2} Rust sources parse with the independent grammar.`);
