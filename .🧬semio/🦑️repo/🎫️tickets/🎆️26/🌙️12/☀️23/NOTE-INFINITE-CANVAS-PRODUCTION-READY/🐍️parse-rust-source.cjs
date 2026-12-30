const fs = require("node:fs");
const TreeSitter = require("web-tree-sitter");

async function main(paths) {
  await TreeSitter.init();
  const grammar = await TreeSitter.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const parser = new TreeSitter();
  parser.setLanguage(grammar);
  if (!paths.length) throw new Error("Provide the Rust source paths to check");
  const invalid = parser.parse("fn incomplete(");
  if (!invalid.rootNode.hasError()) throw new Error("The syntax parser accepted the invalid control");
  invalid.delete();
  for (const path of paths) {
    const source = fs.readFileSync(path, "utf8");
    const tree = parser.parse(source);
    const stack = [tree.rootNode];
    const diagnostics = [];
    while (stack.length > 0) {
      const node = stack.pop();
      if (node.type === "ERROR" || node.isMissing()) {
        diagnostics.push({ at: node.startPosition.row + 1, column: node.startPosition.column + 1, syntax: node.type, source: node.text.slice(0, 100) });
      } else if (node.hasError()) {
        stack.push(...node.children);
      }
    }
    console.log(JSON.stringify({ path, diagnostics }));
    if (diagnostics.length) process.exitCode = 1;
    tree.delete();
  }
  parser.delete();
}

main(process.argv.slice(2)).catch(error => {
  console.error(error.message);
  process.exitCode = 2;
});
