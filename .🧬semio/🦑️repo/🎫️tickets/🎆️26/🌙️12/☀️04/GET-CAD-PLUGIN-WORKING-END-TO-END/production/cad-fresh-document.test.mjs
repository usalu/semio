/** 🧪️ Runs the acceptance helper against mounted document indicators without navigating. */
import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import * as checks from "./checks-lib.mjs";
import cases from "./cad-fresh-document-cases.json" with { type: "json" };

for (const { case: name, activeBefore, activeAfter, objectsAfter, accepted } of cases) {
  const { window } = new JSDOM(`<div data-semio-browser-documents>
    <button data-semio-browser-document-action="list"></button>
    <button data-semio-browser-document-action="new"></button>
    </div><div id="cad-play-shape"><div class="semio-world-3d-host" data-instances-json='[{"id":"prior-object"}]'></div></div>`, { runScripts: "outside-only" });
  const { document } = window;
  const world = document.querySelector(".semio-world-3d-host");
  let documentId = activeBefore;
  let opens = 0;
  let starts = 0;
  const list = document.querySelector('[data-semio-browser-document-action="list"]');
  list.onclick = () => {
    opens++;
    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    dialog.setAttribute("data-semio-documents", "");
    const row = document.createElement("button");
    row.setAttribute("data-document-open", documentId);
    row.setAttribute("aria-current", "true");
    const close = document.createElement("button");
    close.textContent = "Close";
    close.onclick = () => dialog.remove();
    dialog.append(row, close);
    document.body.append(dialog);
  };
  document.querySelector('[data-semio-browser-document-action="new"]').onclick = () => {
    starts++;
    documentId = activeAfter;
    world.dataset.instancesJson = JSON.stringify(objectsAfter.map(id => ({ id })));
  };
  const select = (selector, root = () => document) => {
    const find = () => root()?.querySelector(selector.replaceAll(":visible", "")) ?? null;
    return {
      first: () => select(selector, root), locator: next => select(next, find),
      getByRole: (role, { name }) => {
        assert.deepEqual([role, name], ["button", "Close"]);
        return select("button:last-child", find);
      },
      isVisible: async () => Boolean(find()),
      getAttribute: async name => find()?.getAttribute(name) ?? null,
      click: async () => { assert.ok(find(), selector); find().click(); },
      waitFor: async ({ state } = {}) => assert.equal(Boolean(find()), state !== "hidden", selector),
    };
  };
  const page = {
    locator: select,
    evaluate: async (fn, input) => window.Function("input", `return (${fn})(input)`)(input),
    waitForFunction: async (fn, input) => {
      const value = await page.evaluate(fn, input);
      if (!value) throw Error("The new CAD scene did not become ready");
      return { jsonValue: async () => value, dispose: async () => {} };
    },
    waitForEvent: () => assert.fail("Document creation must work without navigation"),
  };
  await assert[accepted ? "doesNotReject" : "rejects"](() => checks.createFreshCadDocument(page, { requireEmpty: true }));
  assert.equal(starts, 1, name);
  assert.equal(opens, 2, name);
  window.close();
  console.log(name, accepted ? "accepted" : "rejected");
}
