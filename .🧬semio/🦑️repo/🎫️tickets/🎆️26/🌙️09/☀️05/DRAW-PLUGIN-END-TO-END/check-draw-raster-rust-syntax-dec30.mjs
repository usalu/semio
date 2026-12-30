import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

await Parser.init();
const grammar = await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const parser = new Parser();
parser.setLanguage(grammar);
for (const path of process.argv.slice(2)) {
  const tree = parser.parse(await readFile(path, "utf8"));
  const errors = [];
  if (tree.rootNode.hasError()) {
    const visit = node => {
      if (node.type === "ERROR" || node.isMissing()) errors.push(`${node.startPosition.row + 1}:${node.startPosition.column + 1} ${node.type} ${node.text.slice(0, 100)}`);
      else if (node.hasError()) for (const child of node.children) visit(child);
    };
    visit(tree.rootNode);
  }
  console.log(`${path}: ${errors.length ? errors.join("; ") : "Rust syntax parsed"}`);
  if (errors.length) process.exitCode = 1;
  tree.delete();
}
parser.delete();
