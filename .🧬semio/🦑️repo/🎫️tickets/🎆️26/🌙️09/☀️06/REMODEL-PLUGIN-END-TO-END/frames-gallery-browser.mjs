import assert from "node:assert/strict";
import { existsSync, rmSync } from "node:fs";
import { join } from "node:path";
import { createServer } from "vite";
import { chromium, firefox, webkit } from "playwright";

const root = process.cwd();
const pagePath = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/frames-gallery-browser.html";
const cacheDir = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated", `frames-gallery-vite-${process.pid}`);
const server = await createServer({ root, cacheDir, configFile: false, logLevel: "error", optimizeDeps: { noDiscovery: true, include: ["react", "react-dom/client", "react/jsx-dev-runtime"] }, server: { host: "127.0.0.1", port: 0 } });
let ran = 0;
try {
  await server.listen();
  const url = `http://127.0.0.1:${server.httpServer.address().port}/${encodeURI(pagePath)}`;
  for (const [name, engine, options] of [["chromium", chromium, { channel: "chrome" }], ["firefox", firefox, {}], ["webkit", webkit, {}]]) {
    if (name !== "chromium" && !existsSync(engine.executablePath())) { console.log(`${name}: unavailable (Playwright browser not installed)`); continue; }
    const browser = await engine.launch({ headless: true, ...options });
    try {
      const context = await browser.newContext({ viewport: { width: 640, height: 240 }, hasTouch: true });
      const page = await context.newPage();
      page.on("pageerror", error => console.error(`${name} page error: ${error.message}`));
      page.on("console", message => { if (message.type() === "error") console.error(`${name} console: ${message.text()}`); });
      const response = await page.goto(url);
      assert.equal(response?.status(), 200);
      const quick = page.getByRole("button", { name: "Exclude Photo 1", exact: true });
      const first = page.getByRole("button", { name: "Photo 1", exact: true });
      const second = page.getByRole("button", { name: "Photo 2", exact: true });
      await first.focus({ timeout: 5000 });
      await page.keyboard.press("ArrowRight");
      assert(await second.evaluate(element => element === document.activeElement));
      await first.focus();
      await page.keyboard.press("Tab");
      assert(await quick.evaluate(element => element === document.activeElement));
      await page.locator("section").evaluate(element => { element.scrollTop = 60; });
      const scroll = await page.locator("section").evaluate(element => element.scrollTop);
      assert(scroll > 0);
      await page.keyboard.press("Enter");
      const include = page.getByRole("button", { name: "Include Photo 1", exact: true });
      await include.waitFor();
      assert(await include.evaluate(element => element === document.activeElement));
      assert.equal(await page.locator("section").evaluate(element => element.scrollTop), scroll);
      await page.keyboard.press("Space");
      await quick.waitFor();
      await quick.tap();
      await include.waitFor();
      const actions = await page.evaluate(() => window.galleryActions);
      assert.equal(actions.length, 3);
      for (const action of actions) assert.deepEqual(action, { action: "togglePhoto", args: { streamId: "stream", assetId: "asset-0" } });
      await context.close();
      console.log(`${name}: mounted keyboard, touch, focus and scroll passed`);
      ran++;
    } finally { await browser.close(); }
  }
  assert(ran > 0, "no browser was available");
} finally { await server.close(); rmSync(cacheDir, { recursive: true, force: true }); }
