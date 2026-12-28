import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { makeIfcLargePreviewFixture } from "./ifc-large-preview-fixture.ts";

const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const buffer = await makeIfcLargePreviewFixture();
const browser = await chromium.launch();
try {
  for (const checkout of process.argv.slice(2)) {
    const { server, origin } = await serveStaticSite(resolve(checkout));
    const page = await browser.newPage();
    try {
      await page.addInitScript(() => {
        const durations: number[] = [];
        Object.assign(window, { ifcRafDurations: durations });
        const nextFrame = window.requestAnimationFrame.bind(window);
        window.requestAnimationFrame = callback => nextFrame(timestamp => {
          const begin = performance.now();
          callback(timestamp);
          durations.push(performance.now() - begin);
        });
      });
      await page.goto(origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#file").setInputFiles({ name: "many-beams.ifc", mimeType: "application/x-ifc", buffer });
      await page.waitForFunction(() => /^(Ready|Could not complete)/.test(document.querySelector("#status")?.textContent ?? ""), undefined, { timeout: 90000 });
      assert.equal(await page.locator("#status").textContent(), "Ready · 0 diagnostics");
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      await page.locator("#frame-progress").waitFor({ state: "hidden", timeout: 45000 });
      const readFrame = async () => {
        const encoded = await page.locator("#view").evaluate((surface: HTMLCanvasElement) => surface.toDataURL());
        return createHash("sha256").update(encoded).digest("hex");
      };
      const firstFrame = await readFrame();
      await page.evaluate(() => { (window as unknown as { ifcRafDurations: number[] }).ifcRafDurations.length = 0; });
      const started = performance.now();
      await page.locator("#right").click();
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      await page.locator("#frame-progress").waitFor({ state: "hidden", timeout: 45000 });
      const finished = performance.now();
      const samples = await page.evaluate(() => (window as unknown as { ifcRafDurations: number[] }).ifcRafDurations);
      const orbitedFrame = await readFrame();
      assert.ok(samples.length > 0);
      assert.notEqual(orbitedFrame, firstFrame);
      console.log(JSON.stringify({ checkout, firstFrame, orbitedFrame, callbacks: samples.length, largestCallbackMs: Math.max(...samples), orbitWallMs: finished - started }));
    } finally {
      await page.close();
      await closeStaticSite(server);
    }
  }
} finally {
  await browser.close();
}
