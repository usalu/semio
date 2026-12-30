import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";

const source = readFileSync(join(import.meta.dir, "verify-batch-lock-1438.ts"), "utf8");
const ast = ts.createSourceFile("verify.ts", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
let matches: ts.VariableDeclaration[] = [];
function visit(node: ts.Node) {
  if (ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && node.name.text === "selection") matches.push(node);
  ts.forEachChild(node, visit);
}
visit(ast);
if (matches.length !== 1 || !matches[0]!.initializer) throw new Error("selection declaration changed");
const code = ts.transpileModule(`return (${matches[0]!.initializer!.getText(ast)});`, { compilerOptions: { target: ts.ScriptTarget.ESNext } }).outputText;
const create = new Function("plan", "applied", "stageDirectories", "stagePin", code);

test("snapshot selection carries exactly the reviewed prerequisite path and pin", () => {
  const path = "source/api.rs", sha256 = "a".repeat(64);
  const applied = [{ stage: { id: "one" }, entries: [{ path: "other", base: null, after: "b".repeat(64) }] }];
  const base = [applied, ["one"], () => "c".repeat(64)] as const;
  expect(create({ sourcePrerequisites: { [path]: sha256 } }, ...base)).toEqual({ version: 1, stages: [{ id: "one", sha256: "c".repeat(64) }], entries: applied[0]!.entries, prerequisites: [{ path, sha256 }] });
  expect(create({}, ...base)).not.toHaveProperty("prerequisites");
});
