import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import cases from "./pages-smoke.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6042");
assert.equal(origin.hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  for (const row of cases) {
    const page = await browser.newPage({ locale: row.locale, viewport: { width: 1440, height: 900 } });
    try {
      page.setDefaultTimeout(18_000);
      const fatal = Promise.withResolvers<never>();
      page.on("pageerror", error => fatal.reject(error));
      page.on("console", event => {
        if (/plugin\.guest-panic|ordered-map root must be explicitly retired|actor architect#\d+ disposed/i.test(event.text()))
          fatal.reject(new Error(event.text().slice(0, 1000)));
      });
      const test = async () => {
        await page.goto(new URL("/?example=demo", origin).href);
        const adjacency = page.locator('[data-surface-window-kind-id="architect-adjacency"]');
        const pairLabel = (label: string) => {
          const [left, right] = row.spaces;
          return adjacency.getByText(`${left} ↔ ${right} [${label}]`, { exact: true })
            .or(adjacency.getByText(`${right} ↔ ${left} [${label}]`, { exact: true }));
        };
        const before = pairLabel(cases[0]!.before);
        const after = pairLabel(cases[0]!.after);
        await before.click();
        await after.waitFor();
        console.log(row.locale, "adjacency edited");
        await after.press("ControlOrMeta+z");
        await before.waitFor();
        console.log(row.locale, "adjacency undone");
        await before.press("ControlOrMeta+Shift+z");
        await after.waitFor();
        console.log(row.locale, "adjacency redone");
      };
      await Promise.race([test(), fatal.promise]);
    } finally { await page.context().close(); }
  }
} finally { await browser.close(); }
