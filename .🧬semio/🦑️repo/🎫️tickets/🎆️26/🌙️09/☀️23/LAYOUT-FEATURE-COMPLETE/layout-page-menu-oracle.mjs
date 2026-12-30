/** 🗂️ Checks the page menu's authoring address against the shell's real input routing. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import lodash from "lodash";
import { JSDOM } from "jsdom";
import ts from "typescript";

const root = process.cwd();
const owner = join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const renderer = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const read = file => readFile(file, "utf8");
const [law, menu, scope, tree, { inputActionWindowV1 }] = await Promise.all([
  read(join(owner, "🧪️tests/🔬️unit/layout-menu-window.json")).then(JSON.parse),
  read(join(owner, "📋️ui-values-and-context-menus/🦀️.rs")),
  read(join(owner, "🧵️retained-command-factories/🦀️.rs")),
  read(join(renderer, "🗣️Interpreter/🖱️tree-menu/🟦️.tsx")),
  import(join(renderer, "🏛️ShellHost/🎯️input-ledger/🟦️.ts")),
]);
assert.ok(scope.split("\n").find(line => line.includes("const AUTHORING_VERBS")).includes('"arrangePage"'));
const parsedTree = ts.createSourceFile("tree-menu.tsx", tree, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const hook = parsedTree.statements.find(node => ts.isFunctionDeclaration(node) && node.name.text === "useTreeRowContextMenu");
const keyHandler = hook.body.statements.filter(ts.isVariableStatement)
  .flatMap(node => [...node.declarationList.declarations]).find(node => node.name.getText(parsedTree) === "onKeyDown");
const { outputText } = ts.transpileModule(`const handle = ${keyHandler.initializer.getText(parsedTree)};`, {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
});
const { window } = new JSDOM('<div role="tree"><div role="treeitem" id="clicked-page" tabindex="0"><span>Page 2</span></div></div>');
const treeNode = window.document.querySelector('[role="tree"]');
const rowNode = treeNode.firstElementChild;
const arrivals = [];
treeNode.addEventListener("contextmenu", event => arrivals.push(event.target.closest('[role="treeitem"]').id));
treeNode.addEventListener("keydown", Function("window", `${outputText}\nreturn handle;`)(window));
rowNode.focus();
assert.equal(window.document.activeElement, rowNode);
rowNode.firstElementChild.dispatchEvent(new window.MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2 }));
rowNode.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "F10", shiftKey: true }));
rowNode.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "ContextMenu" }));
assert.deepEqual(arrivals, ["clicked-page", "clicked-page", "clicked-page"]);
window.close();
const route = menu.match(/"arrangePage", Some\(semio_framework::dsl_value!\(\{ ([^}]+) \}\)\)/u)?.[1];
assert.ok(route?.includes('"pageId": page_id'), "the operation addresses the row rather than the visible page");
const explicitAuthoring = route.includes('"windowId": authoring_window');

for (const row of law.pageRoutes) {
  const windows = [
    ...(row.omitPreview ? [] : [{ id: "preview-second", blueprint: false }]),
    ...(row.omitBlueprint ? [] : [{ id: "blueprint-first", blueprint: true }]),
    ...(row.alternateBlueprint ? [{ id: "blueprint-other", blueprint: true }] : []),
  ];
  const ordered = lodash.sortBy(windows, ({ id, blueprint }) =>
    id === row.focused ? 0 : id === row.addressed ? 1 : blueprint ? 2 : 3);
  const authoring = ordered.find(({ blueprint }) => blueprint)?.id ?? null;
  assert.equal(ordered[0]?.id ?? null, row.expected, JSON.stringify(row));
  assert.equal(authoring, row.expectedAuthoring, JSON.stringify(row));
  const visible = explicitAuthoring ? authoring !== null : ordered.length > 0;
  assert.equal(visible, authoring !== null, JSON.stringify(row));
  if (!visible) continue;
  for (const operation of law.pageOperations) {
    const args = { operation, pageId: "clicked-page", ...(explicitAuthoring ? { windowId: authoring } : {}) };
    const addressed = inputActionWindowV1({ action: "arrangePage", args }, ordered[0]?.id ?? null);
    assert.equal(addressed, authoring, JSON.stringify({ row, operation, addressed }));
  }
}
assert.ok(menu.includes('layout_target_window(view_state, |kind| kind == LAYOUT_PLAY_WINDOW_BLUEPRINT)'));
console.log("Seven page-menu routes checked with Lodash priority and real shell dispatch. Mouse, Shift+F10 and Menu reach the same row.");
