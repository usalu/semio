import assert from "node:assert/strict";
import { chromium } from "playwright";
import { dismissIntroduction, out, join, writeFile } from "./journey-kit.ts";

const cases = [
  { locale: "en-US", name: "Glulam GL24h 100 × 400", curated: "Curated", preview: "Preview", increase: "Increase Curated", unavailable: /3D view unavailable/u },
  { locale: "de-DE", name: "BSH GL24h 100 × 400", curated: "Kuratiert", preview: "Vorschau", increase: "Erhöhen Kuratiert", unavailable: /3D-Ansicht nicht verfügbar/u },
];

const browser = await chromium.launch({ args: ["--disable-webgl"] });
const results = [];
try {
  for (const labels of cases) {
    const page = await browser.newPage({ locale: labels.locale, viewport: { width: 1800, height: 1100 } });
    try {
      await page.goto(process.env.SOURCING_URL ?? "http://127.0.0.1:53265/", { waitUntil: "domcontentloaded" });
      await dismissIntroduction(page);
      const panel = (name: string) => page.getByRole("tabpanel", { name, exact: true });
      const row = panel("Pool").getByRole("row").filter({ hasText: labels.name }).first();
      await row.getByRole("button", { name: labels.increase + ", " + labels.name, exact: true }).press("Enter", { timeout: 60000 });
      const quantity = panel(labels.curated).getByRole("row").filter({ hasText: labels.name }).first().getByRole("spinbutton").first();
      assert.equal(await quantity.inputValue({ timeout: 10000 }), "1");
      await row.getByText(labels.name, { exact: true }).first().click();
      const supported = await page.evaluate(() => Boolean(document.createElement("canvas").getContext("webgl2")));
      assert.equal(supported, false);
      const notice = panel(labels.preview).getByText(labels.unavailable);
      await notice.waitFor({ timeout: 8000 });
      assert.equal(await quantity.inputValue(), "1");
      results.push({ locale: labels.locale, passed: true, notice: await notice.innerText() });
    } catch (error) {
      results.push({ locale: labels.locale, passed: false, error: String(error) });
    } finally { await page.close(); }
  }
} finally { await browser.close(); }
await writeFile(join(out, "proof-gpu-fallback.json"), JSON.stringify(results, null, 2) + "\n");
console.log(JSON.stringify(results));
process.exitCode = results.every(result => result.passed) ? 0 : 1;
