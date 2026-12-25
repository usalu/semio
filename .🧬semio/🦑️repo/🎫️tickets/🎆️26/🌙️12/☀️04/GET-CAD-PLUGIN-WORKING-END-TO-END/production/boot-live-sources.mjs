/** 🔎️ Parses every TypeScript source below the framework ui, os and CAD roots and lists relative imports without a file and named imports without an export. Run from the workspace root; `--json` prints the findings as data. */
import { createRequire } from "node:module";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const R = process.cwd(), ts = createRequire(join(R, "node_modules/vite/package.json"))(join(R, "node_modules/typescript"));
const ROOTS = ["🧰️framework/🔨️modules/🖱️ui", "🧰️framework/🛍️products/💻️os", "✏️s/🔌️plugins/📐️cad", "✏️s/🧑‍💻dev/📐️cad", "✏️s/🧑‍💻dev/🎭️variants/📐️cad", "✏️s/🧑‍💻dev/🧩️catalog", "✏️s/🔨️modules/🌐️spatial-kernel"];
const SKIP = new Set(["node_modules", ".cache", "target", "dist", "🕸️bindings", "🗑️generated", "pkg"]);
const parsed = new Map();
const isFile = path => { try { return statSync(path).isFile(); } catch { return false; } };

const parse = path => {
  let row = parsed.get(path);
  if (row) return row;
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, false, /\.tsx$/.test(path) ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  row = { exports: new Set(), stars: [], imports: [], open: false };
  parsed.set(path, row);
  const names = node => { if (!node) return; if (ts.isIdentifier(node)) row.exports.add(node.text); else for (const element of node.elements ?? []) if (element.name) names(element.name); };
  for (const node of source.statements) {
    const modifiers = node.modifiers?.map(m => m.kind) ?? [];
    if (ts.isImportDeclaration(node)) {
      const clause = node.importClause, bindings = clause?.namedBindings, wanted = [];
      if (clause?.name) wanted.push("default");
      if (bindings && ts.isNamedImports(bindings)) for (const e of bindings.elements) wanted.push((e.propertyName ?? e.name).text);
      row.imports.push({ from: node.moduleSpecifier.text, wanted });
    } else if (ts.isExportDeclaration(node)) {
      const from = node.moduleSpecifier?.text, clause = node.exportClause;
      if (!clause) row.stars.push(from);
      else if (ts.isNamespaceExport(clause)) row.exports.add(clause.name.text);
      else for (const e of clause.elements) row.exports.add(e.name.text);
      if (from) row.imports.push({ from, wanted: clause && ts.isNamedExports(clause) ? clause.elements.map(e => (e.propertyName ?? e.name).text) : [] });
    } else if (ts.isExportAssignment(node)) { if (node.isExportEquals) row.open = true; else row.exports.add("default"); }
    else if (ts.isModuleDeclaration(node) && modifiers.includes(ts.SyntaxKind.DeclareKeyword) && ts.isStringLiteral(node.name)) row.open = true;
    else if (modifiers.includes(ts.SyntaxKind.ExportKeyword)) {
      if (modifiers.includes(ts.SyntaxKind.DefaultKeyword)) row.exports.add("default");
      else if (ts.isVariableStatement(node)) for (const d of node.declarationList.declarations) names(d.name);
      else if (node.name) row.exports.add(node.name.text);
    }
  }
  const visit = node => {
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteralLike(node.arguments[0])) row.imports.push({ from: node.arguments[0].text, wanted: [] });
    ts.forEachChild(node, visit);
  };
  if (/\bimport\(/.test(source.text)) visit(source);
  return row;
};

const target = (path, from) => {
  const base = resolve(dirname(path), from.replace(/[?#].*$/, ""));
  for (const candidate of [base, base + ".ts", base + ".tsx", base.replace(/\.js$/, ".ts"), join(base, "index.ts"), join(base, "🟦️.ts"), base + ".d.ts"]) if (isFile(candidate)) return candidate;
  return undefined;
};
const script = path => /\.(ts|tsx|mts)$/.test(path);

const exportsName = (path, name, seen = new Set()) => {
  if (seen.has(path)) return false;
  seen.add(path);
  const row = parse(path);
  if (row.open || row.exports.has(name)) return true;
  return row.stars.some(from => { if (!from.startsWith(".")) return true; const next = target(path, from); return !next || exportsName(next, name, seen); });
};

const files = [];
const walk = directory => { for (const entry of readdirSync(directory, { withFileTypes: true })) if (entry.isDirectory()) { if (!SKIP.has(entry.name)) walk(join(directory, entry.name)); } else if (script(entry.name) && !entry.name.endsWith(".d.ts")) files.push(join(directory, entry.name)); };
for (const root of ROOTS) if (existsSync(join(R, root))) walk(join(R, root));
const missing = [], unexported = [];
for (const path of files) for (const { from, wanted } of parse(path).imports) {
  if (!from.startsWith(".") || from.includes("${") || from.includes("?")) continue;
  const found = target(path, from);
  if (!found) { if (!existsSync(resolve(dirname(path), from.replace(/[?#].*$/, ""))) && !/🤖️generated|🕸️bindings|\/pkg\/|\/dist\//.test(from)) missing.push({ file: relative(R, resolve(dirname(path), from)), importer: relative(R, path), wanted }); continue; }
  if (!script(found)) continue;
  for (const name of wanted) if (!exportsName(found, name)) unexported.push({ file: relative(R, found), name, importer: relative(R, path) });
}
if (process.argv.includes("--json")) console.log(JSON.stringify({ missing, unexported }));
else {
  console.log(`${files.length} files: ${missing.length} imports without a file, ${unexported.length} without an export`);
  for (const row of missing) console.log(`missing ${row.file} <- ${row.importer}`);
  for (const row of unexported) console.log(`export ${row.name} of ${row.file} <- ${row.importer}`);
}
