import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import ts from "typescript";
import fixture from "./required-routing.json" with { type: "json" };

test("live React routes the declared boot set into required activation", () => {
  expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["variant","required"],properties:{variant:{type:"string"},required:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false},fixture)).toBe(true);
  const source = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
  const file = ts.createSourceFile("playground.ts", source, ts.ScriptTarget.Latest, true);
  let initializer: ts.Expression | undefined;
  const visit = (node: ts.Node) => {
    if (ts.isVariableDeclaration(node) && node.name.getText(file) === "required") initializer = node.initializer;
    ts.forEachChild(node, visit);
  };
  visit(file);
  expect(initializer).toBeDefined();
  const route = new Function("request", "componentIds", `return ${initializer!.getText(file)};`);
  const db = new Database(":memory:");
  try {
    const boot = new Set(["procedural", "flow"]);
    for (const row of fixture.cases) {
      const oracle = db.query<{required:number}, [string]>("select ?1 in ('generation3d', 'sourcing', 'cad') as required").get(row.variant)!;
      expect(Boolean(oracle.required)).toBe(row.required);
      expect(route({variant:row.variant}, boot)).toBe(row.required ? boot : undefined);
    }
  } finally { db.close(); }
});
