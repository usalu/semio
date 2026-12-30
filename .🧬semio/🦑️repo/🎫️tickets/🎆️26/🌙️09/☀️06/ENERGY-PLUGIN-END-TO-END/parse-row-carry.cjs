const Parser = require("web-tree-sitter");
const fs = require("node:fs");
(async () => {
 await Parser.init();
 const language = await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm");
 const parser = new Parser();
 parser.setLanguage(language);
 const tree = parser.parse(fs.readFileSync(process.argv[2], "utf8"));
 const errors = [];
 function walk(node) {
  if (node.type === "ERROR" || node.isMissing()) errors.push({start: node.startPosition, end: node.endPosition, text: node.text});
  for (const child of node.children) walk(child);
 }
 walk(tree.rootNode);
 console.log(JSON.stringify(errors));
 if (errors.length) process.exitCode = 1;
})();
