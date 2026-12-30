/** 🔎️ Read-only check of every relative import of the TypeScript modules below one folder: each missing target file and each imported name the target does not export (static, re-export, awaited dynamic import, imported type). usage: bun import-check.ts <folder> */
const ts = require(require.resolve("typescript", { paths: [process.cwd() + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"] }));
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
const parsed = new Map<string, any>();
const source = (file: string) => parsed.get(file) ?? parsed.set(file, ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true)).get(file);
const isFile = (path: string) => { try { return statSync(path).isFile(); } catch { return false; } };
const target = (from: string, specifier: string) => { if (!specifier.startsWith(".")) return undefined; const base = resolve(dirname(from), specifier); return [base, base + ".ts", base + ".tsx", base + ".d.ts", base.replace(/\.js$/, ".ts"), join(base, "index.ts")].find(isFile) ?? null; };
const exportsMemo = new Map<string, Set<string> | null>();
const exportsOf = (file: string, seen = new Set<string>()): Set<string> | null => {
  if (!/\.tsx?$/.test(file)) return null;
  if (exportsMemo.has(file)) return exportsMemo.get(file)!;
  if (seen.has(file)) return new Set();
  seen.add(file);
  const names = new Set<string>(); let open = false;
  const bound = (name: any) => { if (ts.isIdentifier(name)) names.add(name.text); else for (const element of name.elements) if (element.name) bound(element.name); };
  for (const node of source(file).statements) {
    const exported = ts.canHaveModifiers(node) && ts.getModifiers(node)?.some((modifier: any) => modifier.kind === ts.SyntaxKind.ExportKeyword);
    if (ts.isExportDeclaration(node)) {
      if (node.exportClause) { if (ts.isNamedExports(node.exportClause)) for (const element of node.exportClause.elements) names.add(element.name.text); else names.add(node.exportClause.name.text); }
      else { const next = target(file, node.moduleSpecifier.text); const inner = next ? exportsOf(next, seen) : null; if (inner) for (const name of inner) names.add(name); else open = true; }
    } else if (ts.isExportAssignment(node)) names.add("default");
    else if (exported) {
      if (ts.getModifiers(node)!.some((modifier: any) => modifier.kind === ts.SyntaxKind.DefaultKeyword)) names.add("default");
      if (ts.isVariableStatement(node)) for (const declaration of node.declarationList.declarations) bound(declaration.name);
      else if (node.name) names.add(node.name.text);
    }
  }
  const result = open ? null : names; exportsMemo.set(file, result); return result;
};
const root = resolve(process.argv[2]!), files: string[] = [];
const walk = (directory: string) => { for (const entry of readdirSync(directory, { withFileTypes: true })) { if (entry.name === "node_modules" || entry.name.startsWith("🗑") || entry.name.startsWith(".")) continue; const path = join(directory, entry.name); if (entry.isDirectory()) walk(path); else if (/\.tsx?$/.test(entry.name)) files.push(path); } };
walk(root);
const findings: Record<string, string[]> = {};
for (const file of files) {
  const check = (specifier: string, names: readonly string[]) => {
    const next = target(file, specifier);
    if (next === undefined) return;
    const bad = next === null ? ["module not found"] : names.filter(name => { const known = exportsOf(next); return known !== null && !known.has(name); });
    if (bad.length) (findings[file.slice(process.cwd().length + 1)] ??= []).push(`${bad.join(", ")}  <-  ${specifier}`);
  };
  const imported = (node: any): string | undefined => {
    if (ts.isAwaitExpression(node) || ts.isParenthesizedExpression(node)) return imported(node.expression);
    return ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteralLike(node.arguments[0]) ? node.arguments[0].text : undefined;
  };
  const picked = (pattern: any) => pattern.elements.filter((element: any) => !element.dotDotDotToken).map((element: any) => (element.propertyName ?? element.name)?.text).filter(Boolean);
  const visit = (node: any) => {
    if (ts.isImportDeclaration(node)) { const clause = node.importClause, bindings = clause?.namedBindings; check(node.moduleSpecifier.text, [...(clause?.name ? ["default"] : []), ...(bindings && ts.isNamedImports(bindings) ? bindings.elements.map((element: any) => (element.propertyName ?? element.name).text) : [])]); }
    else if (ts.isExportDeclaration(node) && node.moduleSpecifier) check(node.moduleSpecifier.text, node.exportClause && ts.isNamedExports(node.exportClause) ? node.exportClause.elements.map((element: any) => (element.propertyName ?? element.name).text) : []);
    else if (ts.isVariableDeclaration(node) && node.initializer) {
      const one = imported(node.initializer);
      if (one && ts.isObjectBindingPattern(node.name)) check(one, picked(node.name));
      let value = node.initializer; if (ts.isAwaitExpression(value)) value = value.expression;
      if (ts.isArrayBindingPattern(node.name) && ts.isCallExpression(value) && value.expression.getText() === "Promise.all" && ts.isArrayLiteralExpression(value.arguments[0]))
        node.name.elements.forEach((element: any, index: number) => { const each = value.arguments[0].elements[index], specifier = each && imported(each); if (specifier && element.name && ts.isObjectBindingPattern(element.name)) check(specifier, picked(element.name)); });
    }
    if (ts.isCallExpression(node)) { const specifier = imported(node); if (specifier) check(specifier, []); }
    ts.forEachChild(node, visit);
  };
  visit(source(file));
}
for (const [file, rows] of Object.entries(findings)) console.log(file + "\n  " + [...new Set(rows)].join("\n  "));
console.log(JSON.stringify({ files: files.length, broken: Object.keys(findings).length }));
