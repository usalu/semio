import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";

const origins = process.argv.slice(2, 5);
const output = process.argv[5];
assert.ok(output && origins.length === 3);
for (const origin of origins) assert.equal(new URL(origin).hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: "chrome" });
const samples: { phase: number; partMiB: number; compileMs: number; exports: number }[] = [];
try {
  for (const [phase, order] of [[0, 1, 2], [1, 2, 0], [2, 0, 1]].entries()) {
    for (const index of order) {
      const context = await browser.newContext({ locale: "en-US" });
      try {
        const page = await context.newPage();
        page.on("pageerror", error => console.error(error.message));
        assert.ok((await page.goto(origins[index]!))?.ok());
        const result = await page.waitForFunction(() => (globalThis as typeof globalThis & { semioCoreMeasurement?: unknown }).semioCoreMeasurement, null, { timeout: 45_000 });
        const measurement = await result.jsonValue() as { compileMs: number; exports: number; error?: string };
        assert.ok(!measurement.error, measurement.error);
        assert.ok(measurement.compileMs > 0 && measurement.exports > 0);
        const row = { phase, partMiB: [20, 8, 4][index]!, compileMs: measurement.compileMs, exports: measurement.exports };
        samples.push(row);
        console.log(JSON.stringify(row));
      } finally { await context.close(); }
    }
  }
  assert.equal(new Set(samples.map(sample => sample.exports)).size, 1);
  await writeFile(output, JSON.stringify(samples, null, 2) + "\n");
} finally { await browser.close(); }
