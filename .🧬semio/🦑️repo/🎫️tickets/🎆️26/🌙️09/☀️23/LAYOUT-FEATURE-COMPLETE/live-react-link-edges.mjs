/** 🔗️ Resolves the latest five failed React linker edges in the live workspace. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import ts from "typescript";

const { edges } = JSON.parse(readFileSync(new URL("./live-react-link-edges.json", import.meta.url), "utf8"));
const readSource = file => {
  const view = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  assert.deepEqual(view.parseDiagnostics, [], file);
  return view;
};
function exportsName(file, name) {
  const view = readSource(file);
  return view.statements.some(statement => {
    if (ts.isExportDeclaration(statement) && statement.exportClause && ts.isNamedExports(statement.exportClause)) {
      return statement.exportClause.elements.some(element => {
        if (element.name.text !== name || element.isTypeOnly) return false;
        if (!statement.moduleSpecifier || !ts.isStringLiteral(statement.moduleSpecifier)) return false;
        return exportsName(resolve(dirname(file), statement.moduleSpecifier.text), (element.propertyName ?? element.name).text);
      });
    }
    const exported = statement.modifiers?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword);
    if (!exported) return false;
    if (ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement)) return statement.name?.text === name;
    return ts.isVariableStatement(statement) && statement.declarationList.declarations.some(declaration =>
      ts.isIdentifier(declaration.name) && declaration.name.text === name);
  });
}
for (const { from, to, specifier, symbols } of edges) {
  const statement = readSource(from).statements.find(item => ts.isImportDeclaration(item) &&
    ts.isStringLiteral(item.moduleSpecifier) && item.moduleSpecifier.text === specifier);
  assert.ok(statement, from + " " + specifier);
  if (specifier.startsWith(".")) assert.equal(resolve(dirname(from), specifier), resolve(to));
  const names = statement.importClause?.namedBindings;
  assert.ok(names && ts.isNamedImports(names));
  for (const symbol of symbols) {
    assert.ok(names.elements.some(element => (element.propertyName ?? element.name).text === symbol), from + " " + symbol);
    assert.ok(exportsName(to, symbol), to + " " + symbol);
  }
  console.log("Resolved " + symbols.join(", ") + " from " + specifier);
}
