import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const out = join(import.meta.dir, "🗑️generated/selection-probe");
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", out);
const page = s.page;
const G = '[role="grid"][aria-label="Calc"]';
const snap = () => page.evaluate((G) => {
  const g = document.querySelector(G)!;
  const sel = [...g.querySelectorAll('[aria-selected="true"]')].map(e => (e.getAttribute("data-table-cell-id") ?? "").replace("Calc!", "")).sort().join(",");
  const a = document.activeElement as HTMLElement | null;
  const rows = [1, 2, 3, 4].map(i => { const r = g.querySelector(`[data-table-row-index="${i}"]`) as HTMLElement | null; return r ? Math.round(r.getBoundingClientRect().top) + "/" + Math.round(r.getBoundingClientRect().height) : "-"; }).join(" ");
  const sc = (g.querySelector('[class*="overflow"]') as HTMLElement | null)?.scrollTop;
  return `sel=${sel} act=${a ? a.tagName + ":" + (a.closest("[data-table-cell-id]")?.getAttribute("data-table-cell-id") ?? a.getAttribute("aria-label") ?? "") : "none"} rows=${rows} st=${sc}`;
}, G);
const t0 = Date.now();
const log = (m: string) => console.log(`+${Date.now() - t0}ms ${m}`);
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await page.waitForTimeout(8000);
  await page.evaluate((G) => {
    const w = window as any; w.__mut = [];
    const g = document.querySelector(G)!;
    new MutationObserver(ms => { for (const m of ms) { if (m.type === "childList" && (m.addedNodes.length || m.removedNodes.length)) w.__mut.push(`${Math.round(performance.now())} ${(m.target as HTMLElement).getAttribute?.("data-table-cell-id") ?? (m.target as HTMLElement).getAttribute?.("data-table-row-index") ?? (m.target as HTMLElement).tagName} +${m.addedNodes.length} -${m.removedNodes.length}`); } }).observe(g, {childList: true, subtree: true});
    const sc = g.querySelector('[class*="overflow"]') as HTMLElement;
    w.__mut.push(`scroller ${JSON.stringify(sc.getBoundingClientRect())} client=${sc.clientHeight} scrollH=${sc.scrollHeight} cls=${sc.className}`);
    let last = "";
    for (const t of ["mousedown", "mousemove", "mouseup", "keydown", "focusin", "selectionchange"]) document.addEventListener(t, e => { last = t + "@" + Math.round(performance.now()); }, true);
    sc.addEventListener("scroll", () => w.__mut.push(`${Math.round(performance.now())} SCROLL top=${sc.scrollTop} after ${last}`), true);
    document.addEventListener("focusin", e => w.__mut.push(`${Math.round(performance.now())} focusin ${(e.target as HTMLElement).closest("[data-table-cell-id]")?.getAttribute("data-table-cell-id") ?? (e.target as HTMLElement).tagName}`), true);
    document.addEventListener("focusout", e => w.__mut.push(`${Math.round(performance.now())} focusout ${(e.target as HTMLElement).closest("[data-table-cell-id]")?.getAttribute("data-table-cell-id") ?? (e.target as HTMLElement).tagName}`), true);
  }, G);
  const cell = (r: string) => page.locator(`${G} [data-table-cell-id="Calc!${r}"]`).first();
  const mark = async (l: string) => { log(`${l}: ${await snap()}`); };
  for (let i = 0; i < 3; i++) {
    await cell("A1").click(); await page.waitForTimeout(600); await mark("click A1");
    await cell("B3").click({modifiers: ["Shift"]}); await page.waitForTimeout(600); await mark("shift-click B3");
    await cell("A1").click(); await page.waitForTimeout(600); await mark("click A1 (pre-drag)");
    await cell("A2").scrollIntoViewIfNeeded(); await page.waitForTimeout(800); await mark("pre-drag settled");
    const from = await cell("A2").boundingBox(), to = await cell("B3").boundingBox();
    log(`drag from ${JSON.stringify(from)} to ${JSON.stringify(to)}`);
    if (from && to) { await page.mouse.move(from.x + 4, from.y + from.height / 2); await page.mouse.down(); await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, {steps: 8}); await mark("drag mid-end"); await page.mouse.up(); }
    await page.waitForTimeout(1500); await mark("drag end+1.5s");
    log(`B3 box now ${JSON.stringify(await cell("B3").boundingBox())}`);
    await cell("A1").click(); await page.waitForTimeout(800); await mark("click A1 (pre-arrows)");
    for (const k of ["Shift+ArrowDown", "Shift+ArrowDown", "Shift+ArrowRight"]) { await page.keyboard.press(k); await mark(k); }
    await page.waitForTimeout(1500); await mark("arrows+1.5s");
    console.log("MUT", JSON.stringify(await page.evaluate(() => { const w = window as any; const m = w.__mut.slice(-60); w.__mut = []; return m; })));
  }
} catch (e) { console.log("fatal", String(e).slice(0, 200)); console.log("MUT", JSON.stringify(await page.evaluate(() => (window as any).__mut.slice(0, 80)))); } finally { await s.browser.close(); }
