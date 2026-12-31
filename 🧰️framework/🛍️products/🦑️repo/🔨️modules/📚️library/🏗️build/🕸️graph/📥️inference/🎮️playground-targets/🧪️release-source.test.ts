import Ajv from "ajv";
import ts from "typescript";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "bun:test";
import projectSchema from "../../../🧬️schema/📋️project/🔣️.json";
import fixture from "./🧪️release-source.json";
import bimContribution from "../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🧬️schema/🔣️.json" with { type: "json" };
import { Database } from "bun:sqlite";
import processContribution from "../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🏭️process/🧬️schema/🔣️.json" with { type: "json" };
import flowContribution from "../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌊️flow/🧬️schema/🔣️.json" with { type: "json" };
import remodelContribution from "../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🧬️schema/🔣️.json" with { type: "json" };
import { playgroundReleaseSourceScopeV1 } from "./🎯️release-source.mjs";

const project = new Ajv({ strict: false }).compile({
  type: "object",
  $defs: projectSchema.$defs,
  properties: { runtimeSourceEntries: { $ref: "#/$defs/RuntimeSourceEntries" } },
});

for (const row of fixture.cases) {
  test(row.name, () => {
    const contribution = "factories" in row ? { ...fixture.source, browserSessionFactories: row.factories } : fixture.source;
    const source = playgroundReleaseSourceScopeV1(contribution, fixture.rendererRoot);
    expect(source.inputs).toEqual(["viteBundleSources"]);
    if (row.entries.length) {
      expect(project(source.metadata.semio)).toBe(true);
      expect(source.metadata.semio).toEqual({ sourceInputObservation: "freshness", runtimeSourceEntries: row.entries });
    } else {
      expect(source.metadata.semio?.sourceInputObservation).toBeUndefined();
    }
  });
}

test("Flow admits its authored factory-free release sources", () => {
  const flow = fixture.authoredFlow;
  const source = playgroundReleaseSourceScopeV1(flowContribution, fixture.rendererRoot);
  expect(source.inputs).toEqual(["viteBundleSources"]);
  expect(project(source.metadata.semio)).toBe(true);
  expect(source.metadata.semio).toEqual({ sourceInputObservation: "freshness", runtimeSourceEntries: flow.entries });
});

test("BIM declares its factory-free renderer and excludes foreign variant seeds", () => {
  const scope = playgroundReleaseSourceScopeV1(bimContribution, fixture.rendererRoot);
  expect(bimContribution.browserSessionFactories).toEqual([]);
  expect(project(scope.metadata.semio)).toBe(true);
  expect(scope.metadata.semio.sourceInputObservation).toBe("freshness");
  const db = new Database(":memory:");
  try {
    const entries = scope.metadata.semio.runtimeSourceEntries;
    const result = db.query("select count(*) total, sum(value like '%puzzle%') foreign_count from json_each(?)").get(JSON.stringify(entries)) as { total: number; foreign_count: number };
    expect(result).toEqual({ total: 3, foreign_count: 0 });
    expect(entries).toContain("{workspaceRoot}/" + bimContribution.browserEntry);
    expect(entries).toContain("{workspaceRoot}/" + bimContribution.releaseViteConfig);
    expect(entries).not.toContain("{workspaceRoot}/" + bimContribution.viteConfig);
  } finally { db.close(); }
});

test("the canonical build and graph observer select the same authored release config", () => {
  const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts";
  const source = readFileSync(path, "utf8"), tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  let expression = "";
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.getText(tree) === "buildViteArtifact") {
      const object = node.arguments[0];
      if (object && ts.isObjectLiteralExpression(object)) for (const prop of object.properties)
        if (ts.isPropertyAssignment(prop) && prop.name.getText(tree) === "config") expression = prop.initializer.getText(tree);
    }
    ts.forEachChild(node, visit);
  };
  visit(tree); expect(expression).not.toBe("");
  const code = ts.transpileModule("const result = " + expression + ";", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const select = Function("contribution", "workspace", "root", "join", "resolveDevContributionFile", "profile", code + "; return result;");
  const selected = select(bimContribution, "/workspace", "/dev", join, (_workspace: string, path: string) => path, "release");
  expect(selected).toBe(bimContribution.releaseViteConfig);
  const prototype = select(bimContribution, "/workspace", "/dev", join, (_workspace: string, path: string) => path, "prototype");
  expect(prototype).toBe(bimContribution.viteConfig);
  const fallback = select({...bimContribution,releaseViteConfig:undefined}, "/workspace", "/dev", join, (_workspace: string, path: string) => path, "release");
  expect(fallback).toBe(bimContribution.viteConfig);
  const entries = playgroundReleaseSourceScopeV1(bimContribution, fixture.rendererRoot).metadata.semio.runtimeSourceEntries;
  expect(entries).toContain("{workspaceRoot}/" + selected);
});

test("Process declares its factory-free browser release closure", () => {
  const scope = playgroundReleaseSourceScopeV1(processContribution, fixture.rendererRoot);
  expect(processContribution.browserSessionFactories).toEqual([]);
  expect(project(scope.metadata.semio)).toBe(true);
  expect(scope.metadata.semio).toEqual({ sourceInputObservation: "freshness", runtimeSourceEntries: [
    "{workspaceRoot}/" + processContribution.viteConfig,
    "{workspaceRoot}/" + processContribution.browserEntry,
    "{workspaceRoot}/" + fixture.rendererRoot + "/" + "🖥️renderer/⚛️react.ts",
  ] });
});


test.each([["Process", processContribution], ["Remodel", remodelContribution]] as const)("%s Vite and graph use the same authored session factories", (_name, contribution) => {
  expect(contribution.browserSessionFactories).toEqual([]);
  const scope = playgroundReleaseSourceScopeV1(contribution, fixture.rendererRoot);
  expect(project(scope.metadata.semio)).toBe(true);
  expect(scope.metadata.semio.runtimeSourceEntries).toEqual([
    "{workspaceRoot}/" + contribution.viteConfig,
    "{workspaceRoot}/" + contribution.browserEntry,
    "{workspaceRoot}/" + fixture.rendererRoot + "/🖥️renderer/⚛️react.ts",
  ]);
  const path = contribution.viteConfig;
  const tree = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  let factoryExpression: ts.Expression | undefined;
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.getText(tree) === "createFrameworkOsDevConfig") {
      const options = node.arguments[0];
      if (options && ts.isObjectLiteralExpression(options)) {
        const factories = options.properties.find(property => property.name?.getText(tree) === "browserSessionFactories");
        if (factories && ts.isPropertyAssignment(factories)) factoryExpression = factories.initializer;
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(tree);
  expect(factoryExpression?.getText(tree)).toBe("contribution.browserSessionFactories");
});
