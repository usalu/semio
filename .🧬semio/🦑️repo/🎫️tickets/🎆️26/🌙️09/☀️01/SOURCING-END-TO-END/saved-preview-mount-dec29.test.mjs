import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import ts from "typescript";

test("the saved preview view and writer use the exact same mounted shell", () => {
  const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx";
  const tree = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const owners = new Map();
  const visit = node => {
    if (ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) {
      const name = node.tagName.getText(tree);
      const attr = name === "LastPictureViewV1" ? "shellRoot" : name === "LastPictureKeeperV1" ? "shell" : undefined;
      if (attr) {
        const expression = node.attributes.properties.find(prop => prop.name?.getText(tree) === attr)?.initializer?.expression;
        if (expression) owners.set(name, expression);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(tree);
  assert.equal(owners.size, 2);
  const writer = owners.get("LastPictureKeeperV1");
  assert.ok(ts.isArrowFunction(writer) && ts.isPropertyAccessExpression(writer.body));
  assert.equal(writer.body.name.text, "current");
  assert.equal(owners.get("LastPictureViewV1").getText(tree), writer.body.expression.getText(tree));
});
