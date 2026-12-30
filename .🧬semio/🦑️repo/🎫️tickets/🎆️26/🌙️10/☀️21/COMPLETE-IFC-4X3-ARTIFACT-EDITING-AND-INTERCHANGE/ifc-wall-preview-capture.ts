/** 🖼️ Captures the installed IFC wall editor at desktop and mobile widths. */
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { wallDimensionsSeed } from "./ifc-wall-dimensions-seed.ts";

const [checkout, output] = process.argv.slice(2);
assert.ok(checkout && output);
const staticHost = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const release = await staticHost.serveStaticSite(checkout);
const browser = await chromium.launch();
const seed = await wallDimensionsSeed();
try {
  await mkdir(output);
  for (const [name, locale, viewport] of [
    ["desktop", "en", { width: 1440, height: 1000 }],
    ["mobile", "de", { width: 390, height: 844 }],
  ] as const) {
    const page = await browser.newPage({ viewport, hasTouch: name === "mobile" });
    try {
      await page.goto(release.origin);
      await page.locator("#language").selectOption(locale);
      await page.waitForFunction(() => typeof document.querySelector<HTMLInputElement>("#file")?.onchange === "function");
      await page.locator("#file").setInputFiles({ name: "wall-sample.ifc", mimeType: "application/x-ifc", buffer: seed });
      await page.locator("#entity").selectOption("21");
      await page.locator("#inspect-geometry").click();
      await page.locator("#beam-section-fields").waitFor();
      await page.waitForFunction(() => {
        const canvas = document.querySelector<HTMLCanvasElement>("#view");
        return canvas && canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data.some((value, index) => index % 4 === 3 && value > 0);
      });
      const fields = await page.locator("#beam-section-fields").evaluate(element => {
        const region = element.getBoundingClientRect();
        const controls = Array.from(element.querySelectorAll("input")).map(field => ({ id: field.id, value: field.value, box: field.getBoundingClientRect().toJSON() }));
        return { width: document.documentElement.clientWidth, pageWidth: document.documentElement.scrollWidth, region: region.toJSON(), controls };
      });
      assert.equal(fields.width, fields.pageWidth, "The document overflows horizontally");
      for (const { id, box } of fields.controls) assert.ok(box.width > 0 && box.x >= 0 && box.right <= fields.width, id);
      await page.screenshot({ path: join(output, name + ".png"), fullPage: true, animations: "disabled" });
      console.log(JSON.stringify({name, locale, fields}));
    } finally { await page.close(); }
  }
} finally {
  await browser.close();
  await staticHost.closeStaticSite(release.server);
}
