import ts from "typescript";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧪️tests/🧫️fixtures/bootstrap-progress.json";
const path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts";
const fixture = JSON.parse(readFileSync(root, "utf8"));
const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
const serve = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "serveRootPlaygroundV1");
const calls = [];
function visit(node) {
  if (ts.isCallExpression(node)) {
    const name = node.expression.getText(source);
    if (name === "advanceScriptInvocation" && ts.isStringLiteral(node.arguments[1]) && ts.isStringLiteral(node.arguments[2])) {
      const value = `${node.arguments[1].text}:${node.arguments[2].text}`;
      if (fixture.includes(value)) assert.ok(ts.isAwaitExpression(node.parent));
      calls.push(value);
    }
    if (["readGeneratedCatalogProjection", "retainedPlaygroundSessionProjectionV1", "stagePlaygroundSession"].includes(name)) calls.push(name);
  }
  ts.forEachChild(node, visit);
}
visit(serve);
assert.deepEqual(calls.filter(value => fixture.includes(value)), fixture);
console.log("Bootstrap progress boundaries match fixture");
