/** 🎛️ The CAD consumer clears a published preview when the shared gumball cancels. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import fixture from "./🔣️.json";

const source = readFileSync(new URL("../../🔖️interaction/🟦️.tsx", import.meta.url), "utf8");
const file = ts.createSourceFile("interaction.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
let callback: ts.Expression | undefined;
function visit(node: ts.Node): void {
  if (ts.isJsxSelfClosingElement(node) && node.tagName.getText(file) === "UnifiedGumball") {
    const attribute = node.attributes.properties.find((item): item is ts.JsxAttribute => ts.isJsxAttribute(item) && item.name.getText(file) === "onDragCancel");
    if (attribute && attribute.initializer && ts.isJsxExpression(attribute.initializer)) callback = attribute.initializer.expression;
  }
  ts.forEachChild(node, visit);
}
visit(file);
test("neutral cancellation fixture validates", () => expect(new Ajv().validate(fixture.schema, fixture.cases)).toBe(true));
for (const row of fixture.cases) test(`CAD cancellation ${row.reason} clears preview without committing`, () => {
  expect(callback).toBeDefined();
  const beforeRef = { current: { position: [1, 2, 3] } }, pivotRef = { current: [1, 2, 3] };
  let ended = 0, committed = 0;
  const props = { onPreviewEnd: () => { ended++; }, onCommit: () => { committed++; } };
  const javascript = ts.transpile(`return (${callback!.getText(file)});`, { target: ts.ScriptTarget.ESNext });
  const cancel = new Function("beforeRef", "pivotRef", "props", javascript)(beforeRef, pivotRef, props) as (reason: string) => void;
  cancel(row.reason);
  expect(beforeRef.current).toBeNull();
  expect(pivotRef.current).toBeNull();
  expect(ended).toBe(row.previewEnds);
  expect(committed).toBe(row.commits);
});
