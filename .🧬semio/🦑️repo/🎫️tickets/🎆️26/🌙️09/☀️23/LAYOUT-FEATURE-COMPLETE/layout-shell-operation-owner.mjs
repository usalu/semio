/** 🔑️ Checks that the shell forwards its operation lease to the plugin startup hook. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import ts from "typescript";

const root = process.argv[2] ?? process.cwd();
const shell = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎮️focus-and-input";
const parse = async (...path) => {
  const file = join(root, shell, ...path);
  return ts.createSourceFile(file, await readFile(file, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
};
const find = (root, accepts) => {
  const matches = [];
  const visit = node => {
    if (accepts(node)) matches.push(node);
    ts.forEachChild(node, visit);
  };
  visit(root);
  return matches;
};
const caller = await parse("🟦️.tsx");
const hook = await parse("⌨️registers-and-context-menu", "🟦️.tsx");
const calls = find(caller, node => ts.isCallExpression(node) && node.expression.getText() === "useBrowserActorViewAndContextMenu");
assert.equal(calls.length, 1);
const [options] = calls[0].arguments;
assert.ok(ts.isObjectLiteralExpression(options));
const refs = options.properties.filter(node => ts.isPropertyAssignment(node) && node.name.getText() === "pluginOpInFlightRef");
assert.equal(refs.length, 1, "The startup hook must receive the shell operation lease");
assert.equal(refs[0].initializer.getText(), "core.pluginOpInFlightRef");
const usesLease = node => ts.isPropertyAccessExpression(node) && node.name.text === "current" &&
  (ts.isIdentifier(node.expression) && node.expression.text === "pluginOpInFlightRef" ||
   ts.isPropertyAccessExpression(node.expression) && node.expression.name.text === "pluginOpInFlightRef");
assert.ok(find(hook, usesLease).length > 0);
console.log("The Layout startup hook receives and reads the shell's operation lease.");
