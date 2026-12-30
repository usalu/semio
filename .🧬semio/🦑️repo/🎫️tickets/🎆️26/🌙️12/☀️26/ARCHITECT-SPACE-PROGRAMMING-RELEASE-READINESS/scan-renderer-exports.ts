import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import ts from "typescript";

const workspace = process.cwd();
const roots = [
  "🧰️framework/🔨️modules/🖱️ui",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer",
];
const inventory = Bun.spawnSync(["rg", "--files", ...roots, "-g", "*.ts", "-g", "*.tsx", "-g", "*.mjs"]);
if (inventory.exitCode !== 0) throw new Error(inventory.stderr.toString());

const parse = (file: string) => ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest);
const exportsByFile = new Map<string, { names: Set<string>; wildcard: boolean }>();

function addNames(name: ts.BindingName, names: Set<string>) {
  if (ts.isIdentifier(name)) {
    names.add(name.text);
    return;
  }
  for (const element of name.elements) if (ts.isBindingElement(element)) addNames(element.name, names);
}

function exportedNames(file: string) {
  const cached = exportsByFile.get(file);
  if (cached) return cached;
  const names = new Set<string>();
  let wildcard = false;
  for (const statement of parse(file).statements) {
    if (ts.isExportDeclaration(statement)) {
      if (statement.exportClause === undefined) wildcard = true;
      else if (ts.isNamedExports(statement.exportClause)) {
        for (const item of statement.exportClause.elements) names.add(item.name.text);
      } else names.add(statement.exportClause.name.text);
    }
    if (ts.isExportAssignment(statement) && !statement.isExportEquals) names.add("default");
    const modifiers = ts.canHaveModifiers(statement) ? ts.getModifiers(statement) : undefined;
    if (!modifiers?.some(({kind}) => kind === ts.SyntaxKind.ExportKeyword)) continue;
    if (modifiers.some(({kind}) => kind === ts.SyntaxKind.DefaultKeyword)) names.add("default");
    if (ts.isVariableStatement(statement)) {
      for (const variable of statement.declarationList.declarations) addNames(variable.name, names);
    } else {
      const name = (statement as ts.NamedDeclaration).name;
      if (name && ts.isIdentifier(name)) names.add(name.text);
    }
  }
  const result = { names, wildcard };
  exportsByFile.set(file, result);
  return result;
}

let checked = 0;
const missing = [];
for (const name of inventory.stdout.toString().trim().split("\n")) {
  if (name.includes("/🧪️tests/") || /\.test\./u.test(name) || !existsSync(name)) continue;
  const source = parse(name);
  for (const statement of source.statements) {
    if (!ts.isImportDeclaration(statement) || !ts.isStringLiteral(statement.moduleSpecifier)) continue;
    const clause = statement.importClause;
    if (clause?.isTypeOnly || !clause?.namedBindings || !ts.isNamedImports(clause.namedBindings)) continue;
    const specifier = statement.moduleSpecifier.text;
    if (!specifier.startsWith(".") || !/\.(?:tsx?|mjs)$/u.test(specifier)) continue;
    const target = resolve(dirname(name), specifier);
    if (!existsSync(target)) continue;
    const metadata = exportedNames(target);
    if (metadata.wildcard) continue;
    for (const element of clause.namedBindings.elements) {
      if (element.isTypeOnly) continue;
      checked++;
      const exported = (element.propertyName ?? element.name).text;
      if (!metadata.names.has(exported)) {
        missing.push([name, source.getLineAndCharacterOfPosition(element.getStart(source)).line + 1, exported, relative(workspace, target)]);
      }
    }
  }
}
console.log("Checked", checked, "declared bindings;", missing.length, "missing candidates.");
for (const candidate of missing.slice(0, 40)) console.log(candidate.join(" | "));
