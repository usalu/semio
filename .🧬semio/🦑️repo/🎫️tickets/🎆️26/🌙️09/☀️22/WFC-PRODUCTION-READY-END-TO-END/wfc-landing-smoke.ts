/** 🖼️ Checks the authored WFC landing and recovery pages through Chromium and the publication host. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, firefox, webkit } from "playwright";
import axe from "axe-core";
import { publishSiteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };

const engines = { chromium, firefox, webkit };
const name = process.argv[2] ?? "chromium";
assert.ok(Object.hasOwn(engines, name), "Expected chromium, firefox or webkit");
const engine = engines[name as keyof typeof engines];
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "landing-"));
try {
  const buildOutput = join(folder, "build"), destination = join(folder, "site");
  await mkdir(buildOutput);
  await writeFile(join(buildOutput, "index.html"), '<!doctype html><html><head><title>Fixture</title></head><body><div id="root"></div></body></html>');
  const siteRoot = join(import.meta.dir, "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site");
  await publishSiteV1({ buildOutput, siteRoot, site, destination });
  const { origin, server } = await serveStaticSite(destination);
  try {
    const browser = await engine.launch({ headless: true });
    try {
      for (const locale of ["en", "de"] as const) for (const width of [390, 1280]) {
        const mobile = width < 600 && name !== "firefox";
        const context = await browser.newContext({ locale, viewport: { width, height: 844 }, isMobile: mobile, hasTouch: mobile });
        try {
          const page = await context.newPage();
          const errors: string[] = [];
          page.on("pageerror", error => errors.push(error.message));
          assert.equal((await page.goto(origin + "/"))?.status(), 200);
          assert.equal(await page.locator("html").getAttribute("lang"), locale);
          assert.equal(await page.locator("h1").innerText(), site.title[locale]);
          assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
          for (const editor of site.editors) {
            const link = page.locator('a[href^="/' + editor.variant + '/"]');
            assert.equal(await link.count(), 1);
            assert.ok((await link.innerText()).includes(editor.name[locale]));
            assert.ok(await link.locator("img").evaluate(img => img.complete && img.naturalWidth > 0));
          }
          await page.addScriptTag({ content: axe.source });
          const violations = await page.evaluate(async () => {
            const audit = (window as unknown as { axe: typeof axe }).axe;
            return (await audit.run()).violations.map(({ id, nodes }) => ({ id, targets: nodes.map(node => node.target) }));
          });
          assert.deepEqual(violations, [], "Landing accessibility violations");
          const alternate = locale === "en" ? "de" : "en";
          await page.locator('button[data-locale="' + alternate + '"]').click();
          assert.equal(await page.locator("html").getAttribute("lang"), alternate);
          assert.equal(await page.locator("h1").innerText(), site.title[alternate]);
          await page.reload();
          assert.equal(await page.locator("html").getAttribute("lang"), alternate);
          await page.locator('button[data-locale="' + locale + '"]').click();
          const bitmap = page.locator('a[href^="/bitmap/"]');
          await Promise.all([page.waitForURL(url => url.pathname === "/bitmap/"), mobile ? bitmap.tap() : bitmap.press("Enter")]);
          assert.equal(await page.locator("#semio-site").evaluate(node => JSON.parse(node.textContent ?? "{}").current), "bitmap");
          assert.ok(await page.locator("[data-site-loading]").getByRole("status").isVisible());
          assert.equal(await page.locator("[data-site-loading] noscript p").count(), 0);
          assert.equal((await page.goto(origin + "/bad-wfc-route/"))?.status(), 404);
          assert.equal(await page.locator("html").getAttribute("lang"), locale);
          assert.ok(await page.getByRole("alert").isVisible());
          assert.ok(await bitmap.isVisible());
          assert.deepEqual(errors, [], "Landing and loading page errors");
          console.log(JSON.stringify({ browser: name, locale, width, landing: true, recovery: true }));
        } finally { await context.close(); }
      }
      const withoutScripts = await browser.newContext({ javaScriptEnabled: false });
      try {
        const page = await withoutScripts.newPage();
        assert.equal((await page.goto(origin + "/bitmap/"))?.status(), 200);
        const loading = page.locator("[data-site-loading]");
        assert.ok(await loading.isVisible());
        assert.ok(await loading.locator("noscript p").isVisible());
        assert.equal(await loading.getByRole("status").isVisible(), false);
      } finally { await withoutScripts.close(); }
    } finally { await browser.close(); }
  } finally {
    server.closeAllConnections();
    await new Promise<void>(done => server.close(() => done()));
  }
} finally { await rm(folder, { recursive: true, force: true }); }
