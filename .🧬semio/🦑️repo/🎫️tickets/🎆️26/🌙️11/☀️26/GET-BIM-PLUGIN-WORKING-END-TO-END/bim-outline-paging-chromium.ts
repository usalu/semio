import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { browserLaunchOptionsV1, launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const folder = import.meta.dir, workspace = process.cwd();
const generated = join(folder, "🗑️generated");
const source = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🌳️outline/🟦️.tsx");
const expected = "d48e6933bab8c87ceb064f292f8afae208a5bb671c5a09615454e185e1593cc0";
const bytes = await Bun.file(source).bytes();
assert.equal(Bun.SHA256.hash(bytes, "hex"), expected);
const entry = join(generated, "outline-paging-browser-entry.tsx");
const port = join(generated, "outline-paging-browser-ports.ts");
const rows = resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx");
await Bun.write(port, `export { SharedBorderRow } from ${JSON.stringify(rows)};
export const windowChromeScrollClearanceVar = "--clearance";
export const useTranslation = () => ({ i18n: { language: document.documentElement.lang } });
export const canvas2dLayerRecords = () => [];
`);
await Bun.write(entry, `import React from "react";
import { createRoot } from "react-dom/client";
import { SelectionOutlineV1 } from ${JSON.stringify(source)};
const root = createRoot(document.querySelector("main"));
const locale = document.documentElement.lang;
const label = locale === "de" ? "Bauteile" : "Elements";
const outline = { label, hint: "", domainId: "elements", granularity: "element", total: 3, offset: 0, before: null, after: "d", summary: label, page: { anchor: "a", action: "page", step: 2, earlier: "Earlier", later: "Later" }, rows: [{ id: "a", label: "Atrium", selected: true }, { id: "b", label: "Balcony", selected: false }] };
const state = globalThis.probe = { calls: [], next: null };
const onAction = (action, args) => {
  state.calls.push({ action, args });
  if (action !== "page") return;
  return new Promise(resolve => {
    state.next = () => {
      render({ ...outline, offset: 2, before: "b", after: null, rows: [{ id: "d", label: "Door", selected: false }] });
      resolve();
    };
  });
};
const render = (page) => root.render(<SelectionOutlineV1 outline={page} onAction={onAction} onLeave={() => {}} />);
render(outline);
`);
const rendered = await Bun.build({
  entrypoints: [entry],
  target: "browser",
  format: "esm",
  plugins: [{ name: "outline harness ports", setup(build) {
    build.onResolve({ filter: /^@semio-tech\/(ui-react|framework)$/ }, ({ importer }) => importer === source ? { path: port } : undefined);
  } }],
});
assert.ok(rendered.success && rendered.outputs.length === 1);
const bundle = await rendered.outputs[0]!.text();
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  routes: {
    "/en": () => new Response('<!doctype html><html lang="en"><main></main><script type="module" src="/test.js"></script>', { headers: { "content-type": "text/html" } }),
    "/de": () => new Response('<!doctype html><html lang="de"><main></main><script type="module" src="/test.js"></script>', { headers: { "content-type": "text/html" } }),
    "/test.js": () => new Response(bundle, { headers: { "content-type": "text/javascript" } }),
  },
});
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(workspace);
try {
  const browser = await launchBrowserV1({ ...browserLaunchOptionsV1(), timeout: 15000 });
  try {
    const context = await browser.newContext();
    const page = await context.newPage();
    page.setDefaultTimeout(5000);
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    for (const [locale, label] of [["en", "Elements"], ["de", "Bauteile"]] as const) {
      await page.goto(new URL(locale, server.url).href);
      await page.getByRole("button", { name: label }).press("Enter");
      const list = page.getByRole("listbox", { name: label });
      await list.press("b");
      assert.equal(await list.locator("[data-active=true]").getAttribute("data-outline-target"), "b");
      await list.press("PageDown");
      assert.equal(await list.getAttribute("aria-busy"), "true");
      assert.equal(await list.locator("[data-active=true]").getAttribute("data-outline-target"), "b");
      await list.press("PageDown");
      await list.press("Space");
      assert.deepEqual(await page.evaluate(() => (globalThis as any).probe.calls.map(({ action }) => action)), ["page"]);
      await page.evaluate(() => (globalThis as any).probe.next());
      await list.locator("[data-active=true][data-outline-target=d]").waitFor({ state: "attached" });
      assert.equal(await list.getAttribute("aria-busy"), null);
      assert.equal(await list.evaluate((element) => element === document.activeElement), true);
      await list.press("Space");
      const calls = await page.evaluate(() => (globalThis as any).probe.calls);
      assert.equal(calls.length, 2);
      assert.equal(calls[1].action, "interactionSelect");
      assert.deepEqual(JSON.parse(calls[1].args.targets), [{ granularity: "element", id: "d" }]);
    }
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine: browser.version(), locales: ["en", "de"], sourceSha256: expected }));
    await context.close();
  } finally { await browser.close(); }
} finally { await server.stop(true); }
