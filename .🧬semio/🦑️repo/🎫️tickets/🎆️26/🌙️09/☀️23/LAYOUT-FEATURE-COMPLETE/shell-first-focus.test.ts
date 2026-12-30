import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import { Script } from "node:vm";
import ts from "typescript";
import fixture from "./shell-first-focus-fixture.json" with { type: "json" };

const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🔸️update-space-panel/🟦️.ts";
const digest = (source: string) => createHash("sha256").update(source).digest("hex");

function firstFocusEffect(source: string): Script {
  const file = ts.createSourceFile("update-space-panel.ts", source, ts.ScriptTarget.Latest, true);
  const hook = file.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "useUpdateSpacePanelState");
  assert.ok(hook && ts.isFunctionDeclaration(hook) && hook.body);
  const effect = hook.body.statements.find(node =>
    ts.isExpressionStatement(node) && ts.isCallExpression(node.expression) &&
    node.expression.expression.getText(file) === "useEffect" &&
    node.expression.arguments[0]?.getText(file).includes("seededFocusedProgramKeyRef"));
  assert.ok(effect && ts.isExpressionStatement(effect) && ts.isCallExpression(effect.expression));
  const callback = effect.expression.arguments[0].getText(file);
  const js = ts.transpileModule(`(${callback})()`, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  return new Script(js);
}

function execute(effect: Script, row: typeof fixture.cases[number]) {
  const messages: unknown[] = [];
  const seededFocusedProgramKeyRef = { current: row.previous };
  effect.runInNewContext({
    session: { app: { windowKinds: [], defaultLayout: {} } },
    focusedProgramKey: fixture.nextKey,
    focusedSpawnedId: null,
    seededFocusedProgramKeyRef,
    sessionLayoutBeforeSpawnRef: { current: row.restored },
    appLabelsOverlay: null,
    uiTerminology: "native",
    uiLocale: "en",
    withLocalizedWindowKindLabels: (kinds: unknown) => kinds,
    resolveFrameworkLayoutSeed: () => ({ modeLayout: "seeded" }),
    seededActiveWindowId: (layout: string) => `window:${layout}`,
    dispatch: (message: unknown) => messages.push(structuredClone(message)),
  });
  return { messages, key: seededFocusedProgramKeyRef.current };
}

const capture = process.env.SEMIO_LAYOUT_BOOT_SCOPE_SOURCE;
test("the captured first mounted session reaches the missing binding", { skip: !capture }, () => {
  assert.ok(capture);
  const source = readFileSync(resolve(capture, path), "utf8");
  assert.equal(digest(source), "6a2fe39ca1dbf4d21d32880948db0aa0a3b01fc49e5717ea80d3c4d14995058a");
  const target = "    if (seededFocusedProgramKeyRef.current === focusedProgramKey) return;";
  const revised = source.replace(target, "    const previous = seededFocusedProgramKeyRef.current;\n    if (previous === focusedProgramKey) return;");
  assert.equal(digest(revised), "5acdcee8c38ffc8ec675cb22c406af29b1287e6ff7289216010410f71f1dfa62");
  assert.throws(() => execute(firstFocusEffect(source), fixture.cases[0]), /previous is not defined/);
  for (const row of fixture.cases) {
    assert.deepEqual(execute(firstFocusEffect(revised), row), { messages: row.actions, key: fixture.nextKey }, row.name);
  }
});

test("primary focus keeps startup, repeated focus and restored layout distinct", () => {
  const effect = firstFocusEffect(readFileSync(path, "utf8"));
  for (const row of fixture.cases) {
    assert.deepEqual(execute(effect, row), { messages: row.actions, key: fixture.nextKey }, row.name);
  }
});
