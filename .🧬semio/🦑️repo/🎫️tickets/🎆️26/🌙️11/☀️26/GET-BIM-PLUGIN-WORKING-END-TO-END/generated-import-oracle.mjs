import ts from "typescript";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const fixture = JSON.parse(await readFile(new URL("./generated-import-fixture.json", import.meta.url), "utf8"));
for (const test of fixture.cases) {
  const file = ts.createSourceFile(test.name + (test.kind === "tsx" ? ".tsx" : ".ts"), test.source, ts.ScriptTarget.Latest, true, test.kind === "tsx" ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  assert.equal(file.parseDiagnostics.length, 0, `${test.name}: syntax errors`);
  const imports = [];
  let computed = 0;
  function visit(node) {
    if ((ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier && ts.isStringLiteral(node.moduleSpecifier)) imports.push(node.moduleSpecifier.text);
    if (ts.isCallExpression(node) && (node.expression.kind === ts.SyntaxKind.ImportKeyword || ts.isIdentifier(node.expression) && node.expression.text === "require")) {
      const argument = node.arguments[0];
      if (argument && ts.isStringLiteral(argument)) imports.push(argument.text);
      else computed++;
    }
    ts.forEachChild(node, visit);
  }
  visit(file);
  assert.deepEqual(imports, test.imports, `${test.name}: imports`);
  assert.equal(computed, test.computed, `${test.name}: computed`);
}
console.log(`TypeScript ${ts.version}: ${fixture.cases.length} fixture cases passed`);
