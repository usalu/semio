/** 📂 Exercises localized file selection without replacing the browser's native chooser. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import { chromium } from "playwright";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-file-trigger-cases.json";
import { wallDimensionsSeed } from "./ifc-wall-dimensions-seed.ts";

const directory = process.env.IFC_POC_TEST_DIR;
assert.ok(directory);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("explicit app language labels the file trigger and preserves pointer and keyboard chooser", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  const seed = await wallDimensionsSeed();
  try {
    for (const { locale, label, target } of vectors) {
      const viewport = target === "mobile" ? { width: 390, height: 844 } : { width: 1280, height: 800 };
      const page = await browser.newPage({ viewport, locale: "en-US", hasTouch: target === "mobile" });
      try {
        await page.goto(origin);
        await page.locator("#language").selectOption(locale);
        await page.waitForFunction(() => typeof document.querySelector<HTMLInputElement>("#file")?.onchange === "function");
        const visible = page.getByText(label, { exact: true });
        const input = page.getByLabel(label, { exact: true });
        assert.ok(await visible.isVisible());
        const native = await input.evaluate((element: HTMLInputElement) => ({
          type: element.type,
          width: element.getBoundingClientRect().width,
          clipPath: getComputedStyle(element).clipPath,
        }));
        assert.equal(native.type, "file");
        assert.ok(native.width <= 1 && native.clipPath !== "none", "The browser-language native control remains visible");
        const [pointer] = await Promise.all([page.waitForEvent("filechooser"), visible.click()]);
        assert.equal(await pointer.element().getAttribute("id"), "file");
        await pointer.setFiles([]);
        await page.locator("#language").focus();
        await page.keyboard.press("Tab");
        assert.equal(await page.evaluate(() => document.activeElement?.id), "file");
        const [keyboard] = await Promise.all([page.waitForEvent("filechooser"), page.keyboard.press("Space")]);
        await keyboard.setFiles({ name: "wall-choice.ifc", mimeType: "application/x-ifc", buffer: seed });
        await page.locator("#document-filename").getByText("wall-choice.ifc", { exact: true }).waitFor();
        assert.equal(await page.locator("#entity option[value='21']").count(), 1);
      } finally { await page.close(); }
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 45000);
