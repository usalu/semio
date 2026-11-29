import assert from "node:assert/strict";
import { chromium } from "playwright";

const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  for (const appName of ["PDF", "Drawing"]) {
    for (const width of [1440, 768, 375]) {
      const page = await browser.newPage({ viewport: { width, height: 900 } });
      page.on("pageerror", (error) => console.error("PAGEERROR", error.message));
      await page.goto("http://127.0.0.1:5487/?locale=en");
      await page.evaluate(async ([directory, name]) => {
        const fixture = await import("/@fs" + encodeURI(directory) + "/second-shell-browser.tsx?t=geometry");
        fixture.show(name);
      }, [import.meta.dirname, appName]);
      await page.waitForTimeout(1800);
      const geometry = await page.locator('[data-navbar-fixture] [data-slot="app-name"]').evaluate((element) => {
        const row = element.closest("[data-shared-border-cells]");
        const cells = [...(row?.children ?? [])]
          .filter((cell) => cell.matches("[data-shared-border-cell], [data-shared-border-frame], [data-slot=property-row]"))
          .map((cell) => ({ slot: cell.getAttribute("data-slot"), rect: cell.getBoundingClientRect().toJSON(), text: cell.textContent?.slice(0, 50) }));
        return { found: !!row, cells };
      });
      assert.ok(geometry.found);
      assert.ok(geometry.cells.length >= 2);
      for (let index = 1; index < geometry.cells.length; index++) {
        const previous = geometry.cells[index - 1].rect;
        const current = geometry.cells[index].rect;
        assert.ok(Math.abs(previous.right - current.left) <= 1, JSON.stringify(geometry));
        assert.ok(Math.abs(previous.top - current.top) < 1, JSON.stringify(geometry));
        assert.ok(Math.abs(previous.bottom - current.bottom) < 1, JSON.stringify(geometry));
      }
      console.log(appName, width, JSON.stringify(geometry));
      await page.close();
    }
  }
} finally {
  await browser.close();
}
