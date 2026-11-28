import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";

const {detailsControlId} = await import(join(root, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts"));
const out = join(import.meta.dir, "🗑️generated/e2e/probe-scroll");
const s = await session("en", process.env.SERVE ?? "http://127.0.0.1:6072/", out);
const w = workbook(s), {page} = s;
const rows = () => page.evaluate(() => [...document.querySelectorAll('[role="grid"][aria-label="Data"] input[aria-label^="A"]')].map(e => e.getAttribute("aria-label")).join(","));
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
  const scroller = await page.evaluate(() => { let e: HTMLElement | null = document.querySelector('[role="grid"][aria-label="Data"]'); const out: string[] = []; while (e) { const cs = getComputedStyle(e); if (/(auto|scroll)/.test(cs.overflowY)) out.push(`${e.tagName}#${e.id}.${e.className.toString().slice(0, 40)} sh=${e.scrollHeight} ch=${e.clientHeight}`); e = e.parentElement; } return out; });
  console.log("scrollers", JSON.stringify(scroller));
  await w.expandDetails("/xmlParts"); await w.expandDetails("/xmlParts/0"); await page.waitForTimeout(2000);
  const keys = await page.evaluate(() => [...document.querySelectorAll("[data-ui-node-key]")].map(e => `${e.tagName}|${e.getAttribute("data-ui-node-key")}|${((e as HTMLInputElement).value ?? e.textContent ?? "").slice(0, 40)}`).filter(t => /sd-/.test(t)).slice(0, 40));
  console.log("path keys want", detailsControlId("/xmlParts/0/path", "text"), "\n" + keys.join("\n"));
  await s.shot("scroll");
} finally { await s.browser.close(); }
