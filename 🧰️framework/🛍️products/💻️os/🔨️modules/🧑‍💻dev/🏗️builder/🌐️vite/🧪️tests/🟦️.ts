import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import fixtures from "./🔣️.json";

test("playground activation does not prefetch missing components", () => {
  const url = new URL("../🟦️.ts", import.meta.url);
  const tree = ts.createSourceFile(url.pathname, readFileSync(url, "utf8"), ts.ScriptTarget.Latest, true);
  const values: string[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.getText(tree) === "semioActivationVitePlugin") {
      const options = node.arguments[0];
      if (options && ts.isObjectLiteralExpression(options)) {
        for (const property of options.properties) if (ts.isPropertyAssignment(property) && property.name.getText(tree) === "prefetchMissingComponents") values.push(property.initializer.getText(tree));
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(tree);
  expect(values).toHaveLength(1);
  for (const fixture of fixtures) expect(Function("hostPlayground", "return (" + values[0] + ")")(fixture.hostPlayground)).toBe(fixture.prefetch);
});
