/** 🖼️ Verifies thumbnail admission during real browser viewport transitions. */
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const library = resolve(process.argv[2]);
const sharedRow = resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx");
const fixture = JSON.parse(await readFile(join(library, "🧪️tests/🧫️fixtures/thumbnail-scroll-custody.json"), "utf8"));
const generated = join(import.meta.dir, "🗑️generated");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import("playwright");
const engines = [["Chromium", chromium, { channel: "chrome" }]];
if (existsSync(webkit.executablePath())) engines.push(["WebKit", webkit, {}]);
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "thumbnail-browser-"));
try {
  const entry = join(folder, "entry.tsx");
  await writeFile(entry, `
    import React from "react";
    import { createRoot } from "react-dom/client";
    import { DocumentLibraryV1 } from ${JSON.stringify(join(library, "🟦️.tsx"))};
    export function mount(fixture) {
      const row = { id: fixture.row, name: "Drawing", schema: "drawing", createdAt: 1, changedAt: 1, deleted: false };
      const listeners = new Set();
      const gate = [Promise.withResolvers(), Promise.withResolvers()];
      const picture = text => ({ bytes: new TextEncoder().encode(text), revision: 1 });
      let reads = 0;
      const library = {
        list: async options => options?.deleted ? [] : [row],
        subscribe: listener => { listeners.add(listener); return () => listeners.delete(listener); },
        thumbnail: () => { const index = reads++; return gate[index]?.promise ?? Promise.resolve(picture(fixture.settledImage)); },
      };
      const viewport = document.createElement("main");
      viewport.style.cssText = "position:fixed;inset:0;overflow:auto;overflow-anchor:none";
      const container = document.createElement("div");
      const spacer = document.createElement("div");
      spacer.style.height = "2500px";
      viewport.append(container, spacer);
      document.body.append(viewport);
      const root = createRoot(container);
      root.render(<DocumentLibraryV1 library={library} locale="en" activeId={null} heldElsewhere={async () => new Set()}
        protect={async () => false} open={async () => {}} create={async () => {}} openArchive={async () => {}} />);
      const image = () => container.querySelector("[data-semio-document-thumbnail] img");
      return {
        resizeView: visible => viewport.scrollTo(0, visible ? 0 : 1600),
        change: () => { for (const listener of listeners) listener({ id:row.id, revision:null }); },
        settle: index => gate[index].resolve(picture("<svg id='obsolete'/>")),
        read: () => ({ reads, subscriptions:listeners.size, source:image()?.getAttribute("src") ?? null }),
        close: () => { root.unmount(); viewport.remove(); },
      };
    }
  `);
  const built = await Bun.build({
    entrypoints: [entry], target: "browser", format: "esm",
    define: { "process.env.NODE_ENV": JSON.stringify("production") },
    plugins: [{ name: "shared-row", setup(build) {
      build.onResolve({ filter: /^@semio-tech\/ui-react$/u }, () => ({ path: sharedRow }));
    } }],
  });
  assert(built.success, built.logs.join("\n"));
  const text = await built.outputs[0].text();
  for (const [name, engine, options] of engines) {
    const browser = await engine.launch({ headless: true, ...options });
    try {
      const page = await browser.newPage({ viewport: { width: 900, height: 600 } });
      await page.goto("about:blank");
      await page.evaluate(async ({ text, fixture }) => {
        const url = URL.createObjectURL(new Blob([text], { type: "text/javascript" }));
        try { globalThis.test = (await import(url)).mount(fixture); }
        finally { URL.revokeObjectURL(url); }
      }, { text, fixture });
      const read = () => page.evaluate(() => globalThis.test.read());
      const waitForSubscriptions = subscriptions => page.waitForFunction(
        subscriptions => globalThis.test.read().subscriptions === subscriptions, subscriptions, { timeout: 5000 });
      await waitForSubscriptions(2);
      await page.evaluate(() => globalThis.test.change());
      assert.equal((await read()).reads, fixture.activeLimit, name);
      for (const visible of fixture.steps) {
        await page.evaluate(visible => globalThis.test.resizeView(visible), visible);
        await waitForSubscriptions(visible ? 2 : 1);
      }
      assert.equal((await read()).reads, fixture.expectedReadsWhileSettling, name);
      assert.equal((await read()).source, null, name);
      await page.evaluate(() => globalThis.test.settle(0));
      await page.waitForFunction(() => globalThis.test.read().source !== null, undefined, { timeout: 5000 });
      const accepted = await read();
      assert.equal(accepted.reads, fixture.expectedReadsAfterSettlement, name);
      const bytes = await page.evaluate(async source => (await fetch(source)).text(), accepted.source);
      assert.equal(bytes, fixture.settledImage, name);
      await page.evaluate(() => globalThis.test.settle(1));
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(resolve)));
      assert.equal((await read()).source, accepted.source, name);
      await page.evaluate(() => globalThis.test.resizeView(false));
      await page.waitForFunction(() => !globalThis.test.read().source, undefined, { timeout: 5000 });
      assert.equal(await page.evaluate(async source => fetch(source).then(() => true, () => false), accepted.source), false, name);
      await page.evaluate(() => globalThis.test.close());
      console.log(name, "verified", fixture.steps.length, "viewport transitions and stale thumbnail settlement");
    } finally { await browser.close(); }
  }
} finally { await rm(folder, { recursive: true, force: true }); }
