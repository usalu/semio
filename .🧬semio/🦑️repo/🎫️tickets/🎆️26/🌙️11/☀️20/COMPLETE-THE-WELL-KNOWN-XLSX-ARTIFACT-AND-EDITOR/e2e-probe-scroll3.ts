import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";

const out = join(import.meta.dir, "🗑️generated/e2e/probe-scroll3");
const s = await session("en", process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const w = workbook(s), {page} = s;
const rows = () => page.evaluate(() => [...document.querySelectorAll('[role="grid"][aria-label="Data"] input[aria-label^="A"]')].map(e => e.getAttribute("aria-label")).join(","));
const focused = () => page.evaluate(() => document.activeElement?.getAttribute("aria-label"));
let failed = false;
const check = (name: string, ok: boolean, detail: string) => { if (!ok) failed = true; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
try {
  await s.boot();
  await s.openViaPicker(budgetWorkbook(), "Budget.xlsx");
  await s.waitFor(60_000, async () => (await w.value("Data", "A1")) !== null);
  const first = await rows();
  check("initial", first.startsWith("A1,"), first);
  const grid = page.locator('[role="grid"][aria-label="Data"]');
  const box = (await grid.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  const seen = new Set<string>();
  for (let step = 0; step < 30; step += 1) { await page.mouse.wheel(0, 48); await page.waitForTimeout(700); const cur = await rows(); cur.split(",").forEach(r => r && seen.add(r)); }
  const reached = [5, 6, 7, 8, 9, 10].every(n => seen.has(`A${n}`));
  check("wheel reaches A5..A10", reached, [...seen].join(","));
  await page.evaluate(() => { const e = document.querySelector<HTMLElement>('[role="grid"][aria-label="Data"] [data-slot="table-window-scroll"]'); if (e) e.scrollTop = 0; });
  await page.waitForTimeout(2500);
  await s.waitFor(20_000, async () => (await rows()).startsWith("A1,"));
  await w.cell("Data", "A1").focus();
  const path: string[] = [];
  for (let step = 0; step < 9; step += 1) { await page.keyboard.press("ArrowDown"); await s.waitFor(20_000, async () => { const f = await focused(); return !!f && f !== path[path.length - 1] && /^A\d+$/.test(f); }); path.push((await focused())!); }
  check("ArrowDown walks A2..A10", path.join(",") === "A2,A3,A4,A5,A6,A7,A8,A9,A10", path.join(","));
  await w.setCell("Data", "A10", "tail");
  check("commit at A10", (await w.value("Data", "A10")) === "tail", String(await w.value("Data", "A10")));
  await s.shot("scroll3");
} catch (error) { failed = true; console.log("FAIL fatal", String(error).slice(0, 400)); }
finally { await s.browser.close(); }
process.exit(failed ? 1 : 0);
