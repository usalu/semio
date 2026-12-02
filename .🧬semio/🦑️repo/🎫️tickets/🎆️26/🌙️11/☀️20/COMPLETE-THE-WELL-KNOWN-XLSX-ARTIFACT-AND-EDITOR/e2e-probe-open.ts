import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const locale = (process.argv[2] ?? "en") as "en" | "de", runs = Number(process.argv[4] ?? 6);
const out = join(import.meta.dir, "🗑️generated/probe-open", locale); mkdirSync(out, {recursive: true});
const s = await session(locale, process.argv[3] ?? "http://127.0.0.1:6073/", out);
const {page} = s;
const results: string[] = [];
try {
  await s.boot();
  await matrix.raiseHistory(page); await page.waitForTimeout(1500);
  for (let n = 1; n <= runs; n += 1) {
    const t0 = Date.now();
    await s.openViaPicker(formulaWorkbook(), `Formulas${n}.xlsx`);
    const grid = page.locator('[role="grid"][aria-label="Calc"]');
    let ok = false;
    while (Date.now() - t0 < 60_000) { if ((await grid.count()) > 0) { ok = true; break; } await page.waitForTimeout(500); }
    results.push(`${n}:${ok ? ((Date.now() - t0) / 1000).toFixed(1) + "s" : "SKELETON>60s"}`);
    console.log("open", results[results.length - 1]);
  }
} catch (e) { console.log("ERR", String(e).slice(0, 400)); }
console.log("RESULT", results.join(" "));
await s.browser.close().catch(() => undefined);
