import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { activeRendererPathV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🖥️renderer.ts";
import engines from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
const root = resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const queue = [resolve(workspace, "✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🚀️entry/🟦️.ts")];
const seen = new Set<string>();
const missing = new Map<string, Set<string>>();
const syntax: { path: string; line: number; message: string }[] = [];
const suffixes = ["", ".ts", ".tsx", ".js", "/index.ts"];
const external = /^(node:|virtual:|\/@|data:|https?:)|[?&](raw|url|worker)|\.(wasm|css|svg|woff2)$/u;
const products = [...engines.packages.map(row => row.packageName), "@semio-tech/flow-core"];
const pathFromRoot = (path: string) => relative(workspace, path).replaceAll("\\", "/");
const reportRoster = process.argv.includes("--roster");
const testImports = new Map<string, Set<string>>();
const isTest = (path: string) => pathFromRoot(path).split("/").some(part => part.startsWith("🧪") || part.includes(".test."));
function enqueue(path: string, importer: string): void {
  queue.push(path);
  if (!reportRoster || !isTest(path) || isTest(importer)) return;
  const source = pathFromRoot(path);
  let importers = testImports.get(source);
  if (!importers) testImports.set(source, importers = new Set());
  importers.add(pathFromRoot(importer));
}

function missingAt(source: string, importer: string): void {
  let callers = missing.get(source);
  if (!callers) missing.set(source, callers = new Set());
  callers.add(pathFromRoot(importer));
}

function follow(source: string, importer: string): void {
  if (source === "virtual:semio-active-renderer") {
    enqueue(activeRendererPathV1(root, "react"), importer);
    return;
  }
  if (external.test(source) || source.includes("🤖️generated/") || products.some(name => source === name || source.startsWith(name + "/"))) return;
  if (source.startsWith(".") || source.startsWith("/")) {
    const base = resolve(dirname(importer), source);
    const found = suffixes.map(suffix => base + suffix).find(path => existsSync(path) && statSync(path).isFile());
    if (found) enqueue(found, importer);
    else missingAt(pathFromRoot(base), importer);
  } else if (source.startsWith("@semio-tech/")) {
    try { enqueue(Bun.resolveSync(source, dirname(importer)), importer); }
    catch { missingAt(source, importer); }
  }
}

while (queue.length) {
  const path = queue.pop()!;
  if (seen.has(path)) continue;
  seen.add(path);
  if (seen.size > 5000) throw new Error("Raster source audit exceeded 5,000 modules");
  if (!/\.[cm]?[jt]sx?$/u.test(path)) continue;
  const file = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  const diagnostics = (file as ts.SourceFile & { parseDiagnostics: readonly ts.DiagnosticWithLocation[] }).parseDiagnostics;
  for (const diagnostic of diagnostics) syntax.push({ path: pathFromRoot(path), line: file.getLineAndCharacterOfPosition(diagnostic.start).line + 1, message: ts.flattenDiagnosticMessageText(diagnostic.messageText, " ") });
  const visit = (node: ts.Node): void => {
    if (ts.isIfStatement(node) && node.expression.getText(file) === "import.meta.vitest") {
      if (node.elseStatement) visit(node.elseStatement);
      return;
    }
    if (ts.isImportDeclaration(node) && !node.importClause?.isTypeOnly && ts.isStringLiteralLike(node.moduleSpecifier)) follow(node.moduleSpecifier.text, path);
    if (ts.isExportDeclaration(node) && !node.isTypeOnly && node.moduleSpecifier && ts.isStringLiteralLike(node.moduleSpecifier)) follow(node.moduleSpecifier.text, path);
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteralLike(node.arguments[0])) follow(node.arguments[0].text, path);
    if (ts.isNewExpression(node) && ts.isIdentifier(node.expression) && ["Worker", "SharedWorker"].includes(node.expression.text)) {
      const url = node.arguments?.[0];
      if (url && ts.isNewExpression(url) && url.expression.getText(file) === "URL") {
        const [child, base] = url.arguments ?? [];
        if (child && ts.isStringLiteralLike(child) && base?.getText(file) === "import.meta.url" && child.text.startsWith(".")) follow(child.text, path);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(file);
}
const roster = reportRoster ? [...seen].map(pathFromRoot).sort() : undefined;
const testEdges = reportRoster ? [...testImports].map(([path, importers]) => ({ path, importers: [...importers].sort() })) : undefined;
console.log(JSON.stringify({ modules: seen.size, roster, testEdges, syntax, missing: [...missing].map(([path, importers]) => ({ path, consumers: importers.size, example: importers.values().next().value })) }, null, 2));
process.exitCode = missing.size || syntax.length ? 1 : 0;
