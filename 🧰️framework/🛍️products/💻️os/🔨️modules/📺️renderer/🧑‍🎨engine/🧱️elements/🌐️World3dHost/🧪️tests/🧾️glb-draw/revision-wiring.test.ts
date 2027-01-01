/** 🧭️ Checks the live World JSX revision contract using TypeScript's independent parser. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import fixture from "./cases.json";

test("the mounted World and instance layer use the same local geometry revision", () => {
  const source = ts.createSourceFile("world.tsx", readFileSync(new URL("../../🟦️.tsx", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const matches: Record<string, string[]> = { host: [], layer: [] };
  const visit = (node: ts.Node) => {
    if (ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) {
      const tag = node.tagName.getText(source);
      for (const property of node.attributes.properties) {
        if (!ts.isJsxAttribute(property) || !property.initializer || !ts.isJsxExpression(property.initializer)) continue;
        const name = property.name.getText(source);
        if (tag === "div" && name === "data-world-geometry-revision") matches.host!.push(property.initializer.expression?.getText(source) ?? "");
        if (tag === "WorldInstancesLayer" && name === "sceneRevision") matches.layer!.push(property.initializer.expression?.getText(source) ?? "");
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  expect(matches).toEqual({ host: [fixture.revisionExpression], layer: [fixture.revisionExpression] });
});
