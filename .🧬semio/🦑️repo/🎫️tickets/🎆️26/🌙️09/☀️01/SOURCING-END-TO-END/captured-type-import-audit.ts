import ts from "typescript";
import { readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const root = process.cwd();
const inputs = process.argv.slice(2);
const trees = new Map<string, ts.SourceFile | null>();
function source(file: string): ts.SourceFile | null {
  if (trees.has(file)) return trees.get(file) ?? null;
  try {
    const tree = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest);
    trees.set(file, tree);
    return tree;
  } catch {
    trees.set(file, null);
    return null;
  }
}

function addBindingNames(name: ts.BindingName, values: Set<string>): void {
  if (ts.isIdentifier(name)) values.add(name.text);
  else for (const element of name.elements) if (ts.isBindingElement(element)) addBindingNames(element.name, values);
}

function erasedExports(tree: ts.SourceFile): Set<string> {
  const values = new Set<string>();
  const types = new Set<string>();
  for (const statement of tree.statements) {
    if (ts.isExportDeclaration(statement) && !statement.isTypeOnly && statement.exportClause && ts.isNamedExports(statement.exportClause)) {
      for (const binding of statement.exportClause.elements) if (!binding.isTypeOnly) values.add(binding.name.text);
    }
    if (!ts.canHaveModifiers(statement) || !ts.getModifiers(statement)?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword)) continue;
    if (ts.isTypeAliasDeclaration(statement) || ts.isInterfaceDeclaration(statement)) types.add(statement.name.text);
    else if (ts.isVariableStatement(statement)) {
      for (const declaration of statement.declarationList.declarations) addBindingNames(declaration.name, values);
    } else if ("name" in statement && statement.name && ts.isIdentifier(statement.name as ts.Node)) values.add((statement.name as ts.Identifier).text);
  }
  for (const value of values) types.delete(value);
  return types;
}

const glob = new Bun.Glob("**/*.{ts,mts,tsx,cts}");
for (const input of inputs) for (const rel of glob.scanSync({ cwd: input })) {
  if (rel.endsWith(".d.ts")) continue;
  const file = resolve(join(input, rel));
  const tree = source(file);
  if (!tree) continue;
  for (const row of tree.statements) {
    if (!(ts.isImportDeclaration(row) || ts.isExportDeclaration(row)) || !row.moduleSpecifier || !ts.isStringLiteral(row.moduleSpecifier)) continue;
    const spec = row.moduleSpecifier.text;
    if (!spec.startsWith(".") || !/\.[cm]?tsx?$/u.test(spec)) continue;
    const target = source(resolve(dirname(file), spec));
    if (!target) continue;
    const statement = ts.isImportDeclaration(row) ? row.importClause : row;
    const bindings = statement && (ts.isImportClause(statement) ? statement.namedBindings : statement.exportClause);
    if (!statement || statement.isTypeOnly || !bindings || !(ts.isNamedImports(bindings) || ts.isNamedExports(bindings))) continue;
    const erased = erasedExports(target);
    for (const item of bindings.elements) if (!item.isTypeOnly && erased.has((item.propertyName ?? item.name).text)) {
      const line = tree.getLineAndCharacterOfPosition(item.pos).line + 1;
      console.log(relative(root, file) + ":" + line, item.name.text, relative(root, target.fileName));
    }
  }
  trees.delete(file);
}
