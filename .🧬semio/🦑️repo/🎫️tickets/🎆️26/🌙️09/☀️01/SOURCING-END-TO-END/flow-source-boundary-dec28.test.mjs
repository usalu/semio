import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import test from "node:test";
import ts from "typescript";
import cases from "./flow-source-boundary-dec28.json" with { type: "json" };
const options = { module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true };
const devRoot = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev") + "/";
const variantsRoot = resolve("✏️s/🧑‍💻dev") + "/";
function links(entry) {
  const pending = [resolve(entry)], visited = new Set(), flow = new Set();
  while (pending.length) {
    const file = pending.pop(); if (visited.has(file)) continue; visited.add(file);
    const tree = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
    for (const ref of tree.referencedFiles) pending.push(resolve(dirname(file), ref.fileName));
    function link(specifier) {
      if (specifier === "@semio-tech/flow-core" || specifier === "@semio-tech/flow-core/🌐️flow-browser.js") { flow.add(specifier); return; }
      const target = ts.resolveModuleName(specifier, file, options, ts.sys).resolvedModule?.resolvedFileName;
      if (target && (target.startsWith(devRoot) || target.startsWith(variantsRoot))) pending.push(target);
    }
    function visit(node) {
      if ((ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier && ts.isStringLiteral(node.moduleSpecifier)) link(node.moduleSpecifier.text);
      if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteral(node.arguments[0])) link(node.arguments[0].text);
      if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument) && ts.isStringLiteral(node.argument.literal)) link(node.argument.literal.text);
      ts.forEachChild(node, visit);
    }
    visit(tree);
  }
  return [...flow].sort();
}
for (const row of cases) test(row.name, () => assert.deepEqual(links(row.entry), [...row.expected].sort()));
