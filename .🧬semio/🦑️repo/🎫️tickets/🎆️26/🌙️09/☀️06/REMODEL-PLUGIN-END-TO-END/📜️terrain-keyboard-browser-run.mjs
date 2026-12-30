import { build, transform } from "esbuild";
import { readFile, mkdir } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url)), dir = join(ticket, "🗑️generated/p");
await mkdir(dir, { recursive: true });
const out = join(dir, "terrain-keyboard.js");
await build({ entryPoints: [join(ticket, "📜️terrain-keyboard-browser.tsx")], outfile: out, bundle: true, platform: "browser", format: "esm", jsx: "automatic", define: { "import.meta.vitest": "undefined" }, external: ["node:*"], plugins: [{ name: "production-test-boundary", setup(builder) { builder.onLoad({ filter: /\.[cm]?[jt]sx?$/ }, async args => { const source = await readFile(args.path, "utf8"); if (!source.includes("import.meta.vitest")) return; const tsx = args.path.endsWith(".tsx"), loader = tsx ? "tsx" : args.path.endsWith(".ts") ? "ts" : "js"; const result = await transform(source, { loader, define: { "import.meta.vitest": "undefined" }, minifySyntax: true, target: "esnext", jsx: "preserve" }); return { contents: result.code, loader: tsx ? "jsx" : "js" }; }); } }], logLevel: "warning" });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
const { chromium, webkit } = await import("@playwright/test");
for (const [name, engine] of [["chromium", chromium], ["webkit", webkit]]) {
  const browser = await engine.launch({ headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
    page.setDefaultTimeout(10000);
    try {
      await page.setContent('<!doctype html><main id="root"></main>');
      await page.addScriptTag({ path: out, type: "module" });
      const a = page.getByTestId("terrain-a"), b = page.getByTestId("terrain-b");
      await a.waitFor();
      const calls = () => page.evaluate(() => window.terrainFixture.calls());
      await a.focus();
      for (const key of ["n", "1", "2", "4", "5"]) await page.keyboard.press(key);
      assert.deepEqual(await calls(), ["a:north-up", "a:top", "a:north", "a:south", "a:west"]);
      await page.keyboard.press("3"); await page.keyboard.press("Shift+1");
      assert.equal((await calls()).length, 5);
      await b.focus(); await page.keyboard.press("1");
      assert.equal((await calls()).at(-1), "b:top");
      const slider = a.locator('[data-chart-readout]');
      await slider.focus(); const before = await slider.getAttribute("aria-valuenow");
      await page.keyboard.press("ArrowRight");
      assert.notEqual(await slider.getAttribute("aria-valuenow"), before);
      const count = (await calls()).length; await page.keyboard.press("n");
      assert.equal((await calls()).length, count);
      assert.equal(await a.getByRole("button", { name: "View from above" }).getAttribute("aria-keyshortcuts"), "1");
      assert.equal(await b.getByRole("button", { name: "Ansicht von oben" }).getAttribute("aria-keyshortcuts"), "1");
      assert.equal(await b.getByRole("button", { name: "Blick nach Osten" }).getAttribute("aria-keyshortcuts"), "3");
      console.log(JSON.stringify({ browser: name, exactOwner: true, chartOwnsKeys: true, boundKeyPreserved: true, modifiedIgnored: true, englishGerman: true }));
    } finally { await page.close(); }
  } finally { await browser.close(); }
}
