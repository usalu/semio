import { chromium } from "playwright";
import { out, join, writeFile } from "./journey-kit.ts";
import { exerciseStockDetails } from "./pages-details.mjs";

const browser = await chromium.launch();
const url = process.env.SOURCING_URL ?? "http://127.0.0.1:53265/";
const results = [];
try {
  for (const locale of ["en-US", "de-DE"]) {
    const page = await browser.newPage({ locale, viewport: { width: 1800, height: 1100 } });
    try {
      const row = await exerciseStockDetails(page, url, locale);
      results.push({ locale, passed: true, ...row });
    } catch (error) {
      results.push({ locale, passed: false, error: String(error) });
    } finally { await page.close(); }
  }
} finally { await browser.close(); }
await writeFile(join(out, "proof-details.json"), JSON.stringify(results, null, 2) + "\n");
console.log(JSON.stringify(results));
process.exitCode = results.every(result => result.passed) ? 0 : 1;
