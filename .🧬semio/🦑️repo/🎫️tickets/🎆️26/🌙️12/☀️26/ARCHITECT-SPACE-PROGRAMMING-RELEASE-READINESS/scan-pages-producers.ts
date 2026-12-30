import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import ts from "typescript";

const roots = [
  "🧰️framework/🔨️modules/🖼️canvas/📦️packages/🦀️rust/📜️script.ts",
  "🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/📜️script.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/📜️script.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts",
  "🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/📜️script.ts",
  "🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust/📜️script.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/📜️script.ts",
];
const visited = new Set<string>(), missing: string[] = [], unknown: string[] = [];
function parse(file: string) { return ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest); }
function exports(file: string) {
 const names = new Set<string>(); let wildcard = false;
 for (const s of parse(file).statements) {
  if (ts.isExportDeclaration(s)) {
   if (!s.exportClause) wildcard = true;
   else if (ts.isNamedExports(s.exportClause)) for (const e of s.exportClause.elements) names.add(e.name.text);
   else names.add(s.exportClause.name.text);
  }
  const mods = ts.canHaveModifiers(s) ? ts.getModifiers(s) : undefined;
  if (!mods?.some(x => x.kind === ts.SyntaxKind.ExportKeyword)) continue;
  if (mods.some(x => x.kind === ts.SyntaxKind.DefaultKeyword)) names.add("default");
  if (ts.isVariableStatement(s)) for (const d of s.declarationList.declarations) if (ts.isIdentifier(d.name)) names.add(d.name.text);
  const name = (s as ts.NamedDeclaration).name; if (name && ts.isIdentifier(name)) names.add(name.text);
 }
 return {names, wildcard};
}
function scan(file: string, depth: number) {
 file = resolve(file); if (visited.has(file)) return; visited.add(file);
 if (!existsSync(file)) { missing.push(`entry missing | ${relative(process.cwd(), file)}`); return; }
 const source = parse(file);
 for (const s of source.statements) {
  if (!ts.isImportDeclaration(s) && !ts.isExportDeclaration(s)) continue;
  const spec = s.moduleSpecifier; if (!spec || !ts.isStringLiteral(spec) || !spec.text.startsWith(".")) continue;
  const target = resolve(dirname(file), spec.text), where = `${relative(process.cwd(), file)}:${source.getLineAndCharacterOfPosition(s.getStart(source)).line + 1}`;
  if (!existsSync(target)) { missing.push(`${where} | missing ${spec.text}`); continue; }
  if (!/\.(?:ts|tsx|mjs)$/.test(target)) continue;
  if (ts.isImportDeclaration(s) && s.importClause && !s.importClause.isTypeOnly && s.importClause.namedBindings && ts.isNamedImports(s.importClause.namedBindings)) {
   const actual = exports(target);
   for (const item of s.importClause.namedBindings.elements) if (!item.isTypeOnly && !actual.names.has((item.propertyName ?? item.name).text)) {
    (actual.wildcard ? unknown : missing).push(`${where} | ${(item.propertyName ?? item.name).text} | ${relative(process.cwd(), target)}`);
   }
  }
  if (depth < 2) scan(target, depth + 1);
 }
}
for (const root of roots) scan(root, 0);
console.log(`Checked ${visited.size} files through two relative-import levels; ${missing.length} candidates, ${unknown.length} wildcard cases not resolved.`);
for (const row of missing) console.log(row);
