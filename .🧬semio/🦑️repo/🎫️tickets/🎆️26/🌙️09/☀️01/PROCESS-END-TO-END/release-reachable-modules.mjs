import { readFileSync, realpathSync } from "node:fs";
import { dirname, relative, resolve, sep } from "node:path";
import ts from "typescript";

const workspace = realpathSync(process.cwd());
const options = { module: ts.ModuleKind.Preserve, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true };
const cache = ts.createModuleResolutionCache(workspace, path => path, options);
const queue = process.argv.slice(2).map(file => resolve(file));
const parents = new Map(queue.map(path => [path, null]));
const local = path => path.startsWith(workspace+sep) && !path.includes(sep+"node_modules"+sep) && !path.includes(sep+".cache"+sep);
const name = path => relative(workspace, path);
const chain = (file, specifier) => {
  const edges = [specifier];
  for (let at = file; at; at = parents.get(at)) edges.unshift(name(at));
  return edges;
};
const unresolved = [];
const significant = [];
const missing = new Set();
for (const file of queue) {
  const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest);
  const observe = specifier => {
    if (!specifier.startsWith(".") && !specifier.startsWith("@semio-tech/")) return;
    if (specifier.includes("?") || specifier.endsWith(".json") || specifier.endsWith(".css")) return;
    const target = ts.resolveModuleName(specifier, file, options, ts.sys, cache).resolvedModule?.resolvedFileName;
    if (!target || target.endsWith(".d.ts")) {
      if (!missing.has(specifier)) unresolved.push(chain(file, specifier));
      missing.add(specifier);
      return;
    }
    const physical = realpathSync(target);
    if (!local(physical) || !/\.(?:mjs|js|ts|jsx|tsx)$/u.test(physical) || parents.has(physical)) return;
    parents.set(physical, file);
    queue.push(physical);
    if (/\/(?:🧩️puzzle|🌊️flow|📐️cad)\//u.test(physical) && significant.length < 20) significant.push(chain(physical, "[module]"));
  };
  function visit(node) {
    if (ts.isImportDeclaration(node) && ts.isStringLiteral(node.moduleSpecifier) && !node.importClause?.isTypeOnly) observe(node.moduleSpecifier.text);
    if (ts.isExportDeclaration(node) && node.moduleSpecifier && ts.isStringLiteral(node.moduleSpecifier) && !node.isTypeOnly) observe(node.moduleSpecifier.text);
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteralLike(node.arguments[0])) {
      observe(node.arguments[0].text);
    }
    ts.forEachChild(node, visit);
  }
  visit(source);
}
console.log(JSON.stringify({ visited: parents.size, missing: unresolved, significant }, null, 2));
