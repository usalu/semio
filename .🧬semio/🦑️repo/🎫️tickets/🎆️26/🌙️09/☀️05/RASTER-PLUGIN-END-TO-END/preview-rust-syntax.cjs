const fs = require("fs");
const Parser = require("web-tree-sitter");
(async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  let errors = 0;
  for (const file of process.argv.slice(2)) {
    const tree = parser.parse(fs.readFileSync(file, "utf8"));
    const stack = [tree.rootNode];
    while (stack.length) {
      const node = stack.pop();
      if (node.type === "ERROR" || node.isMissing()) { errors++; console.log(`${file}:${node.startPosition.row + 1}:${node.startPosition.column + 1} ${node.type}`); }
      for (const child of node.namedChildren) stack.push(child);
    }
  }
  if (errors) process.exitCode = 1;
  else console.log(`${process.argv.length - 2} Rust source files parsed without syntax errors`);
})();
