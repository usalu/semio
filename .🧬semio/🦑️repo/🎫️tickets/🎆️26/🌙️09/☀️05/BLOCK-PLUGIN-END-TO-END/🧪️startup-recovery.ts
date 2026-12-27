import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { renderEditorPageV1, renderStartPageV1, sitePicturePath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🧱️block/🌐️site/🔣️.json" with { type: "json" };

const origin = "http://127.0.0.1:8123";
const address = origin + "/block2d/?example=local";
const shell = '<!doctype html><html><head><title>Semio</title></head><body><div id="root"></div><script type="module" src="/boot.js"></script></body></html>';
const browser = await chromium.launch({ channel: process.argv[2] });
try {
  const landing = await browser.newPage({ locale: "fr-FR" });
  try {
    await landing.route(origin + "/", route => route.fulfill({
      contentType: "text/html; charset=utf-8", body: renderStartPageV1(site),
    }));
    const artwork = new URL("../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🧱️block/🌐️site/", import.meta.url);
    for (const editor of site.editors) {
      await landing.route(new URL(sitePicturePath(editor.variant), origin).href, route =>
        route.fulfill({ path: fileURLToPath(new URL(editor.picture, artwork)) }));
    }
    await landing.goto(origin);
    const rootElement = landing.locator("html");
    const german = landing.getByRole("button", { name: "Deutsch" });
    const english = landing.getByRole("button", { name: "English" });
    assert.equal(await rootElement.getAttribute("lang"), null);
    assert.equal(await german.getAttribute("aria-pressed"), "false");
    assert.equal(await english.getAttribute("aria-pressed"), "false");
    await german.click();
    assert.equal(await rootElement.getAttribute("lang"), "de");
    for (const editor of site.editors) {
      const image = landing.locator(`a[href="/${editor.variant}/"] img`);
      assert.ok(await image.evaluate(async element => {
        if (!(element instanceof HTMLImageElement)) return false;
        await element.decode();
        return element.naturalWidth > 0 && element.naturalHeight > 0;
      }));
    }
    await english.click();
    assert.equal(await rootElement.getAttribute("lang"), "en");
    await landing.reload();
    assert.equal(await rootElement.getAttribute("lang"), "en");
    console.log("Block landing previews decoded in Chrome");
  } finally { await landing.close(); }
  for (const mode of ["missing loader", "missing module", "rejected startup"] as const) {
    const markup = mode === "missing loader"
      ? shell.replace('type="module" src="/boot.js"', 'src="/semio-boot.js"')
      : shell;
    const html = renderEditorPageV1(markup, site, "block2d");
    const page = await browser.newPage({ locale: "de-DE" });
    page.setDefaultTimeout(8000);
    try {
      let boot = 0;
      await page.route(origin + "/**", async route => {
        switch (new URL(route.request().url()).pathname) {
          case "/block2d/":
            await route.fulfill({ contentType: "text/html; charset=utf-8", body: html });
            break;
          case "/boot.js":
          case "/semio-boot.js":
            boot++;
            if (boot === 1 && mode !== "rejected startup") await route.fulfill({ status: 404 });
            else await route.fulfill({
              contentType: "text/javascript",
              body: boot === 1
                ? 'await Promise.reject(new Error("Catalog unavailable"));'
                : 'document.querySelector("#root").replaceChildren(document.createElement("canvas"));',
            });
            break;
          default:
            await route.fulfill({ status: 404 });
        }
      });
      await page.goto(address);
      await page.getByRole("alert").filter({ hasText: /Er konnte nicht starten/u }).waitFor();
      assert.equal(await page.locator("[data-site-loading]").isVisible(), false);
      assert.equal(await page.getByText("The editor stopped", { exact: true }).isVisible(), false);
      assert.equal(await page.getByRole("link", { name: "Zurück zur Startseite" }).getAttribute("href"), "/");
      await page.getByRole("button", { name: "Neu laden" }).click();
      await page.locator("#root canvas").waitFor();
      assert.equal(page.url(), address);
      assert.equal(boot, 2);
      console.log(mode + " recovered in Chrome");
    } finally { await page.close(); }
  }
} finally { await browser.close(); }
