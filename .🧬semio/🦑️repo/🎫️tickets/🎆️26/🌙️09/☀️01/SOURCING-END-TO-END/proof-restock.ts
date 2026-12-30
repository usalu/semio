import assert from "node:assert/strict";
import { chromium } from "playwright";
import { dismissIntroduction, out, join, writeFile } from "./journey-kit.ts";

const cases = [
  { locale: "en-US", restock: "Restock From Catalogue", first: "Glulam GL24h 100 × 400", noExample: "No example" },
  { locale: "de-DE", undefinedrestock: "Bestand aus Katalog", first: "BSH GL24h 100 × 400", noExample: "Kein Beispiel" },
];

const browser = await chromium.launch();
const results = [];
try {
  for (const labels of cases) {
    const page = await browser.newPage({ locale: labels.locale, viewport: { width: 1800, height: 1100 } });
    const faults: string[] = [];
    page.on("pageerror", error => faults.push(error.message));
    try {
      await page.goto(process.env.SOURCING_URL ?? "http://127.0.0.1:53265/", { waitUntil: "domcontentloaded" });
      await dismissIntroduction(page);
      const pool = page.getByRole("tabpanel", { name: "Pool", exact: true });
      const row = pool.locator("tbody tr[data-row-id]").filter({ hasText: labels.first }).first();
      await row.waitFor({ timeout: 60_000 });
      const restock = pool.getByRole("button", { name: labels.restock, exact: true });
      await page.locator('[id="playground.navbar.fixture"]').click({ timeout: 6_000 });
      const selector = page.getByText(/^(No example|Kein Beispiel)$/u).filter({ visible: true }).first();
      try { await selector.click({ timeout: 6_000 }); }
      catch (error) {
        const menu = await page.locator("[role=option], [role=menuitem], [role=listbox], [role=menu]").evaluateAll(nodes => nodes.map(node => [node.getAttribute("role"), node.textContent?.trim().slice(0, 1000)]));
        throw new Error(JSON.stringify(menu), { cause: error });
      }
      const rows = pool.locator("tbody tr[data-row-id]");
      await rows.first().waitFor({ state: "detached", timeout: 30_000 });
      const started = performance.now();
      await restock.press("Enter", { timeout: 6_000 });
      await rows.first().waitFor({ timeout: 60_000 });
      const ids = await rows.evaluateAll(items => items.map(item => item.getAttribute("data-row-id")));
      assert.ok(ids.length >= 10, JSON.stringify(ids));
      assert.equal(new Set(ids).size, ids.length);
      assert.deepEqual(faults, []);
      results.push({ locale: labels.locale, passed: true, rows: ids.length, milliseconds: Math.round(performance.now() - started) });
    } catch (error) {
      const controls = await page.locator("button[id], [role=combobox][id]").evaluateAll(nodes => nodes.map(node => [node.id, node.getAttribute("aria-label") ?? node.textContent?.trim()]).filter(([id, label]) => /example|restock/i.test(String(id) + " " + String(label))).slice(0, 25)).catch(() => []);
      results.push({ locale: labels.locale, passed: false, error: String(error), controls, faults });
    } finally { await page.close(); }
  }
} finally { await browser.close(); }
await writeFile(join(out, "proof-restock.json"), JSON.stringify(results, null, 2) + "\n");
console.log(JSON.stringify(results));
process.exitCode = results.every(result => result.passed) ? 0 : 1;
