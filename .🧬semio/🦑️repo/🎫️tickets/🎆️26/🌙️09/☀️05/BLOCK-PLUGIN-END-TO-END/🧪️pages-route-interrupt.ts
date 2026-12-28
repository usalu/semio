import assert from "node:assert/strict";
import { chromium, devices, firefox, webkit } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const channel = process.argv[3];
const browser = channel === "webkit" ? await webkit.launch() :
  channel === "firefox" ? await firefox.launch() : await chromium.launch({ channel });
const delivery = new URL(forest.delivery, origin).href;
const turns = [
  { interrupted: "block3d", final: "block5d", mobile: false },
  { interrupted: "block5d", final: "block3d", mobile: true },
] as const;

try {
  for (const { interrupted, final, mobile } of turns) {
    const device = channel === "webkit" ? devices["iPhone 13"] : devices["Pixel 7"];
    const context = await browser.newContext(mobile && channel !== "firefox" ?
      { ...device, locale: "de-DE" } : { locale: "en-US", viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    const documentFailures: string[] = [];
    const interruptedFailures: string[] = [];
    let leftWorld = false;
    const requested = Promise.withResolvers<void>();
    const abandoned = Promise.withResolvers<void>();
    await context.route(delivery, async route => {
      if (!leftWorld) {
        requested.resolve();
        await abandoned.promise;
        try { await route.continue(); }
        catch (error) { interruptedFailures.push(String(error).slice(0, 320)); }
        return;
      }
      await route.continue();
    });
    page.on("pageerror", error => documentFailures.push(error.message));
    page.on("requestfailed", request => {
      const url = new URL(request.url());
      if (url.href === delivery && !leftWorld) interruptedFailures.push(request.failure()?.errorText ?? "unknown request failure");
      if (leftWorld && url.href !== delivery && url.origin === origin.origin && /\.(?:js|wasm)(?:\.gz\.bin)?$/.test(url.pathname)) {
        const failure = request.failure()?.errorText;
        if (failure && !/aborted|cancelled/i.test(failure)) documentFailures.push(failure + " " + url.pathname);
      }
    });
    const open = (route: string) => page.goto(new URL(route, origin).href, { waitUntil: "domcontentloaded", timeout: 45_000 });
    try {
      await open(interrupted + "/");
      if (mobile && interrupted === "block5d") {
        await page.getByRole("tab", { name: "Welt", exact: true }).tap({ timeout: 45_000 });
      }
      let timer: ReturnType<typeof setTimeout>;
      try {
        await Promise.race([requested.promise, new Promise<never>((_, reject) => {
          timer = setTimeout(() => reject(new Error("World did not request its forest mesh")), 45_000);
        })]);
      } finally { clearTimeout(timer!); }
      const landing = await open("");
      assert.ok(landing?.ok());
      abandoned.resolve();
      leftWorld = true;
      const link = page.getByRole("link", { name: /^Block 2D/ });
      await link.click();
      await page.locator('[data-surface-id="window:block2d-board"]:visible canvas').first().waitFor({ timeout: 45_000 });
      const asset = page.waitForResponse(response => response.url() === delivery && response.ok(), { timeout: 45_000 });
      await open(final + "/");
      await page.locator(`[data-surface-id="window:${final}-world"]:visible canvas`).first().waitFor({ timeout: 45_000 });
      await asset;
      await page.waitForFunction(url => performance.getEntriesByName(url, "resource").some(entry =>
        (entry as PerformanceResourceTiming).responseEnd > 0), delivery, { timeout: 45_000 });
      assert.equal(await page.locator("[data-site-startup-failure]:visible").count(), 0);
      assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
      assert.deepEqual(documentFailures, []);
      console.log(JSON.stringify({ interrupted, final, mobile, recoveredWorldAsset: true, interruptedFailures }));
    } finally {
      abandoned.resolve();
      await context.close();
    }
  }
} finally {
  await browser.close();
}
