import Parser from "web-tree-sitter";
import { readFile } from "node:fs/promises";
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const tree = parser.parse(await readFile(process.argv[2], "utf8"));
const errors = [];
function visit(node) { if (node.type === "ERROR" || node.isMissing()) errors.push({ type: node.type, line: node.startPosition.row + 1 }); for (const child of node.namedChildren) visit(child); }
visit(tree.rootNode);
console.log(JSON.stringify({ errors }));
if (errors.length) process.exitCode = 1;
