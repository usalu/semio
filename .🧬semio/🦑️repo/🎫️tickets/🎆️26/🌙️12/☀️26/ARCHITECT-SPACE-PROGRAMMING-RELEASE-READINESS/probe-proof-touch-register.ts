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
      const failures: string[] = [];
      page.on("pageerror", error => failures.push(error.message));
      page.on("console", event => {
        if (/plugin\.guest-panic|ordered-map root must be explicitly retired|actor architect#\d+ disposed/i.test(event.text())) failures.push(event.text());
      });
      const german = row.locale.startsWith("de");
      const [left, right] = row.spaces;
      const registerTab = page.locator('[role="tab"][id="mode-dock-tab-root-architect-register"]');
      const adjacencyTab = page.locator('[role="tab"][id="mode-dock-tab-root-architect-adjacency"]');
      const register = page.locator('[data-surface-window-kind-id="architect-register"]');
      const adjacency = page.locator('[data-surface-window-kind-id="architect-adjacency"]');
      const rename = german ? "Umbenennen" : "Rename";
      await page.goto(new URL("/?example=demo", origin).href);
      await registerTab.tap();
      await register.getByRole("button", { name: left, exact: true }).waitFor();
      await register.getByRole("button", { name: `${german ? "Weitere Aktionen" : "More actions"}: ${left}`, exact: true }).tap();
      await page.getByRole("menuitem", { name: rename }).tap();
      const field = register.getByRole("textbox", { name: `${rename}: ${left}`, exact: true });
      await field.waitFor();
      await field.fill(row.renamedSpace);
      await field.press("Enter");
      await register.getByRole("button", { name: row.renamedSpace, exact: true }).waitFor();
      await adjacencyTab.tap();
      await adjacency.getByText(`${row.renamedSpace} ↔ ${right} [`, { exact: false })
        .or(adjacency.getByText(`${right} ↔ ${row.renamedSpace} [`, { exact: false })).waitFor();
      const [viewport, document] = await page.evaluate(() => [innerWidth, window.document.documentElement.scrollWidth]);
      assert.equal(document, viewport);
      assert.deepEqual(failures, []);
      console.log(row.locale, "touch register rename committed through the keyboard confirmation and appeared in adjacency");
    } finally { await page.context().close(); }
  }
} finally { await browser.close(); }
