/** 🎲️ Lists every computed `import()` and `require()` of the given modules with its line. Usage: node computed-sites.cjs <workspace> <list.txt> */
const fs = require("node:fs"), path = require("node:path");
const root = path.resolve(process.argv[2]);
const ts = require(require.resolve("typescript", { paths: [root] }));
for (const file of fs.readFileSync(process.argv[3], "utf8").split("\n").filter(Boolean)) {
  const source = ts.createSourceFile(file, fs.readFileSync(path.join(root, file), "utf8"), ts.ScriptTarget.Latest, true);
  const visit = (node) => {
    if (ts.isCallExpression(node) && (node.expression.kind === ts.SyntaxKind.ImportKeyword || (ts.isIdentifier(node.expression) && node.expression.text === "require")) && node.arguments[0] && !ts.isStringLiteralLike(node.arguments[0]))
      console.log(JSON.stringify([file, source.getLineAndCharacterOfPosition(node.getStart()).line + 1, node.getText().slice(0, 140)]));
    ts.forEachChild(node, visit);
  };
  visit(source);
}
