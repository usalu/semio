import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import cases from "./pages-smoke.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6042");
assert.equal(origin.hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  for (const row of cases) {
    const page = await browser.newPage({ locale: row.locale, viewport: { width: 375, height: 812 }, hasTouch: true });
    try {
      page.setDefaultTimeout(15_000);
      const fatal = Promise.withResolvers<never>();
      page.on("pageerror", error => fatal.reject(error));
      page.on("console", event => {
        if (/plugin\.guest-panic|ordered-map root must be explicitly retired|actor architect#\d+ disposed/i.test(event.text()))
          fatal.reject(new Error(event.text().slice(0, 1000)));
      });
      const test = async () => {
        await page.goto(new URL("/?example=demo", origin).href);
        const toggle = page.locator('button[id="ui.mobilePanel.toggle"]');
        await toggle.waitFor();
        console.log(row.locale, (await toggle.ariaSnapshot()).trim());
        if (await toggle.getAttribute("aria-pressed") === "false") await toggle.press("Enter");
        const panel = page.locator('[data-panel="mobilePanel"]');
        await panel.waitFor();
        const app = panel.locator('[data-tab-id="framework.mobile.app"]');
        await app.press("Enter");
        const controls = panel.locator('[data-slot="mobile-panel-content"]');
        await controls.getByRole("combobox").waitFor();
        console.log(row.locale, (await controls.ariaSnapshot()).trim());
        await toggle.press("Enter");
        await panel.waitFor({ state: "hidden" });
      };
      await Promise.race([test(), fatal.promise]);
    } finally { await page.context().close(); }
  }
} finally { await browser.close(); }
