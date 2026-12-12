const Parser = require("web-tree-sitter");
const fs = require("fs");
const path = require("path");
await Parser.init();
const language = await Parser.Language.load(".cache/b/d/m/j/82816453106c24a5663a/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm");
const parser = new Parser(); parser.setLanguage(language);
const source = fs.readFileSync(path.join(import.meta.dir, "ifc-bcf-paired-reader.rs"), "utf8");
const tree = parser.parse(source), errors = [];
function visit(node) {
  if (node.type === "ERROR" || node.isMissing()) errors.push(`${node.type}@${node.startPosition.row+1}:${node.startPosition.column+1}`);
  for (const child of node.children) visit(child);
}
visit(tree.rootNode);
if (errors.length) throw new Error(errors.join(", "));
console.log("Paired reader draft parses; typechecking remains outstanding");
