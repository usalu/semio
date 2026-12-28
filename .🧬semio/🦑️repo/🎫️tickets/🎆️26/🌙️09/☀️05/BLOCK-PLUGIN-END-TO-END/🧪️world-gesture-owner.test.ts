import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { test } from "node:test";
import ts from "typescript";
import fixture from "./🧪️world-gesture-owner.json" with { type: "json" };

const world = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx";
const plan = world.replace("🌐️World3dHost", "📐️Canvas2dHost");

test("plan and world gesture bars use the scoped renderer owner", () => {
  for (const [file, value] of [[world, fixture.worldOwner], [plan, fixture.planOwner]] as const) {
    const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    const owners: (string | undefined)[] = [];
    function visit(node: ts.Node) {
      if ((ts.isJsxSelfClosingElement(node) || ts.isJsxOpeningElement(node)) && node.tagName.getText(source) === fixture.element) {
        const owner = node.attributes.properties.find(prop => ts.isJsxAttribute(prop) && prop.name.getText(source) === fixture.prop);
        owners.push(owner && ts.isJsxAttribute(owner) && owner.initializer && ts.isJsxExpression(owner.initializer)
          ? owner.initializer.expression?.getText(source) : undefined);
      }
      ts.forEachChild(node, visit);
    }
    visit(source);
    assert.deepEqual(owners, [value], file);
  }
});
