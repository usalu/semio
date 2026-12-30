/** 🪟️ Exercises the production virtual-tree keyboard/focus path in jsdom; browser geometry remains a separate law. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const require = createRequire(resolve(root, "🧰️framework/🔨️modules/🖱️ui/package.json"));
const { JSDOM } = require("jsdom") as typeof import("jsdom");
const ui = resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree");
for (const [file, hash] of [["⌨️roving/🟦️.ts", "b135a109d58695c6032402ea908fb35c218f382daebbdc5d7eb3f120fd1949c7"], ["🎯️focus/🟦️.ts", "62218cdd9c14c0285c11adc80bf8b42dd86392bd37be0a0ff9bb28cb0bfc6c76"]] as const) assert.equal(new Bun.CryptoHasher("sha256").update(await Bun.file(resolve(ui, file)).arrayBuffer()).digest("hex"), hash);
const { handleTreeKeyDownV1 } = await import(resolve(ui, "⌨️roving/🟦️.ts"));
const { retainTreeWindowFocus } = await import(resolve(ui, "🎯️focus/🟦️.ts"));
for (const vector of [
  { key: "End", target: 1000, edge: "trailing", block: "end" },
  { key: "Home", target: 1, edge: "leading", block: "start" },
  { key: "ArrowDown", target: 501, edge: "trailing", block: "start" },
  { key: "ArrowUp", target: 499, edge: "leading", block: "end" },
] as const) {
  const dom = new JSDOM('<div role="tree"><div data-tree-window-path="sizes" data-tree-window-offset="499" data-tree-window-length="1" data-tree-window-total="1000"><div data-tree-window-spacer="leading"></div><div role="treeitem" tabindex="0" data-tree-window-row="499" aria-posinset="500" aria-setsize="1000">Row 500</div><div data-tree-window-spacer="trailing"></div></div></div>');
  const w = dom.window;
  Object.assign(globalThis, { document: w.document, HTMLElement: w.HTMLElement, Element: w.Element, MutationObserver: w.MutationObserver, MouseEvent: w.MouseEvent });
  const tree = w.document.querySelector<HTMLElement>('[role="tree"]')!;
  const owner = tree.querySelector<HTMLElement>('[data-tree-window-path="sizes"]')!;
  const current = owner.querySelector<HTMLElement>('[role="treeitem"]')!;
  const spacer = owner.querySelector<HTMLElement>('[data-tree-window-spacer="' + vector.edge + '"]')!;
  let alignment: ScrollLogicalPosition | undefined;
  spacer.scrollIntoView = (options?: boolean | ScrollIntoViewOptions) => { if (typeof options === "object") alignment = options.block; };
  const handler = retainTreeWindowFocus(tree);
  try {
    tree.addEventListener("keydown", event => handleTreeKeyDownV1(tree, event, handler.seek));
    current.focus();
    current.dispatchEvent(new w.KeyboardEvent("keydown", { key: vector.key, bubbles: true }));
    assert.equal(alignment, vector.block, vector.key);
    const target = current.cloneNode(true) as HTMLElement;
    target.setAttribute("aria-posinset", String(vector.target));
    target.setAttribute("data-tree-window-row", String(vector.target - 1));
    current.replaceWith(target);
    await new Promise(resolve => queueMicrotask(() => resolve(undefined)));
    assert.equal(w.document.activeElement, target, vector.key);
  } finally { handler.dispose(); w.close(); }
}
console.log("4 virtual-tree seek and focus cases passed in jsdom");
