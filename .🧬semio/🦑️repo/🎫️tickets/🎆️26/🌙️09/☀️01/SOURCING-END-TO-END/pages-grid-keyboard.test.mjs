import assert from "node:assert/strict";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { JSDOM } from "jsdom";
import uniqBy from "lodash/uniqBy.js";
import grid from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/⌨️grid-selection.json" with { type: "json" };
import { exerciseGridKeyboard } from "./pages-grid-keyboard.mjs";

const targets = uniqBy(grid.instances, "interactionId");

function mountedGrid(initial, publishGuest = true) {
  const dom = new JSDOM('<div tabindex="0" data-surface-id="window:sourcing-grid" data-drawing-surface><span data-slot="world-grid-focus" role="status" aria-live="polite"></span></div>');
  const { document } = dom.window;
  const root = document.querySelector("[data-drawing-surface]");
  const status = root.querySelector("[role=status]");
  const keys = [];
  let index = 0;
  root.dataset.instancesJson = JSON.stringify(grid.instances);
  root.dataset.guestSelectionJson = JSON.stringify({ selectedIds: [initial] });
  const locator = {
    filter: () => locator,
    async waitFor() {},
    async evaluate(reader) { return reader(root); },
    async focus() { root.focus(); },
    async press(key) {
      keys.push(key);
      if (key === "Home" || key === "End") {
        index = key === "Home" ? 0 : targets.length - 1;
        status.textContent = `${targets[index].label} (${index + 1}/${targets.length})`;
      } else {
        const selection = JSON.stringify({ selectedIds: [targets[index].interactionId] });
        root.dataset.selectionJson = selection;
        if (publishGuest) root.dataset.guestSelectionJson = selection;
      }
    },
  };
  const page = {
    locator(selector) { assert.equal(document.querySelector(selector), root); return locator; },
    async waitForFunction(check, input) {
      assert.equal(runInNewContext(`(${check})(input)`, { document, input }), true, "Browser observation did not settle");
    },
  };
  return { page, keys, close: () => dom.window.close() };
}

for (const initial of [targets[0], targets.at(-1)]) {
  test(`grid browser verification changes both confirmed endpoints from ${initial.label}`, async () => {
    const mounted = mountedGrid(initial.interactionId);
    try {
      const evidence = await exerciseGridKeyboard(mounted.page);
      assert.deepEqual(evidence, { targetCount: targets.length, first: targets[0].interactionId, last: targets.at(-1).interactionId });
      assert.deepEqual(mounted.keys, initial === targets[0] ? ["End", "Space", "Home", "Enter"] : ["Home", "Enter", "End", "Space"]);
    } finally { mounted.close(); }
  });
}

test("grid browser verification refuses an optimistic selection without guest settlement", async () => {
  const mounted = mountedGrid(targets[0].interactionId, false);
  try {
    await assert.rejects(exerciseGridKeyboard(mounted.page), /observation did not settle/u);
    assert.deepEqual(mounted.keys, ["End", "Space"]);
  } finally { mounted.close(); }
});
