import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import { activationCutSourceRootV1 } from "../📨️demand/🟦️.ts";

const path = new URL("../🏭️runtime/🟦️.ts", import.meta.url);
const tree = ts.createSourceFile(path.pathname, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
const calls = (name: string): ts.CallExpression[] => {
  const found: ts.CallExpression[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.getText(tree) === name) found.push(node);
    ts.forEachChild(node, visit);
  };
  visit(tree);
  return found;
};

test("lazy builds receive the one process envelope once and issue a derived invocation and control per build", () => {
  const receives = calls("receiveScriptProcessInvocation");
  expect(receives.length).toBe(1);
  const enclosing = (node: ts.Node): string[] => { const names: string[] = []; for (let row = node.parent; row; row = row.parent) if (ts.isVariableDeclaration(row)) names.push(row.name.getText(tree)); return names; };
  expect(enclosing(receives[0]!)).toContain("serverInvocation");
  const handled = calls("withHandledScriptInvocationSignalV1");
  expect(handled.length).toBe(2);
  expect(handled.map(call => call.arguments[0]!.getText(tree))).toEqual(["original", "original"]);
  expect(handled.map(call => call.arguments[1]!.getText(tree))).toEqual(["signal", "controller.signal"]);
  for (const call of handled) {
    expect(ts.isAwaitExpression(call.parent)).toBe(true);
    expect(call.arguments[2]!.getText(tree)).toMatch(/^async child\s*=>/);
  }
  const controls = calls("scriptCompilerAdmissionControlV1");
  expect(controls.length).toBe(2);
  expect(controls.map(call => call.arguments[0]!.getText(tree))).toEqual(["child", "child"]);
  expect(controls.map(call => call.arguments[1]!.getText(tree))).toEqual(['"vite:scoped-plugin-roster"', '"vite:lazy-activate:"+pluginId']);
  expect(readFileSync(path, "utf8")).not.toMatch(/control\s*=\s*\{\s*\.\.\./);
});

test("lazy activation checks prepared closure and publishes every repaired member", () => {
  expect(calls("runtimeComponentClosure").length).toBeGreaterThan(0);
  expect(calls("preparedComponentVerdict").length).toBeGreaterThan(0);
  const build = calls("buildComponentClosureV1")[0]!;
  expect(build.arguments[1]!.getText(tree)).toBe("missing");
  expect(readFileSync(path, "utf8")).toMatch(/for \(const id of closure\).*publishOne\(id/s);
});

test("lazy readiness verifies source and artifact identity and isolates prefetch failures", () => {
  expect(calls("readStagedSourceContentHash").length).toBeGreaterThan(0);
  expect(calls("activationComponentDigestV1").length).toBeGreaterThan(1);
  const source = readFileSync(path, "utf8");
  expect(calls("runtimeComponentClosure")[0]!.arguments[1]!.getText(tree)).toBe("[{ id: pluginId, appScoped: true }]");
  expect(source).toMatch(/try \{\s*if \(await ready\(row\.pluginId\)\)/);
  const instance = readFileSync(new URL("../../../♻️activation/🪪️instance/🟦️.ts", import.meta.url), "utf8");
  expect(instance).toContain("row.sourceContentSha256 === input.sourceContentSha256");
});

test("replay uses the provided source root and refuses recovery or prefetch", () => {
  const sources = calls("stagedComponentFacts")[0]!;
  expect(sources.arguments[2]!.getText(tree)).toBe("sourceRoot");
  expect(calls("activationCutSourceRootV1")[0]!.arguments[0]!.getText(tree)).toBe("options");
  expect(activationCutSourceRootV1({ replaySourceRoot: "/replay" })).toBe("/replay");
  const source = readFileSync(path, "utf8");
  expect(source).toMatch(/if \(isReady\) return;\s*if \(options\.replaySourceRoot !== undefined\) throw Error/);
  expect(source).toContain('if (options.replaySourceRoot === undefined && options.prefetchMissingComponents !== false)');
});


test("lazy extension verification awaits the installed bytes with cancellation", () => {
  const checks = calls("installed");
  expect(checks.length).toBeGreaterThanOrEqual(3);
  for (const check of checks) {
    expect(ts.isAwaitExpression(check.parent)).toBe(true);
    expect(check.arguments.length).toBe(4);
    expect(["signal", "undefined"]).toContain(check.arguments[3]!.getText(tree));
  }
  const source = readFileSync(path, "utf8");
  expect(source).toContain("activationComponentDigestV1(join(options.moduleRoot, component.directoryName), signal)");
});


test("extension route and store share the serve-owned publication gate", () => {
  const runtime = readFileSync(path, "utf8");
  const builder = readFileSync(new URL("../../../🏗️builder/🌐️vite/📦️release.ts", import.meta.url), "utf8");
  expect(runtime).toContain("generationGate.write(");
  expect(runtime).toContain("server.middlewares.use((request, response, next) => { void guard(");
  expect(builder).toContain("receiptDirectory, extensionGate, playRoot: playDir");
  expect(builder).toContain("mutate: work => extensionGate!.write(work)");
});
