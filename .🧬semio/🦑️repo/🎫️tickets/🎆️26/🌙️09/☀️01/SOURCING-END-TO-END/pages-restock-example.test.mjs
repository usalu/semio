import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const cases = JSON.parse(await readFile(new URL("./pages-restock-example.json", import.meta.url), "utf8"));

test("the bilingual example contract is valid and complete", () => {
  const validate = new Ajv().compile({ type: "array", minItems: 2, maxItems: 2, items: { type: "object", additionalProperties: false, required: ["locale", "none", "example", "restock"], properties: { locale: { enum: ["en-US", "de-DE"] }, none: { type: "string", minLength: 1 }, example: { const: "Demo" }, restock: { type: "string", minLength: 1 } } } });
  assert.equal(validate(cases), true, JSON.stringify(validate.errors));
  assert.deepEqual(cases.map(item => item.locale), ["en-US", "de-DE"]);
  assert.deepEqual(cases.map(item => item.none), ["No example", "Kein Beispiel"]);
});

test("restock observes a newly mounted Pool operation and ignores other progress", async () => {
  const { JSDOM } = require("jsdom");
  const { observeRestockPool } = await import("./pages-restock-example.mjs");
  const fixture = JSON.parse(await readFile(new URL("./pages-restock-progress.json", import.meta.url), "utf8"));
  for (const row of fixture) {
    const dom = new JSDOM('<div id="pool"></div><div id="elsewhere"></div>');
    try {
      const { document } = dom.window;
      const pool = document.getElementById("pool"), elsewhere = document.getElementById("elsewhere");
      const label = cases.find(entry => entry.locale === row.locale).restock;
      const mount = (parent, key, hidden = false) => {
        const node = document.createElement("div");
        node.setAttribute("data-ui-node-key", key);
        node.setAttribute("aria-label", key === row.foreign ? "Another Pool operation" : label);
        node.getClientRects = () => hidden || key === row.hidden ? [] : [{ width: 10, height: 10 }];
        parent.append(node);
      };
      for (const key of row.before) mount(pool, key, key === row.hiddenPrevious);
      const sample = observeRestockPool(pool, label);
      for (const key of row.outside) mount(elsewhere, key);
      for (const key of row.after) mount(pool, key);
      await new Promise(resolve => dom.window.queueMicrotask(resolve));
      assert.equal(dom.window.semioRestockObservation.operationKey, row.expected, row.name);
      assert.equal(sample, undefined);
      dom.window.semioRestockObservation.stop();
    } finally { dom.window.close(); }
  }
});
