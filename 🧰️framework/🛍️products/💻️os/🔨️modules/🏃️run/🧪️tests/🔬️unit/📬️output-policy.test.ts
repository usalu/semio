import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import ts from "typescript";
import outputSchema from "../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🧬️schema/📬️output.json";
import outputPolicy from "./📬️output-policy.json";

test("the workflow launch supplies a bounded streaming policy", () => {
  const source = ts.createSourceFile("bootstrap.ts", readFileSync(new URL("../../🏗️bootstrap/🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest);
  const calls: ts.CallExpression[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "runOwnedCommand") calls.push(node);
    ts.forEachChild(node, visit);
  };
  visit(source);
  expect(calls).toHaveLength(1);
  const options = calls[0]?.arguments[5];
  if (!options || !ts.isObjectLiteralExpression(options)) throw Error("Workflow command options required");
  const output = options.properties.find(node => ts.isPropertyAssignment(node) && node.name.getText(source) === "output");
  if (!output || !ts.isPropertyAssignment(output) || !ts.isObjectLiteralExpression(output.initializer)) throw Error("Workflow output policy required");
  const values = Object.fromEntries(output.initializer.properties.map(property => {
    if (!ts.isPropertyAssignment(property)) throw Error("Static workflow output field required");
    const value = property.initializer;
    return [property.name.getText(source), ts.isNumericLiteral(value) ? Number(value.text) : value.kind === ts.SyntaxKind.TrueKeyword];
  }));
  expect(new Ajv({ strict: true }).compile(outputSchema)(values)).toBe(true);
  expect(values).toEqual(outputPolicy);
});
