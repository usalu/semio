import fs from "node:fs";
import path from "node:path";
import ts from "typescript";

const roots = [
  "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🟦️.tsx",
  "🏢️semio-tech/🎡️play/⚛️play-shell.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx",
].map((root) => path.resolve(root));
const opts = { module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true, resolveJsonModule: true };
const cache = ts.createModuleResolutionCache(process.cwd(), (name) => name, opts);
const queue = [...roots], seen = new Set(queue), missing = [], markers = [];
let files = 0, edges = 0, packages = 0, data = 0, excluded = 0;
const isTest = (name) => /(?:^|\/)(?:🧪️tests|__tests__|tests?)(?:\/|$)|(?:\.test|\.spec)\.[cm]?[jt]sx?$/u.test(name);
const managed = (name) => /(?:^|\/)(?:node_modules|🤖️generated|🗑️generated|\.cache)(?:\/|$)/u.test(name);
const exists = (name) => { try { return fs.statSync(name).isFile(); } catch { return false; } };
const fallbacks = (target) => [target, ...[".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".json"].map((ext) => target + ext), ...["index.ts", "index.tsx", "index.js", "index.mjs", "🟦️.ts", "🟦️.tsx"].map((name) => path.join(target, name))].find(exists);
while (queue.length) {
  if (files >= 2400) throw Error(`Bound exceeded with ${queue.length} runtime files remaining`);
  const file = queue.shift();
  if (!exists(file)) { missing.push({ importer: "<root>", specifier: path.relative(process.cwd(), file) }); continue; }
  const source = fs.readFileSync(file, "utf8"), parsed = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, /\.tsx$/u.test(file) ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  files++;
  if (/shell-input|window-input|held-input|input-order/u.test(file)) markers.push(path.relative(process.cwd(), file));
  const visit = (node) => {
    if (ts.isIfStatement(node) && node.expression.getText(parsed) === "import.meta.vitest") { if (node.elseStatement) visit(node.elseStatement); return; }
    let specifier;
    if (ts.isImportDeclaration(node)) {
      const clause = node.importClause, bindings = clause?.namedBindings;
      if (clause?.isTypeOnly || clause && !clause.name && bindings && ts.isNamedImports(bindings) && bindings.elements.every((item) => item.isTypeOnly)) return;
      if (ts.isStringLiteral(node.moduleSpecifier)) specifier = node.moduleSpecifier.text;
    } else if (ts.isExportDeclaration(node)) {
      if (node.isTypeOnly || node.exportClause && ts.isNamedExports(node.exportClause) && node.exportClause.elements.every((item) => item.isTypeOnly)) return;
      if (node.moduleSpecifier && ts.isStringLiteral(node.moduleSpecifier)) specifier = node.moduleSpecifier.text;
    } else if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments.length === 1 && ts.isStringLiteral(node.arguments[0])) specifier = node.arguments[0].text;
    if (specifier !== undefined) {
      if (!specifier.startsWith(".")) packages++;
      else {
        const clean = specifier.split(/[?#]/u, 1)[0], target = path.resolve(path.dirname(file), clean);
        if (isTest(target) || managed(target)) excluded++;
        else {
          edges++;
          const asset = /[?&](?:raw|url)(?:&|$)/u.test(specifier);
          const typed = asset ? undefined : ts.resolveModuleName(clean, file, opts, ts.sys, cache).resolvedModule?.resolvedFileName;
          const resolved = asset ? (exists(target) ? target : undefined) : typed && !/\.d\.[cm]?ts$/u.test(typed) ? typed : fallbacks(target);
          if (!resolved || !exists(resolved)) missing.push({ importer: path.relative(process.cwd(), file), specifier });
          else if (!asset && /\.(?:[cm]?[jt]sx?)$/u.test(resolved) && !isTest(resolved) && !managed(resolved)) { const absolute = path.resolve(resolved); if (!seen.has(absolute)) { seen.add(absolute); queue.push(absolute); } }
          else data++;
        }
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(parsed);
}
console.log(JSON.stringify({ roots: roots.map((root) => path.relative(process.cwd(), root)), files, edges, packages, data, excluded, pending: queue.length, missing, inputFiles: markers.sort() }, null, 2));
