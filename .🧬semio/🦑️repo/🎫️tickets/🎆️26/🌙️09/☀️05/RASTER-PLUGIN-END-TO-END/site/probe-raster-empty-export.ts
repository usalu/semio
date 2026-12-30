/** 🧾️ Verifies the visible export refusal for a document without visible pixels. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { waitForDocumentOpening } from "./raster-opening-gate.ts";
import { PNG_EXPORT_EXECUTE_SELECTOR } from "./raster-export-control.ts";
import fixture from "./raster-empty-export.json" with { type: "json" };

assert.equal(process.argv.length, 3, "Pass the checked Raster site folder");
const { server, origin } = await serveStaticSite(resolve(process.argv[2]!));
try {
  const browser = await chromium.launch({ headless: true, args: [...browserArgs, "--js-flags=--max-old-space-size=320 --max-semi-space-size=8"] });
  try {
    for (const row of fixture.cases) {
      const context = await browser.newContext({ locale: row.locale, viewport: { width: 1400, height: 900 } });
      try {
        await context.route("**/*", route => new URL(route.request().url()).origin === origin ? route.continue() : route.abort());
        await context.addInitScript({ path: fileURLToPath(new URL("./acceptance-harness.js", import.meta.url)) });
        const page = await context.newPage();
        if (process.env.RASTER_EMPTY_EXPORT_TRACE === "1") await (await import("./raster-empty-export-trace.ts")).installRasterEmptyExportTraceV1(page);
        page.on("console", message => {
          const value = message.text();
          if (value.startsWith("[RASTER-EMPTY-EXPORT]")) console.log(value);
          else if (/export|operation|refusal/u.test(value) && (message.type() === "warning" || message.type() === "error")) console.log("Empty PNG export console", value.slice(0, 360));
        });
        await page.goto(origin, { waitUntil: "commit" });
        await page.locator("html[data-semio-os-ready]").waitFor({ timeout: 60_000 });
        await dismissIntroduction(page);
        await waitForDocumentOpening(page, 60_000);
        const canvas = page.locator('[data-surface-id$=":raster-composite"]').first();
        assert.equal(await canvas.getAttribute("data-layers-json"), "[]", "A fresh document must contain no layers");
        const notice = page.locator("[data-notice-code]").filter({ hasText: row.notice, visible: true }).first();
        const execute = page.locator(PNG_EXPORT_EXECUTE_SELECTOR).filter({ visible: true }).first();
        const observed = await page.evaluateHandle(() => {
          const values = new Map<string, string>();
          const scan = () => {
            for (const element of document.querySelectorAll("[data-notice-code]")) {
              const code = element.getAttribute("data-notice-code") ?? "";
              if (code && values.size < 12 && element.getClientRects().length > 0) values.set(code, (element.textContent ?? "").trim().slice(0, 240));
            }
          };
          const observer = new MutationObserver(scan);
          observer.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-notice-code", "class", "hidden"] });
          return () => {
            observer.disconnect();
            return { notices: [...values], downloads: (window as any).__h.out.map((entry: unknown[]) => String(entry[0]).slice(0, 100)) };
          };
        });
        try {
          const menu = await page.evaluate(([group, name]) => (window as any).__h.menu(group, name), [row.file, row.action]);
          assert.equal(menu, "ok", "Export PNG must present the command or its refusal");
          await notice.or(execute).first().waitFor({ timeout: 30_000 });
          if (!(await notice.isVisible())) {
            console.log("Empty PNG export execute", row.locale, await execute.getAttribute("id"));
            await execute.click();
          }
          await notice.waitFor({ timeout: 30_000 });
          assert.equal((await notice.textContent())?.trim(), row.notice);
          assert.equal(await page.evaluate("window.__h.out.length"), 0, "A refused export must not deliver a file");
        } catch (error) {
          console.log("Empty PNG export witness", row.locale, JSON.stringify(await observed.evaluate(finish => finish())));
          throw error;
        } finally { await observed.dispose(); }
        console.log(`Passed empty PNG export refusal in ${row.locale}`);
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
} finally {
  server.closeAllConnections();
  server.close();
}
