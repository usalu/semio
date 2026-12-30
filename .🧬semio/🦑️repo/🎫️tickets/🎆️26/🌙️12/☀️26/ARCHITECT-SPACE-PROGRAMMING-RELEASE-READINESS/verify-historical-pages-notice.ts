import assert from "node:assert/strict";
import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6043");
assert.equal(origin.hostname, "127.0.0.1");
const browser = await launchAcceptanceBrowserV1();
try {
  for (const [locale, notice, sample] of [
    ["en-GB", "Proof of concept", "Open sample program"],
    ["de-CH", "Machbarkeitsnachweis", "Beispielprogramm öffnen"],
  ]) {
    const context = await browser.newContext({ locale, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    try {
      const page = await context.newPage();
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      await page.goto(origin.href, { waitUntil: "domcontentloaded" });
      const banner = page.locator(".architect-proof");
      await banner.getByText(notice, { exact: true }).waitFor();
      const link = banner.getByRole("link", { name: sample });
      await link.waitFor();
      const layout = await banner.evaluate(element => ({
        width: element.getBoundingClientRect().width, viewport: window.innerWidth, language: document.documentElement.lang,
      }));
      assert.equal(layout.language, locale.slice(0, 2));
      assert.ok(layout.width <= layout.viewport);
      await link.click();
      await page.waitForURL(new URL("/?example=demo", origin).href);
      await page.locator("[data-shell-id][data-shell-ready]").first().waitFor({ timeout: 60000 });
      assert.deepEqual(errors, []);
      console.log(locale, "proof label, touch link and mounted sample", JSON.stringify(layout));
    } finally { await context.close(); }
  }
} finally { await browser.close(); }
