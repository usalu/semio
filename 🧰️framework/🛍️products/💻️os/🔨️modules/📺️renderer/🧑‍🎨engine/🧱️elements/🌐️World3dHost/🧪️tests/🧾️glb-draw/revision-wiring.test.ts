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


test("committed revision follows the World instance into its draw owner", () => {
  const paths = ["../../🟦️.tsx", "../../🧱️instance-layers/🟦️.tsx"];
  const tags = ["WorldInstancesLayer", "WorldInstanceNode"];
  for (let i = 0; i < paths.length; i++) {
    const source = ts.createSourceFile("world.tsx", readFileSync(new URL(paths[i]!, import.meta.url), "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    const matches: string[] = [];
    const visit = (node: ts.Node) => {
      if ((ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) && node.tagName.getText(source) === tags[i]) {
        for (const property of node.attributes.properties) if (ts.isJsxAttribute(property) && property.name.getText(source) === "committedRevision" && property.initializer && ts.isJsxExpression(property.initializer)) matches.push(property.initializer.expression?.getText(source) ?? "");
      }
      ts.forEachChild(node, visit);
    };
    visit(source);
    expect(matches).toEqual(["committedRevision"]);
  }
  const lanes = readFileSync(new URL("../../🌍️scene-lanes/🟦️.ts", import.meta.url), "utf8");
  expect(lanes).toContain("geometryRevisionRef.current.committedRevision !== committedRevision");
});
