import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";
import fixture from "./🔣️.json";
import { runtimeAssetStageTrees } from "../🟦️.ts";

test("the Canvas producer forwards the exact admitted phase and declared tree plan", async () => {
  const source = readFileSync(new URL("../🏗️producer/🟦️.ts", import.meta.url), "utf8");
  const ast = ts.createSourceFile("producer.ts", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const declaration = ast.statements.find(ts.isFunctionDeclaration);
  expect(declaration?.name?.text).toBe("publishCanvasRuntimeAssetsV1");
  const code = ts.transpileModule(declaration!.getText(ast).replace(/^export /, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const invocation = {}, phase = {}, calls: unknown[] = [];
  const stage = async (value: { workspace: string; invocation: unknown; phase: unknown; mode: string; trees(root: string): unknown }) => { calls.push(value); expect(value.trees(resolve("/products"))).toEqual(runtimeAssetStageTrees(resolve("/products"), value.mode)); };
  const admission = (actual: unknown, owner: string, budget: number) => { expect([actual, owner, budget]).toEqual([invocation, "canvas:runtime-assets", 60000]); return phase; };
  const publish = new Function("stageAdmittedArtifactTreesV1", "scriptCompilerAdmissionControlV1", "runtimeAssetStageTrees", `${code}; return publishCanvasRuntimeAssetsV1;`)(stage, admission, runtimeAssetStageTrees);
  for (const mode of fixture.modes) await publish("/workspace", invocation, mode);
  expect(calls.map((row: any) => [row.workspace, row.invocation, row.phase, row.mode])).toEqual(fixture.modes.map(mode => ["/workspace", invocation, phase, mode]));
});
