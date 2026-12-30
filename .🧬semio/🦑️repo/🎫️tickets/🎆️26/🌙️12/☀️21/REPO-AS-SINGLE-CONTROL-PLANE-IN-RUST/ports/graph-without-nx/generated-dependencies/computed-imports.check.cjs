/** 🧪️ Holds the computed-import cases against the TypeScript parser. Usage: node computed-imports.check.cjs <workspace> */
const ts = require(require.resolve("typescript", { paths: [process.argv[2]] }));
const { cases } = require("./computed-imports.json");
const computed = (source) => {
  let found = false;
  const visit = (node) => {
    if (ts.isCallExpression(node) && (node.expression.kind === ts.SyntaxKind.ImportKeyword || (ts.isIdentifier(node.expression) && node.expression.text === "require")) && node.arguments[0] && !ts.isStringLiteralLike(node.arguments[0])) found = true;
    ts.forEachChild(node, visit);
  };
  visit(ts.createSourceFile("case.ts", source, ts.ScriptTarget.Latest, true));
  return found;
};
const wrong = cases.filter((row) => computed(row.source) !== row.computed).map((row) => row.id);
console.log(wrong.length ? `differs: ${wrong.join(", ")}` : `${cases.length} cases hold`);
process.exit(wrong.length ? 1 : 0);
