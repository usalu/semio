import assert from "node:assert/strict";
import { test } from "node:test";
import { primeEditorCommands, verifyViewerCommands } from "./viewer-command-acceptance.mjs";

function stub({ app = "s.gis.gismap@1/*#viewer", categories = ["document"], panel = true, content = true, settled = true, ids = [] } = {}) {
  const tab = id => ({
    first() { return this; },
    async waitFor() { assert(panel, "missing visible panel"); },
    async getAttribute(name) { return name === "data-tab-id" ? id : "true"; },
    async click() {},
  });
  const page = {
    locator(selector) {
      if (selector === '[data-tab-id="framework.category.command"]:visible') return tab("framework.category.command");
      if (selector === '[data-tab-id^="command.category."]:visible') return {
        async count() { return categories.length; },
        first() { return tab("command.category." + categories[0]); },
        nth(i) { return tab("command.category." + categories[i]); },
      };
      if (selector.startsWith('[data-tab-id="command.category.')) return tab(selector.match(/data-tab-id="([^"]+)/)[1]);
      if (selector.startsWith('[data-slot="panel"]')) return {
        async count() { return panel ? 1 : 0; },
        async waitFor() { assert(panel, "missing panel"); },
        locator(inner) {
          if (inner === "[id]") return { async evaluateAll() { return ids; } };
          return { first() { return this; }, async waitFor() { assert(panel && settled, "missing panel body"); } };
        },
      };
      throw Error(selector);
    },
  };
  const shell = { locator(selector) { if (selector.includes('data-role=')) return { first() { return this; }, async waitFor() { assert.equal(app, "s.gis.gismap@1/*#viewer"); }, async getAttribute() { return app; } }; return page.locator(selector); } };
  return { page, shell };
}
const options = { appId: "s.gis.gismap@1/*#viewer", editorId: "s.gis.gismap@1/*#editor", mutations: ["addFeature"] };
test("accepts a settled Viewer panel and its legitimate camera command", async () => {
  await verifyViewerCommands({ ...stub({ ids: ["command.app.gis.s.gis.gismap@1/*#viewer.setCamera"] }), ...options });
});
test("rejects leaked editor rows and expanded forms", async () => {
  for (const id of ["command.app.gis.s.gis.gismap@1/*#editor.addFeature", "command-app.gis.s.gis.gismap@1/*#editor.addFeature-execute"])
    await assert.rejects(verifyViewerCommands({ ...stub({ ids: [id] }), ...options }), /Editor command/);
});
test("rejects a Viewer mutation", async () => {
  await assert.rejects(verifyViewerCommands({ ...stub({ ids: ["command.app.gis.s.gis.gismap@1/*#viewer.addFeature"] }), ...options }), /Viewer mutation/);
});
test("rejects missing panel, missing categories and wrong focus", async () => {
  for (const input of [{ panel: false }, { categories: [] }, { settled: false }, { app: "other" }])
    await assert.rejects(verifyViewerCommands({ ...stub(input), ...options }));
});
test("requires the editor sentinel before changing roles", async () => {
  const calls = [];
  const tab = { first() { return this; }, async waitFor() {}, async count() { return 1; }, async getAttribute() { return "true"; }, async click() {} };
  const page = { locator(selector) {
    if (selector.startsWith('[data-tab-id=')) return tab;
    return { async count() { return 1; }, async waitFor() {}, locator(id) { return { first() { return this; }, async waitFor() { calls.push(id); } }; } };
  } };
  const shell = { locator(selector) { if (selector.includes('data-role=')) return { async waitFor() {} }; return page.locator(selector); } };
  await primeEditorCommands({ page, shell, editorId: "s.gis.gismap@1/*#editor", command: "addFeature" });
  assert.deepEqual(calls, ['[id="command.app.gis.s.gis.gismap@1/*#editor.addFeature"], [id="command-app.gis.s.gis.gismap@1/*#editor.addFeature-execute"]']);
});

test("accepts a settled empty Viewer category", async () => {
  await verifyViewerCommands({ ...stub({ content: false }), ...options });
});
