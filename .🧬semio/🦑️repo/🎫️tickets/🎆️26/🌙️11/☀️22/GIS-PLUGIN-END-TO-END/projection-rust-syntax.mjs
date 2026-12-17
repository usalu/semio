import Parser from "web-tree-sitter";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

await Parser.init();
const language = await Parser.Language.load(resolve(process.env.SEMIO_PROJECTION_ROOT ?? ".", "node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const parser = new Parser();
parser.setLanguage(language);
let failures = 0;
for (const path of process.argv.slice(2)) {
  const tree = parser.parse(readFileSync(path, "utf8"));
  if (tree.rootNode.hasError()) {
    failures++;
    const errors = [];
    const visit = node => { if (node.type === "ERROR" || node.isMissing()) errors.push(`${node.type}@${node.startPosition.row + 1}:${node.startPosition.column + 1}`); else for (const child of node.namedChildren) if (child.hasError()) visit(child); };
    visit(tree.rootNode);
    console.error(`${path}: ${errors.join(", ")}`);
  }
}
if (failures) process.exit(1);
console.log(`Parsed ${process.argv.length - 2} Rust sources`);
