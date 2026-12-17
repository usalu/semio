/** 🧪️ Runs exact staged renderer and gesture fragments against a neutral race fixture and SQLite. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import ts from "typescript";

const stage = Bun.argv[2] ?? ".cache/drgs";
const coordinator = stage === ".cache/drgp" || stage === ".cache/drgq" || stage === ".cache/drgm" || stage === ".cache/drcomp";
const paths = (await Bun.file(stage + "/stage.json").json()).bases;
const rangePaths = (await Bun.file(".cache/drcomp/stage.json").json()).bases;
const gesturePath = resolve(stage + "/tree/" + Object.keys(paths).find((path) => path.endsWith("🕹️gesture/🟦️.ts")));
const gatePath = resolve(".cache/drcomp/tree/" + Object.keys(rangePaths).find((path) => path.endsWith("🟦️.ts")));
const treePath = Object.keys(paths).find((path) => path.endsWith("🌳️Tree/🟦️.tsx"));
const nodePath = Object.keys(paths).find((path) => path.endsWith("🧱️node-tree/🟦️.tsx"));
const fixture = await Bun.file(new URL("./draw-tree-range-gesture-cases.json", import.meta.url)).json();

const options = { strict: true, noEmit: true, allowImportingTsExtensions: true, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, target: ts.ScriptTarget.ESNext, types: [] };
const host = ts.createCompilerHost(options);
host.resolveModuleNames = (names, containingFile) => names.map((specifier) =>
  containingFile === gesturePath && specifier === "../🟦️.ts"
    ? { resolvedFileName: gatePath, extension: ts.Extension.Ts }
    : ts.resolveModuleName(specifier, containingFile, options, host).resolvedModule);
const diagnostics = ts.getPreEmitDiagnostics(ts.createProgram([gesturePath, gatePath], options, host));
assert.deepEqual(diagnostics.map((diagnostic) => ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n")), []);

const bundle = await Bun.build({
  entrypoints: [gesturePath],
  write: false,
  plugins: [{
    name: "staged range contract",
    setup(builder) {
      builder.onResolve({ filter: /^\.\.\/🟦️\.ts$/u }, ({ importer }) => importer === gesturePath ? { path: gatePath } : undefined);
    },
  }],
});
assert(bundle.success, JSON.stringify(bundle.logs));
const { createTreeRangeGesture } = await import("data:text/javascript;base64," + Buffer.from(await bundle.outputs[0].text()).toString("base64"));

const sql = new Database(":memory:");
const verdict = sql.query(
  "select not (?3 or ?4) and not exists(select 1 from json_each(?1) i where i.value is not json_extract(?2, '$.' || i.key)) as allowed",
);
for (const row of fixture.cases) {
  let current = { ...fixture.scope };
  const inflight = [];
  const commits = [];
  const errors = [];
  let reads = 0;
  const gesture = createTreeRangeGesture({
    identity: () => current,
    capture: () => { ++reads; return { scope: current, expansion: { [fixture.anchor]: true } }; },
    scope: () => current,
    prepare: (request, signal) => new Promise((settle) => inflight.push({ request, signal, settle })),
    commit: (request) => commits.push(request),
    fail: (error) => errors.push(error),
  });
  assert.equal(gesture.select(fixture.anchor, false), false);
  assert.equal(reads, 0, "ordinary click must avoid expansion capture");
  assert.equal(gesture.select(fixture.focus, true), true);
  assert.equal(inflight[0].request.anchor, fixture.anchor);
  assert.equal(inflight[0].request.focus, fixture.focus);
  assert.equal(inflight[0].request.expansion[fixture.anchor], true);
  if (row.ordinary) assert.equal(gesture.select("root␟row-81", false), false);
  if (row.dispose) gesture.dispose();
  if (row.second) {
    assert.equal(gesture.select("root␟row-190", true), true);
    assert.equal(inflight[1].request.anchor, fixture.anchor);
    assert.equal(inflight[0].signal.aborted, true);
  }
  current = { ...current, ...row.change };
  for (const { request, settle } of inflight) {
    settle({ kind: "ready", version: 1, requestId: request.requestId, scope: request.scope, candidate: "candidate-" + request.requestId, targetCount: 192 });
    await Promise.resolve();
  }
  const independent = verdict.get(JSON.stringify(fixture.scope), JSON.stringify(current), row.ordinary ? 1 : 0, row.dispose ? 1 : 0).allowed;
  assert.equal(independent, row.commit, row.name);
  assert.deepEqual(errors, [], row.name);
  assert.equal(commits.length, row.commit, row.name);
  if (row.commit) assert.equal(commits[0].requestId, row.second ? 2 : 1, row.name);
  if (row.ordinary || row.dispose) assert.equal(inflight[0].signal.aborted, true, row.name);
}
sql.close();

function syntax(source, filename) {
  const result = ts.transpileModule(source, { fileName: filename, reportDiagnostics: true, compilerOptions: { jsx: ts.JsxEmit.React, target: ts.ScriptTarget.ESNext } });
  assert.deepEqual(result.diagnostics.map((diagnostic) => diagnostic.messageText), [], filename);
  return result.outputText;
}
const staged = Object.fromEntries(await Promise.all(Object.entries(paths).map(async ([path, base]) => {
  const source = await readFile(stage + "/tree/" + path, "utf8");
  if (base && !(coordinator && (path === nodePath || path.includes("♻️tree-row-reuse")))) assert.equal(new Bun.CryptoHasher("sha256").update(await readFile(path)).digest("hex"), base, path);
  if (path.endsWith(".json")) JSON.parse(source);
  else syntax(source, path);
  return [path, source];
})));
const file = ts.createSourceFile(treePath, staged[treePath], ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
let click;
function inspect(node) {
  if (ts.isVariableDeclaration(node) && node.name.getText(file) === "handleSelectItem") click = node.initializer.arguments[0].getText(file);
  ts.forEachChild(node, inspect);
}
inspect(file);
assert(click);
const local = [];
const names = ["suppressPaletteClickRef", "selectionStoreRef", "anchorIdRef", "interactionMergeFromModifiers", "getTreeItemOrderedIds", "getTreeNextSelectionState", "resolvedSections", "sectionItemsById", "itemItemsById", "selectionMode", "updateSelection"];
const values = [{ current: false }, { current: { getSelectedIds: () => { local.push("read"); return []; } } }, { current: "old" }, (event) => event.shiftKey ? "range" : "replace", () => { local.push("walk"); return []; }, () => { local.push("resolve"); return { anchorId: "new", selectedIds: ["row"] }; }, [], {}, {}, "multiple", () => local.push("update")];
const mountedClick = Function(...names, syntax("return (" + click + ")", "click.ts"))(...values);
const item = { id: "row", onSelectionIntent: (extend) => { local.push(extend ? "claim" : "observe"); return extend; }, onClick: () => local.push("dispatch") };
mountedClick({ shiftKey: true }, item, { id: "section" }, []);
assert.deepEqual(local.splice(0), ["claim"]);
assert.equal(values[2].current, "old");
mountedClick({ shiftKey: false }, item, { id: "section" }, []);
assert.deepEqual(local.splice(0), ["observe", "read", "resolve", "update", "dispatch"]);
mountedClick({ shiftKey: true }, { ...item, onSelectionIntent: undefined }, { id: "section" }, []);
assert.deepEqual(local.splice(0), ["read", "walk", "resolve", "update", "dispatch"]);
const nodes = staged[nodePath];
assert(nodes.includes("treeWindowPathOf(parentAuthoredPath, record.key)"));
assert(nodes.includes("rangeGesture, authoredPath))"));
assert(nodes.includes("treeWindowPathOf(context.windowPath, sectionRecord.key)"));
assert(nodes.includes("!record.disabled && pickClick && rangeGesture && authoredPath"));
console.log("Passed " + fixture.cases.length + " SQLite-backed gesture races, staged source guards and syntax, strict gesture typecheck, and 3 exact Tree event paths");

const interpreterAst = ts.createSourceFile(nodePath, nodes, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
let itemRenderer;
let walkFactory;
function inspectInterpreter(node) {
  if (ts.isFunctionDeclaration(node) && node.name?.text === "treeItemToTreeData") itemRenderer = node;
  if (ts.isVariableDeclaration(node) && node.name.getText(interpreterAst) === "walked") walkFactory = node.initializer.arguments[0].getText(interpreterAst);
  ts.forEachChild(node, inspectInterpreter);
}
inspectInterpreter(interpreterAst);
assert(itemRenderer && walkFactory);
const surface = "panel:draw";
const ancestry = [
  { id: 8, key: "drawing-layers", component: { type: "tree" }, bindings: [{ trigger: "activate" }], children: [9] },
  { id: 9, key: "graphics", component: { type: "treeSection" }, children: [10, 12] },
  { id: 10, key: "nested", component: { type: "treeItem" }, children: [11], style: {} },
  { id: 11, key: "duplicate", component: { type: "treeItem", granularity: "layer" }, style: {} },
  { id: 12, key: "elsewhere", component: { type: "treeItem" }, children: [13], style: {} },
  { id: 13, key: "duplicate", component: { type: "treeItem", granularity: "layer" }, style: {}, disabled: true },
];
const state = { surface, nodes: new Map(ancestry.map((record) => [record.id, record])) };
const collectTreeItems = (state, ids) => ids.map((id) => {
  const record = state.nodes.get(id);
  return { record, props: record.component };
});
const treeWindowPathOf = (parent, key) => parent === undefined ? key : parent + "␟" + key;
const cachePath = Object.keys(paths).find((path) => path.endsWith("♻️tree-row-reuse/🟦️.ts"));
const cache = cachePath ? await import(resolve(stage + "/tree/" + cachePath)) : {};
const stubs = {
  ...cache,
  NO_TREE_PRESENCE: {},
  treeWindowPathOf,
  uiNodeDomId: (surface, key, id) => [surface, key, id].join("/"),
  registerTreeWalkRow(walk, key, domId) { walk?.keysByDomId?.set(domId, key); },
  rowActivationBinding: () => undefined,
  collectTreeItems,
  collectTreeItemControls: () => [],
  hoverPreviewHandlers: () => ({}),
  leftoverItemSelectedV1: () => false,
  rowTreeActions: () => [],
};
const itemSource = itemRenderer.getText(interpreterAst).replace(/^export /u, "");
const renderItem = Function(...Object.keys(stubs), syntax(itemSource + "\nreturn treeItemToTreeData;", "rows.tsx"))(...Object.values(stubs));
const seenRoutes = [];
const treeInputs = {
  revision: 1, store: { getState: () => state }, record: ancestry[0], detached: false,
  context: { onTreeSelectionIntent: (location, path, extend) => { seenRoutes.push({ location, path, extend }); return extend; } },
  overlay: { byKey: new Map() }, windows: { bodyKey: "draw-layers" }, leftoverIds: undefined, rowAdmission: undefined,
  treeItemToTreeData: renderItem, ...stubs,
  reuseRef: { current: null }, previousWalkRef: { current: null },
  sameOpenStatesV1: (left, right) => Object.entries(left ?? {}).length === Object.entries(right ?? {}).length && Object.keys(left ?? {}).every((key) => left[key] === right[key]),
};
const walk = Function(...Object.keys(treeInputs), syntax("return (" + walkFactory + ")();", "walk.tsx"));
const runWalk = (changes = {}) => walk(...Object.values({ ...treeInputs, ...changes }));
const [{ items }] = runWalk().sections;
assert.equal(items[0].items[0].onSelectionIntent(false), false);
assert.equal(items[0].items[0].onSelectionIntent(true), true);
assert.equal(items[1].items[0].onSelectionIntent, undefined);
assert.deepEqual(seenRoutes, [false, true].map((extend) => ({
  location: { surface, bodyKey: "draw-layers", treeKey: "drawing-layers" },
  path: "graphics␟nested␟duplicate",
  extend,
})));
assert.equal(runWalk({ windows: null }).sections[0].items[0].items[0].onSelectionIntent, undefined);
assert.equal(runWalk({ context: {} }).sections[0].items[0].items[0].onSelectionIntent, undefined);
console.log("Passed staged interpreter gesture location, nested authored identity, disabled-row exclusion and capability fallbacks");
if (coordinator) {
  const before = runWalk();
  const again = runWalk({ revision: 2 });
  assert.equal(again, before, "identical mounted rows and scope retain the same walk");
  const original = again.sections[0].items[0].items[0];
  const noCapability = runWalk({ context: {} });
  assert.notEqual(noCapability.sections[0].items[0].items[0], original);
  assert.equal(noCapability.sections[0].items[0].items[0].onSelectionIntent, undefined);
  const reuse = treeInputs.reuseRef.current;
  const ledger = reuse.rows ?? reuse.previous;
  assert.equal(ledger.size, 5, "retains one walk of two branches and the section");
  state.nodes.set(9, { ...ancestry[1], children: [12] });
  runWalk({ context: {} });
  assert.equal((reuse.rows ?? reuse.previous).size, 3, "evicts unmounted rows");
  assert.equal(reuse.keysByDomId.size, 3, "evicts translation entries for unmounted rows");
  console.log("Passed exact coordinator row reuse, route replacement and eviction");
}
