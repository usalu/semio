import { readFileSync } from "node:fs";
import ts from "typescript";
import { expect, test } from "vitest";
import cases from "./footer.cases.json";
import { chromeHostedOpenPanelPositionStyle, type Anchor } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/⚓️panel-anchor/🟦️.ts";

const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🟠️footer-items/🟦️.tsx", "utf8");
const tree = ts.createSourceFile("footer.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
function descendants(node: ts.Node): ts.Node[] {
  return [node, ...node.getChildren(tree).flatMap(descendants)];
}
const footer = descendants(tree).find(node => ts.isVariableDeclaration(node) && node.name.getText(tree) === "footerItems")!;
for (const fixture of cases) {
  test(fixture.anchor, () => {
    const item = descendants(footer).find(node => ts.isObjectLiteralExpression(node) && node.properties.some(property => property.name?.getText(tree) === "content" && property.getText(tree).includes('anchor="' + fixture.anchor + '"')));
    expect(item).toBeDefined();
    expect(item!.getText(tree).includes("centered: true")).toBe(fixture.centered);
    expect(chromeHostedOpenPanelPositionStyle(fixture.anchor as Anchor).bottom).toBe("calc(-1 * var(--footer-band-height))");
  });
}
