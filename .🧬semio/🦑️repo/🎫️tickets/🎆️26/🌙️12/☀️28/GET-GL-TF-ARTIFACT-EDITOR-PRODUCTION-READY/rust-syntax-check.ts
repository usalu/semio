import assert from "node:assert/strict";
import Parser from "web-tree-sitter";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const files = process.argv.slice(2);
assert.ok(files.length, "Pass Rust source paths to check");
for (const path of files) {
  const tree = parser.parse(await Bun.file(path).text());
  const issues: string[] = [];
  const visit = (node: Parser.SyntaxNode): void => {
    if (node.type === "ERROR" || node.isMissing()) {
      issues.push(`${node.startPosition.row + 1}:${node.startPosition.column + 1} ${node.type} ${node.text.slice(0, 100)}`);
    } else if (node.hasError()) {
      node.children.forEach(visit);
    }
  };
  visit(tree.rootNode);
  assert.deepEqual(issues, [], path);
  tree.delete();
}
parser.delete();
console.log(`Parsed ${files.length} Rust source files without syntax errors.`);
