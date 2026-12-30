import assert from "node:assert/strict";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import fixture from "./device-smoke-fixture.json" with { type: "json" };
import { waitForDocumentOpening } from "./raster-opening-gate.ts";
import { verifyTouchRetouch } from "./touch-retouch-device.ts";

const composite = '[data-surface-id$=":raster-composite"]';

/** 📱 Exercises the mounted candidate in isolated Chromium touch contexts. */
export async function verifyRasterDevices(folder: string, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = await chromium.launch({ headless: true, args: browserArgs });
    const stop = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", stop, { once: true });
    try {
      assert.equal(fixture.cases.filter(device=>device.name===fixture.retouchDevice).length,1,"The touch retouch gate must run on exactly one configured viewport");
      for (const device of fixture.cases) {
        signal?.throwIfAborted();
        console.log("Checking " + device.name);
        const context = await browser.newContext({ locale: "en-US", viewport: device.viewport, deviceScaleFactor: device.deviceScaleFactor, isMobile: true, hasTouch: true });
        try {
          await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
          const page = await context.newPage();
          const errors: string[] = [];
          page.on("pageerror", error => errors.push(error.message));
          const response = await page.goto(origin, { waitUntil: "commit", timeout: fixture.timeoutMs });
          assert.ok(response?.ok(), "The site entry must return success");
          const ready = await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout: fixture.timeoutMs });
          await ready.dispose();
          assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "The shell must start without an error");
          await dismissIntroduction(page);
          const surface = page.locator(composite).first();
          const editor = surface.getByRole("application", { name: fixture.editorRole, exact: true });
          await editor.waitFor({ state: "visible", timeout: fixture.timeoutMs });
          const canvas = surface.locator("canvas").first();
          await canvas.waitFor({ state: "visible", timeout: fixture.timeoutMs });
          await waitForDocumentOpening(page, fixture.timeoutMs);
          await page.getByRole("button", { name: fixture.addLayer, exact: true }).filter({ visible: true }).first().tap({ timeout: fixture.timeoutMs });
          const changed = await page.waitForFunction(({ selector, kind }) => {
            const rows = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { kind: string }[];
            return rows.length === 1 && rows[0]?.kind === kind;
          }, { selector: composite, kind: fixture.layerKind }, { timeout: fixture.timeoutMs });
          await changed.dispose();
          const box = await canvas.boundingBox();
          assert.ok(box && box.width > 40 && box.height > 40, "The editor canvas must be usable");
          const point = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
          assert.ok(point.x >= 0 && point.x < device.viewport.width && point.y >= 0 && point.y < device.viewport.height, "The editor center must be in the viewport");
          assert.ok(await surface.evaluate((element, p) => {
            const receiver = document.elementFromPoint(p.x, p.y);
            return receiver !== null && element.contains(receiver) && receiver.closest("canvas,[data-pixel-editing]") !== null;
          }, point), "The canvas or its editing overlay must receive touch at its center");
          await page.evaluate(() => {
            (window as any).__deviceTouch = false;
            document.addEventListener("touchstart", event => {
              const target = event.target as Element;
              if (event.isTrusted && target.closest('[data-surface-id$=":raster-composite"]') && target.closest("canvas,[data-pixel-editing]")) (window as any).__deviceTouch = true;
            }, { once: true, capture: true });
          });
          await page.touchscreen.tap(point.x, point.y);
          assert.equal(await page.evaluate(() => (window as any).__deviceTouch), true, "The editor must receive a real touch event");
          if(device.name===fixture.retouchDevice)await verifyTouchRetouch(page,fixture.timeoutMs);
          const health = await page.evaluate("window.__h.faults()") as { stopped: boolean; log: string[] };
          assert.equal(health.stopped, false);
          assert.deepEqual(health.log, []);
          assert.deepEqual(errors, []);
          console.log("Passed " + device.name);
        } finally {
          await context.close();
        }
      }
    } finally {
      signal?.removeEventListener("abort", stop);
      await browser.close().catch(() => undefined);
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

if (import.meta.main) {
  const [folder, ...rest] = process.argv.slice(2);
  if (!folder || rest.length) throw new Error("Provide exactly one packed Raster site folder");
  const controller = new AbortController();
  const stop = () => controller.abort();
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try { await verifyRasterDevices(folder, controller.signal); }
  finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
}
