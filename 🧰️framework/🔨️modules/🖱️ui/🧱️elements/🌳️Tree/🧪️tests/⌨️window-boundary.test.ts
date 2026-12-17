import { afterEach, expect, test } from "vitest";
import fixture from "./🧫️fixtures/⌨️roving/window-boundaries.json";
import { handleTreeKeyDownV1 } from "../⌨️roving/🟦️.ts";
import { retainTreeWindowFocus } from "../🎯️focus/🟦️.ts";

afterEach(() => document.body.replaceChildren());

for (const vector of fixture) test(vector.name, () => {
  document.body.innerHTML = '<div role="tree"><div role="treeitem" tabindex="-1">Before</div><div data-tree-window-path="sizes"></div><div role="treeitem" tabindex="-1">After</div></div>';
  const root = document.querySelector('[role="tree"]')!;
  const window = root.querySelector('[data-tree-window-path]')!;
  window.setAttribute("data-tree-window-offset", String(vector.offset));
  window.setAttribute("data-tree-window-length", String(vector.length));
  window.setAttribute("data-tree-window-total", String(vector.total));
  if (vector.alone) {
    root.firstElementChild?.remove();
    root.lastElementChild?.remove();
  }
  const positions = Array.from({ length: vector.length }, (_, index) => vector.offset + index + 1);
  if (vector.direction === "up") {
    root.setAttribute("data-tree-direction", "up");
    positions.reverse();
  }
  for (const index of positions) {
    const row = document.createElement("div");
    row.setAttribute("role", "treeitem");
    row.setAttribute("aria-level", "1");
    row.setAttribute("tabindex", "0");
    row.setAttribute("data-tree-window-row", String(index - 1));
    row.setAttribute("aria-posinset", String(index));
    row.setAttribute("aria-setsize", String(vector.total));
    row.textContent = "Row " + index;
    window.append(row);
    if (vector.child && index === vector.current) {
      row.setAttribute("aria-expanded", "true");
      const child = document.createElement("div");
      child.setAttribute("role", "treeitem");
      child.setAttribute("aria-level", "2");
      child.setAttribute("tabindex", "-1");
      child.textContent = "Child";
      window.append(child);
    }
  }
  const targets: number[] = [];
  const current = root.querySelector('[aria-posinset="' + vector.current + '"]') as HTMLElement;
  current.focus();
  root.addEventListener("keydown", event => handleTreeKeyDownV1(root, event as KeyboardEvent, (owner, position) => {
    if (owner !== window) throw Error(vector.name + ": wrong window");
    targets.push(position);
    return true;
  }));
  current.dispatchEvent(new KeyboardEvent("keydown", { key: vector.key, bubbles: true }));
  if (vector.expected !== undefined && (targets.length !== 1 || targets[0] !== vector.expected || document.activeElement !== current)) throw Error(vector.name + ": did not request the exact pending row");
  if (vector.focus !== undefined && (targets.length !== 0 || document.activeElement?.textContent !== vector.focus)) throw Error(vector.name + ": wrong immediate focus");

});

for (const cancelled of [false, true]) test(
  cancelled ? "an outside pointer cancels the pending focus" : "the addressed remounted sibling receives focus",
  async () => {
    document.body.innerHTML = '<button id="outside">Outside</button><div role="tree"><div data-tree-window-path="sizes"><div role="treeitem" tabindex="0" data-tree-window-row="2" aria-posinset="3" aria-setsize="6">Row 3</div><div data-tree-window-spacer="trailing"></div></div><div data-tree-window-path="other"><div role="treeitem" tabindex="-1" data-tree-window-row="3" aria-posinset="4" aria-setsize="6">Sibling window row 4</div></div></div>';
    const root = document.querySelector<HTMLElement>('[role="tree"]')!;
    const window = root.querySelector<HTMLElement>('[data-tree-window-path="sizes"]')!;
    const current = window.querySelector<HTMLElement>('[role="treeitem"]')!;
    const spacer = window.querySelector<HTMLElement>('[data-tree-window-spacer]')!;
    const outside = document.querySelector<HTMLElement>("#outside")!;
    let scroll: ScrollIntoViewOptions | undefined;
    spacer.scrollIntoView = (options?: boolean | ScrollIntoViewOptions) => { if (typeof options === "object") scroll = options; };
    const handler = retainTreeWindowFocus(root);
    try {
      root.addEventListener("keydown", event => handleTreeKeyDownV1(root, event, handler.seek));
      current.focus();
      current.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }));
      expect(scroll?.block).toBe("start");
      expect(document.activeElement).toBe(current);
      if (cancelled) {
        outside.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
        outside.focus();
      }
      const remounted = current.cloneNode(true) as HTMLElement;
      remounted.setAttribute("aria-posinset", "4");
      remounted.setAttribute("data-tree-window-row", "3");
      remounted.textContent = "Row 4";
      current.replaceWith(remounted);
      await new Promise(resolve => queueMicrotask(() => resolve(undefined)));
      expect(document.activeElement).toBe(cancelled ? outside : remounted);
    } finally {
      handler.dispose();
    }
  },
);

test("an enclosing tree cannot handle a nested tree's keyboard request", () => {
  document.body.innerHTML = '<div id="outer" role="tree"><div role="treeitem" tabindex="0">Outside row</div><div role="tree"><div data-tree-window-path="sizes"><div role="treeitem" tabindex="0" data-tree-window-row="2" aria-posinset="3" aria-setsize="6">Nested row 3</div></div></div></div>';
  const outer = document.querySelector<HTMLElement>("#outer")!;
  const inner = outer.querySelector<HTMLElement>('[aria-posinset="3"]')!;
  const seek = () => { throw Error("The enclosing tree received a foreign request"); };
  inner.focus();
  outer.addEventListener("keydown", event => handleTreeKeyDownV1(outer, event, seek));
  inner.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }));
  expect(document.activeElement).toBe(inner);
});
