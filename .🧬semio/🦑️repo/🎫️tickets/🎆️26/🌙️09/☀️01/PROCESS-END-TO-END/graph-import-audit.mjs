import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, extname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { parseArgs } from "node:util";
import ts from "typescript";

const { values, positionals } = parseArgs({ args: process.argv.slice(2), options: { workspace: { type: "string" }, extensionless: { type: "boolean" }, report: { type: "string" } }, allowPositionals: true });
const workspace = resolve(values.workspace ?? process.cwd());
const ignored = new Set(["node_modules", "dist", "target"]);
const sources = new Set([".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"]);
const typed = new Set([".ts", ".tsx", ".mts", ".cts"]);
const checked = new Set([...typed, ".json"]);
const missing = [];
let scanned = 0;

function matchesExtensionless(file, specifier) {
  try {
    const path = relative(workspace, Bun.resolveSync(specifier, dirname(file)));
    return path !== ".." && !path.startsWith(".." + sep) && !isAbsolute(path);
  } catch {
    return false;
  }
}

function importsModule(file, source, specifier) {
  const tree = ts.createSourceFile(file, source, ts.ScriptTarget.Latest);
  let found = false;
  function visit(node) {
    if (found) return;
    if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) {
      const operand = node.moduleSpecifier;
      found = operand !== undefined && ts.isStringLiteralLike(operand) && operand.text === specifier;
    } else if (ts.isExternalModuleReference(node)) {
      const operand = node.expression;
      found = operand !== undefined && ts.isStringLiteralLike(operand) && operand.text === specifier;
    } else if (ts.isCallExpression(node) && (node.expression.kind === ts.SyntaxKind.ImportKeyword ||
        (ts.isIdentifier(node.expression) && node.expression.text === "require"))) {
      const operand = node.arguments[0];
      found = operand !== undefined && ts.isStringLiteralLike(operand) && operand.text === specifier;
    }
    if (!found) ts.forEachChild(node, visit);
  }
  visit(tree);
  return found;
}

function scan(root) {
  for (const entry of readdirSync(root, { withFileTypes: true })) {
    const file = join(root, entry.name);
    if (entry.isDirectory()) {
      if (!entry.name.startsWith(".") && !ignored.has(entry.name)) scan(file);
      continue;
    }
    if (!entry.isFile() || !sources.has(extname(file))) continue;
    scanned++;
    const source = readFileSync(file, "utf8");
    for (const item of ts.preProcessFile(source, true, true).importedFiles) {
      const specifier = item.fileName;
      if (!specifier.startsWith("./") && !specifier.startsWith("../")) continue;
      const extension = extname(specifier);
      const target = resolve(dirname(file), specifier);
      if (checked.has(extension)) {
        if (existsSync(target)) continue;
      } else if (values.extensionless && !extension && !specifier.includes("?")) {
        if (matchesExtensionless(file, specifier) || !importsModule(file, source, specifier)) continue;
      } else continue;
      const line = source.slice(0, item.pos).split("\n").length;
      missing.push({ source: relative(workspace, file), line, target: relative(workspace, target) });
    }
  }
}

if (!positionals.length) throw Error("Pass one or more source roots to audit");
for (const root of positionals) scan(resolve(workspace, root));
const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, { recursive: true });
const output = values.report ?? (values.workspace ? "graph-import-audit-snapshot.json" : "graph-import-audit.json");
if (!/^[a-z0-9-]+\.json$/u.test(output)) throw Error("Pass a simple JSON report filename");
writeFileSync(join(generated, output), JSON.stringify({ workspace, scanned, missing }, null, 2)+"\n");
console.log(JSON.stringify({workspace, scanned, missing: missing.length, byRoot: Object.groupBy(missing.map(item => item.source), item => item.split("/").slice(0, 3).join("/"))}, (_, v) => Array.isArray(v) ? v.length : v));
