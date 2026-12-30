/** 📜 Verifies the current interpreted worksheet table owns its viewport in a bounded window. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧪️conformance/🧩️component/📊️table/📸️snapshot.json";

const bundle = await Bun.build({
  entrypoints: [join(import.meta.dir, "xlsx-scroll-live.surface.tsx")],
  target: "browser",
  format: "esm",
  define: { "import.meta.vitest": "undefined" },
  external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"],
});
const entry = bundle.outputs.find(output => output.kind === "entry-point");
assert(bundle.success && entry, bundle.logs.join("\n"));
const code = await entry.text();
const origin = "http://sheet.test";
const cssPath = resolve(import.meta.dir, "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css");
const compiler = await compile(await Bun.file(cssPath).text(), { base: dirname(cssPath), onDependency() {} });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
const osPackage = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json");
const { chromium, webkit } = createRequire(osPackage)("playwright") as typeof import("playwright");
for (const engine of [chromium, webkit]) {
  const browser = await engine.launch({ timeout: 20_000 });
  try {
    for (const width of [1600, 390]) {
      const page = await browser.newPage({ viewport: { width, height: 480 } });
      page.on("pageerror", error => console.error(`${engine.name()} ${width}: ${error.message}`));
      await page.route(`${origin}/`, route => route.fulfill({ contentType: "text/html", body: '<!doctype html><html lang="en"><head><title>Table viewport</title><style>body{margin:0}</style></head><body><div id="sheet-root"></div><script type="module" src="/sheet.js"></script></body></html>' }));
      await page.route(`${origin}/sheet.js`, route => route.fulfill({ contentType: "text/javascript", body: code }));
      await page.goto(origin);
      await page.getByRole("grid").waitFor({ timeout: 10_000 });
      const classes = await page.evaluate(() => [...document.querySelectorAll("[class]")].flatMap(element => [...element.classList]));
      await page.addStyleTag({ content: compiler.build(classes) });
      const scroller = page.locator('[data-slot="table-window-scroll"]');
      const surface = page.locator('[data-slot="window-dead-line-scroll"]');
      assert.equal(await page.getByRole("grid").getAttribute("aria-rowcount"), String(fixture.nodes[0].component.window!.total + 1));
      const size = await scroller.evaluate(element => ({ height: element.clientHeight, rows: element.scrollHeight }));
      assert(size.rows > size.height, `${engine.name()} ${width} table did not own vertical overflow: ${JSON.stringify(size)}`);
      await scroller.hover();
      await page.mouse.wheel(0, 140);
      await page.waitForFunction(() => Number(document.querySelector('[data-slot="table-window-scroll"]')?.scrollTop) > 0);
      assert.equal(await surface.evaluate(element => element.scrollTop), 0);
      console.log(`${engine.name()} ${width}: worksheet port scrolls within the window`);
      await page.close();
    }
  } finally {
    await browser.close();
  }
}
