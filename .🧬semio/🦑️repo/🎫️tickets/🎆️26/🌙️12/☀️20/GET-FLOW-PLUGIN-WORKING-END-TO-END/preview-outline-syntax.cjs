const Parser = require("web-tree-sitter");
const fs = require("node:fs");
(async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  for (const file of process.argv.slice(2)) {
    const tree = parser.parse(fs.readFileSync(file, "utf8"));
    if (tree.rootNode.hasError()) throw new Error("Rust syntax error: " + file + " " + tree.rootNode.toString());
    console.log("Parsed " + file);
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
