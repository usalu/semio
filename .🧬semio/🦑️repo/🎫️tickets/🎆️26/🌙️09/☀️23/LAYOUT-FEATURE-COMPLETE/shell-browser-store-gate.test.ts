import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";
import fixture from "./shell-browser-store-gate-fixture.json" with { type: "json" };

const scopePath = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
const ownerPath = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
const base = "91fa4112a8efd5e9d2334921cd70284a72bb895254cb768a32432c838949a18d";
const projected = "2aabe4d0271626cb23f2d0edd2cc81f563ae5448e80824c1ff53606c11189a2c";
const liveScope = () => readFileSync(scopePath, "utf8");
const sourceFile = (name: string, text: string) => ts.createSourceFile(name, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const digest = (text: string) => createHash("sha256").update(text).digest("hex");
const compile = (text: string) => ts.transpileModule(text, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;

function owner(source: string) {
  const file = sourceFile("library.tsx", source);
  const declaration = file.statements.flatMap(node => ts.isVariableStatement(node) ? [...node.declarationList.declarations] : [])
    .find(node => node.name.getText(file) === "shellBrowserDocumentsV1");
  assert.ok(declaration?.initializer && ts.isArrowFunction(declaration.initializer));
  return { parameters: declaration.initializer.parameters.length, script: `const shellBrowserDocumentsV1 = ${declaration.initializer.getText(file)};` };
}

function scope(source: string) {
  const file = sourceFile("scope.tsx", source);
  const fn = file.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "buildScopeState");
  assert.ok(fn && ts.isFunctionDeclaration(fn) && fn.body);
  const startup = fn.body.statements.find(node => ts.isIfStatement(node) && node.expression.getText(file) === "scope.ownsPage" && node.getText(file).includes("documentLibraryViewV1.bind"));
  assert.ok(startup);
  const calls: ts.CallExpression[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isCallExpression(node) && node.expression.getText(file) === "shellBrowserDocumentsV1") calls.push(node);
    ts.forEachChild(node, visit);
  };
  visit(fn);
  const imported = calls.find(node => node.parent.getText(file).includes("keepImportedProgramV1"));
  assert.ok(imported);
  return { startup: startup.getText(file), imported: imported.getText(file), arities: calls.map(node => node.arguments.length) };
}

const captured = process.env.SEMIO_LAYOUT_BOOT_SCOPE_SOURCE;
test("the captured browser store startup and import use the retained one-argument owner", { skip: !captured }, () => {
  assert.ok(captured);
  const read = (path: string) => readFileSync(resolve(captured, path), "utf8");
  const source = read(scopePath);
  const policy = owner(read(ownerPath));
  assert.equal(policy.parameters, 1);
  assert.equal(digest(source), base);
  const before = scope(source);
  const context = (row: typeof fixture[number], bind: (value: unknown) => void) => ({
    core: { localDataDir: row.dataDirectory }, scope: { ownsPage: row.ownsPage },
    documentLibraryViewV1: { bind }, readViteSEnv: () => row.flag,
  });
  assert.throws(() => runInNewContext(compile(policy.script + before.startup), context(fixture[0], () => {})), /localDataDir is not defined/);
  assert.throws(() => runInNewContext(compile(policy.script + before.imported), context(fixture[0], () => {})), /localDataDir is not defined/);

  const call = 'shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE")';
  const next = source.replaceAll(call + ", localDataDir)", call + ")").replace(call + ", core.localDataDir)", call + ")");
  assert.equal(digest(next), projected);
  const after = scope(next);
  assert.deepEqual(after.arities, [1, 1, 1]);
  for (const row of fixture) {
    const binding: boolean[] = [];
    const env = context(row, value => binding.push(value !== null));
    runInNewContext(compile(policy.script + after.startup), env);
    assert.deepEqual(binding, row.ownsPage ? [row.captured] : []);
    assert.equal(runInNewContext(compile(policy.script + after.imported), env), row.captured);
  }
});

test("the live scope's calls pass the directory to the directory-aware owner", () => {
  const policy = owner(readFileSync(ownerPath, "utf8"));
  const live = scope(liveScope());
  assert.equal(policy.parameters, 2);
  assert.deepEqual(live.arities, [2, 2, 2]);
  assert.match(live.startup, /VITE_S_BROWSER_STORE.*core\.localDataDir/);
  for (const row of fixture) {
    assert.equal(runInNewContext(compile(policy.script + live.imported), {
      core: { localDataDir: row.dataDirectory }, readViteSEnv: () => row.flag,
    }), row.live);
  }
});
