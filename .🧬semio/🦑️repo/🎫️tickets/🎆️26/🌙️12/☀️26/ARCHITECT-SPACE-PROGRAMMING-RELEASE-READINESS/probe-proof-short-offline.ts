import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import cases from "./pages-smoke.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6042");
assert.equal(origin.hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  for (const [index, row] of cases.entries()) {
    const context = await browser.newContext({ locale: row.locale, viewport: { width: 1440, height: 900 } });
    try {
      const page = await context.newPage();
      page.setDefaultTimeout(18_000);
      const fatal = Promise.withResolvers<never>();
      page.on("pageerror", error => fatal.reject(error));
      page.on("console", event => {
        if (/plugin\.guest-panic|ordered-map root must be explicitly retired|actor architect#\d+ disposed/i.test(event.text())) {
          fatal.reject(new Error(event.text().slice(0, 1000)));
        }
      });
      const test = async () => {
        await page.goto(new URL("/?example=demo", origin).href);
        const register = page.locator('[data-surface-window-kind-id="architect-register"]');
        const graph = page.locator('[data-surface-window-kind-id="architect-graph"] [data-graph-outline-node]');
        const adjacency = page.locator('[data-surface-window-kind-id="architect-adjacency"]');
        const [left, right] = row.spaces;
        const fieldName = index === 0 ? "Rename" : "Umbenennen";
        const renamed = row.renamedSpace;
        const space = register.getByRole("button", { name: left, exact: true });
        await space.waitFor();
        await graph.getByRole("button", { name: left }).waitFor();
        await context.setOffline(true);
        assert.equal(await page.evaluate(() => navigator.onLine), false);
        await space.press("F2");
        const draft = register.getByRole("textbox", { name: `${fieldName}: ${left}`, exact: true });
        await draft.fill(renamed);
        await draft.press("Enter");
        const confirmRename = () => Promise.all([
          register.getByRole("button", { name: renamed, exact: true }).waitFor(),
          graph.getByRole("button", { name: renamed }).waitFor(),
          adjacency.getByText(`${renamed} ↔ ${right} [`, { exact: false })
            .or(adjacency.getByText(`${right} ↔ ${renamed} [`, { exact: false })).waitFor(),
        ]);
        await confirmRename();
        const saved = page.locator('[data-semio-browser-documents="saved"]');
        await saved.waitFor({ state: "attached" });
        await context.setOffline(false);
        await page.goto(new URL("/", origin).href);
        await saved.waitFor({ state: "attached" });
        await confirmRename();
        console.log(row.locale, "offline edit propagated and reopened after reconnecting");
      };
      await Promise.race([test(), fatal.promise]);
    } finally { await context.close(); }
  }
} finally { await browser.close(); }
