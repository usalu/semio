import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "./🧬️schema.json" with { type: "json" };
import { localSiteCatalogRootV1 } from "../🟦️.ts";

test("the distribution passes the managed products root to the local-site selector", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  expect(localSiteCatalogRootV1(fixture.products, fixture.variant, fixture.renderer, fixture.mode, fixture.expected, undefined)).toBe(fixture.expected);
  expect(() => localSiteCatalogRootV1(fixture.workspace, fixture.variant, fixture.renderer, fixture.mode, fixture.expected, undefined)).toThrow();
  const source = readFileSync(new URL("../../../📜️script.ts", import.meta.url), "utf8");
  const tree = ts.createSourceFile("distribution.ts", source, ts.ScriptTarget.Latest, true);
  const calls: ts.CallExpression[] = [];
  const visit = (node: ts.Node) => { if (ts.isCallExpression(node) && node.expression.getText(tree) === "localSiteCatalogRootV1") calls.push(node); ts.forEachChild(node, visit); };
  visit(tree);
  expect(calls).toHaveLength(1);
  const argument=calls[0]!.arguments[0]!;
  const initializer=(node:ts.Node):ts.Expression|undefined=>{
    if(ts.isVariableDeclaration(node)&&node.name.getText(tree)===argument.getText(tree))return node.initializer;
    return ts.forEachChild(node,initializer);
  };
  const root=ts.isIdentifier(argument)?initializer(tree):argument;
  expect(root&&ts.isCallExpression(root)&&root.expression.getText(tree)).toBe("repositoryCachePartitionRootV1");
  expect(root&&ts.isCallExpression(root)&&root.arguments.map(arg=>arg.getText(tree))).toEqual(["workspace",'"products"']);
});
