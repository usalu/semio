import Parser from "web-tree-sitter";
import { resolve } from "node:path";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve("node_modules", "tree-sitter-wasms", "out", "tree-sitter-rust.wasm")));

const good = parser.parse("pub fn valid() -> u32 { 42 }");
const invalid = parser.parse("pub fn not_valid( -> u32 }");
if (!good || !invalid || good.rootNode.hasError() || !invalid.rootNode.hasError()) {
  throw Error("Rust parser control failed");
}
good.delete();
invalid.delete();

const [stage, ...owners] = Bun.argv.slice(2);
if (!stage || !/^[a-z][a-z0-9-]*$/.test(stage) || owners.length === 0) throw Error("Expected stage and owner names");
const root = resolve(import.meta.dir, "🗑️generated", stage);
const rows: [string, string, string, string][] = JSON.parse(await Bun.file(resolve(root, "inventory.json")).text());
const paths = rows.filter(([path, , , owner]) => path.endsWith(".rs") && owners.includes(owner));
if (paths.length === 0) throw Error("No matching Rust sources");
for (const [sourcePath] of paths) {
  const path = resolve(root, "tree", sourcePath);
  const tree = parser.parse(await Bun.file(path).text());
  if (!tree) throw Error("No parse produced for " + path);
  const stack = [tree.rootNode];
  const errors = [];
  if (tree.rootNode.hasError()) {
    while (stack.length > 0) {
      const node = stack.pop()!;
      if (node.type === "ERROR" || node.isMissing()) {
        errors.push({ type: node.type, line: node.startPosition.row + 1, column: node.startPosition.column + 1 });
      } else if (node.hasError()) stack.push(...node.children);
    }
    process.exitCode = 1;
  }
  console.log(JSON.stringify({ path, syntaxErrors: errors }));
  tree.delete();
}
