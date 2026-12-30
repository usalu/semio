import { build, transform } from "esbuild";
import { readFile, mkdir } from "node:fs/promises";
import { createServer } from "node:http";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { PNG } from "pngjs";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url)), dir = join(ticket, "🗑️generated/p");
await mkdir(dir, { recursive: true });
const out = join(dir, "saved-still.js");
await build({ entryPoints: [join(ticket, "📜️saved-still-browser.ts")], outfile: out, bundle: true, platform: "browser", format: "esm", jsx: "automatic", define: { "import.meta.vitest": "undefined" }, external: ["node:*"], plugins: [{ name: "production-test-boundary", setup(builder) { builder.onLoad({ filter: /\.[cm]?[jt]sx?$/ }, async args => { const source = await readFile(args.path, "utf8"); if (!source.includes("import.meta.vitest")) return; const tsx = args.path.endsWith(".tsx"), loader = tsx ? "tsx" : args.path.endsWith(".ts") ? "ts" : "js"; const result = await transform(source, { loader, define: { "import.meta.vitest": "undefined" }, minifySyntax: true, target: "esnext", jsx: "preserve" }); return { contents: result.code, loader: tsx ? "jsx" : "js" }; }); } }], logLevel: "warning" });
const script = await readFile(out), server = createServer((request, response) => { if (request.url === "/fixture.js") { response.writeHead(200, { "content-type": "text/javascript" }); response.end(script); } else { response.writeHead(200, { "content-type": "text/html" }); response.end('<!doctype html><meta name="viewport" content="width=device-width, initial-scale=1"><main></main><script type="module" src="/fixture.js"></script>'); } });
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
const { chromium, webkit } = await import("@playwright/test"), origin = `http://127.0.0.1:${server.address().port}`;
try {
  for (const [name, engine] of [["chromium", chromium], ["webkit", webkit]]) {
    const browser = await engine.launch({ headless: true });
    try {
      for (const [locale, action, label] of [["en", "cancel", "Cancel"], ["de", "finish", "Abbrechen"], ["en", "advance", "Cancel"]]) {
        const context = await browser.newContext({ viewport: { width: 320, height: 480 }, hasTouch: true, isMobile: true });
        try {
          const page = await context.newPage(); page.setDefaultTimeout(10000); await page.clock.install(); await page.goto(origin);
          await page.waitForFunction(() => window.setupStillFixture); await page.evaluate(locale => window.setupStillFixture(locale), locale);
          await page.clock.fastForward(4100);
          const cover = page.locator("[data-semio-starting-cover]"), image = cover.locator("[data-semio-starting-preview]");
          await cover.waitFor({ state: "visible" }); await image.waitFor({ state: "visible" });
          const raster = await image.evaluate(async image => { await image.decode(); const canvas = document.createElement("canvas"); canvas.width = image.naturalWidth; canvas.height = image.naturalHeight; const ctx = canvas.getContext("2d"); ctx.drawImage(image, 0, 0); return { width: canvas.width, height: canvas.height, rgba: [...ctx.getImageData(0, 0, 1, 1).data] }; });
          assert.deepEqual(raster, { width: 2, height: 1, rgba: [210, 40, 30, 255] });
          const bytesPng = await image.evaluate(async image => [...new Uint8Array(await (await fetch(image.src)).arrayBuffer())]);
          const decoded = PNG.sync.read(Buffer.from(bytesPng));
          assert.equal(decoded.width, 2); assert.equal(decoded.height, 1); assert.deepEqual([...decoded.data.subarray(0, 4)], raster.rgba);
          assert.equal(await cover.locator("progress").getAttribute("value"), null);
          assert.match(await cover.locator("[data-semio-starting-progress-count]").innerText(), locale === "de" ? /12\.345/ : /12,345/);
          if (action === "advance") { await page.evaluate(() => window.stillFixture.advance()); await image.waitFor({ state: "detached" }); }
          if (action !== "finish") await page.getByRole("button", { name: label, exact: true }).tap();
          await page.evaluate(() => window.stillFixture.finish());
          const result = await page.evaluate(() => window.stillFixture.result());
          assert.equal(result === null, action !== "finish");
          await cover.waitFor({ state: "detached" });
          assert.equal(await page.evaluate(() => window.stillFixture.destroyed()), action === "finish" ? 0 : 1);
          const bytes = await page.evaluate(async newer => ({ actual: await window.stillFixture.read(), expected: newer ? window.stillFixture.newer : window.stillFixture.expected }), action === "advance");
          assert.deepEqual(bytes.actual, bytes.expected);
          console.log(JSON.stringify({ browser: name, locale, action, matchedStill: raster, progressIndeterminate: true, retainedArchive: true }));
        } finally { await context.close(); }
      }
    } finally { await browser.close(); }
  }
} finally { await new Promise(resolve => server.close(resolve)); }
