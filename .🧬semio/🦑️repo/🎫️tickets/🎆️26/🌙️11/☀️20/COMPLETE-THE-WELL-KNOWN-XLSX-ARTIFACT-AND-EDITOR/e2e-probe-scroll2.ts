import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";

const {detailsControlId} = await import(join(root, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts"));
const out = join(import.meta.dir, "🗑️generated/e2e/probe-scroll");
const s = await session("en", process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const w = workbook(s), {page} = s;
const rows = () => page.evaluate(() => [...document.querySelectorAll('[role="grid"][aria-label="Data"] input[aria-label^="A"]')].map(e => e.getAttribute("aria-label")).join(","));
page.on("console", m => { const t = m.text(); if (/twin (served|report)/.test(t) || /refus|WorkLimit|fault|failed|Error/i.test(t) && !/store initializer|archive\/replacement|retained store/.test(t)) console.log("C", m.type(), t.slice(0, 500)); });
try {
  await s.boot();
  await s.openViaPicker(budgetWorkbook(), "Budget.xlsx");
  await s.waitFor(60_000, async () => (await w.value("Data", "A1")) !== null);
  console.log("rows", await rows());
  const grid = page.locator('[role="grid"][aria-label="Data"]');
  const box = await grid.boundingBox(); console.log("box", JSON.stringify(box));
  if (box) { await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.wheel(0, 300); await page.waitForTimeout(2500); }
  console.log("after wheel", await rows());
  await w.cell("Data", "A4").focus(); await page.keyboard.press("ArrowDown"); await page.waitForTimeout(2500);
  console.log("after ArrowDown", await rows(), "focused", await page.evaluate(() => document.activeElement?.getAttribute("aria-label")));
  const inner = () => page.evaluate(() => { const e = document.querySelector<HTMLElement>('[role="grid"][aria-label="Data"] [data-slot="table-window-scroll"]'); return e ? {st: e.scrollTop, sh: e.scrollHeight, ch: e.clientHeight, cap: e.getAttribute("data-table-viewport-cap"), status: [...document.querySelectorAll("*")].map(x => x.childNodes.length === 1 && x.firstChild?.nodeType === 3 ? x.textContent ?? "" : "").filter(t => /^Row: /.test(t))} : null; });
  console.log("inner", JSON.stringify(await inner()));
  await page.evaluate(() => { const e = document.querySelector<HTMLElement>('[role="grid"][aria-label="Data"] [data-slot="table-window-scroll"]'); if (e) e.scrollTop = 200; });
  await page.waitForTimeout(3000);
  console.log("after scrollTop=200", await rows(), JSON.stringify(await inner()));
  await s.shot("scroll");
} finally { await s.browser.close(); }
