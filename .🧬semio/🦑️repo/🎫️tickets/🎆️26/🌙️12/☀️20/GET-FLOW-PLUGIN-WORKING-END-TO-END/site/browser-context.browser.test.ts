import assert from "node:assert/strict";
import { test } from "bun:test";
import { join } from "node:path";
import { flowBrowserContextOptions } from "./browser-context.ts";
import fixture from "./browser-context.json" with { type: "json" };

process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(process.cwd(), ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import(join(process.cwd(), "node_modules/playwright/index.mjs"));

for (const { engine, language, clipboard, expectedLocale } of fixture) {
  test(`${engine} opens a localized Flow acceptance profile`, async () => {
    assert.ok(language === "de" || language === "en");
    const options = flowBrowserContextOptions(language, clipboard);
    assert.deepEqual(options.permissions, clipboard ? ["clipboard-read", "clipboard-write"] : undefined);
    const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
    try {
      const context = await browser.newContext(options);
      try {
        const page = await context.newPage();
        await page.goto("data:text/html,<main>Probe</main>");
        assert.equal(await page.evaluate(() => navigator.language), expectedLocale);
      } finally { await context.close(); }
    } finally { await browser.close(); }
  }, 20_000);
}
