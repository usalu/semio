/** ⏱️ Measures the exact staged site at 1,000 and 100,000 numeric cells in both locales. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { speed, type SpeedRow } from "./xlsx-feature-speed.ts";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";
import { performanceLocales, performanceRowCounts, verifyCandidateMeasurements } from "./xlsx-release-speed-plan.ts";
import { target } from "./xlsx-user-grid.ts";

const [url, directory, receipt] = process.argv.slice(2);
assert(url && directory && receipt && /^[a-f0-9]{64}$/u.test(receipt),
  "provide the candidate URL, output directory and site receipt SHA-256");
target.url = new URL(url).href;
delete process.env.XLSX_TOUCH;
const output = resolve(directory);
mkdirSync(output, { recursive: true });
const measurements: SpeedRow[] = [];
const failures: { locale: string; cells: number; reason: string }[] = [];
const record = (complete: boolean) => {
  writeFileSync(join(output, "candidate-speed.json"),
    JSON.stringify({ receiptSha256: receipt, complete, measurements, failures }, null, 2) + "\n");
};
record(false);
await verifyServedReceipt(target.url, receipt);
for (const locale of performanceLocales) {
  for (const rows of performanceRowCounts) {
    const name = `speed-${rows * 10}`;
    console.log(`[${locale}] Measuring ${rows * 10} cells`);
    try {
      await speed(rows, measurements)(locale, name, join(output, locale, name));
    } catch (error) {
      failures.push({ locale, cells: rows * 10, reason: String(error) });
    }
    record(false);
  }
}
await verifyServedReceipt(target.url, receipt);
assert.deepEqual(failures, [], "the release performance journeys must all finish");
verifyCandidateMeasurements(measurements);
record(true);
