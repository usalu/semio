import ts from "typescript";
import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";

const root = process.cwd(), queue = [resolve(root, "📜️script.ts")], seen = new Set<string>();
const source = (file: string) => ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
const resolveLocal = (file: string, value: string): string | undefined => {
  const target = resolve(dirname(file), value);
  return [target, `${target}.ts`, resolve(target, "index.ts")].find(candidate => existsSync(candidate));
};
const exportsOf = (tree: ts.SourceFile): { names: Set<string>; star: boolean } => {
  const names = new Set<string>(); let star = false;
  for (const statement of tree.statements) {
    if (ts.isExportDeclaration(statement) && !statement.isTypeOnly) {
      if (!statement.exportClause) star = true;
      else if (ts.isNamedExports(statement.exportClause)) for (const item of statement.exportClause.elements) if (!item.isTypeOnly) names.add(item.name.text);
    }
    if (!ts.canHaveModifiers(statement) || !ts.getModifiers(statement)?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword)) continue;
    if (ts.isVariableStatement(statement)) for (const item of statement.declarationList.declarations) if (ts.isIdentifier(item.name)) names.add(item.name.text);
    if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement) || ts.isEnumDeclaration(statement)) && statement.name) names.add(statement.name.text);
  }
  return { names, star };
};
let paths = 0, names = 0, skipped = 0;
while (queue.length && seen.size < 5000) {
  const file = queue.shift()!;
  if (seen.has(file)) continue;
  seen.add(file);
  let tree: ts.SourceFile; try { tree = source(file); } catch { continue; }
  const dynamic = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments.length === 1 && ts.isStringLiteral(node.arguments[0]!)) {
      const spec = node.arguments[0]!.text;
      if (spec.startsWith(".")) {
        const target = resolveLocal(file, spec);
        if (!target) { console.log(`MISSING_DYNAMIC ${relative(root, file)}:${tree.getLineAndCharacterOfPosition(node.getStart()).line + 1} ${spec}`); paths++; }
        else if (/\.[cm]?[jt]sx?$/.test(target) && !target.includes("🧪️tests")) queue.push(target);
      }
    }
    ts.forEachChild(node, dynamic);
  };
  dynamic(tree);
  for (const row of tree.statements) {
    if (!(ts.isImportDeclaration(row) || ts.isExportDeclaration(row)) || !row.moduleSpecifier || !ts.isStringLiteral(row.moduleSpecifier)) continue;
    const spec = row.moduleSpecifier.text; if (!spec.startsWith(".")) continue;
    const target = resolveLocal(file, spec);
    if (!target) { console.log(`MISSING_PATH ${relative(root, file)}:${tree.getLineAndCharacterOfPosition(row.getStart()).line + 1} ${spec}`); paths++; continue; }
    if (!/\.[cm]?[jt]sx?$/.test(target) || target.includes("🧪️tests")) continue;
    queue.push(target);
    if (!ts.isImportDeclaration(row) || !row.importClause || row.importClause.isTypeOnly || !row.importClause.namedBindings || !ts.isNamedImports(row.importClause.namedBindings)) continue;
    let targetTree: ts.SourceFile; try { targetTree = source(target); } catch { continue; }
    const exported = exportsOf(targetTree);
    if (exported.star) { skipped++; continue; }
    for (const item of row.importClause.namedBindings.elements) {
      if (item.isTypeOnly) continue;
      const imported = (item.propertyName ?? item.name).text;
      if (!exported.names.has(imported)) { console.log(`MISSING_NAME ${relative(root, file)}:${tree.getLineAndCharacterOfPosition(row.getStart()).line + 1} ${imported} <- ${spec}`); names++; }
    }
  }
}
console.log(`SUMMARY files=${seen.size} pending=${queue.length} missingPaths=${paths} candidateMissingNames=${names} skippedStar=${skipped}`);
